//! `logbook` — the server binary.
//!
//! - `logbook` or `logbook serve`: run the server.
//! - `logbook seed-sample`: add sample posts to an empty database.
//! - `logbook setup-link`: print a one-time link to register a passkey (spec 6.6).
//! - `logbook agent-token`: print a new agent token; the old one stops working (spec 6.6).
//! - `logbook agent-token revoke`: delete the agent token.
//! - `logbook check-backup`: restore the replica to a temp file and check it (spec 6.12).

use std::net::SocketAddr;

use logbook_server::{AppState, Config, app, auth, checks, counter, db, export, seed, surf};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,tower_http=info".into()),
        )
        .init();

    let cmd = std::env::args().nth(1).unwrap_or_else(|| "serve".into());
    let result = match cmd.as_str() {
        "serve" => serve().await,
        "seed-sample" => seed_sample().await,
        "setup-link" => setup_link().await,
        "agent-token" => agent_token().await,
        "check-backup" => check_backup().await,
        other => Err(format!(
            "unknown command {other:?}; use `serve`, `seed-sample`, `setup-link`, `agent-token`, or `check-backup`"
        )),
    };
    if let Err(e) = result {
        tracing::error!("{e}");
        std::process::exit(1);
    }
}

async fn serve() -> Result<(), String> {
    let config = Config::from_env()?;
    let pool = db::connect(&config.db_path)
        .await
        .map_err(|e| format!("cannot open {}: {e}", config.db_path.display()))?;
    checks::beat(&pool)
        .await
        .map_err(|e| format!("cannot write the heartbeat: {e}"))?;
    checks::spawn_heartbeat(pool.clone());
    let state = AppState::new(&config, pool.clone())?;
    counter::spawn_flush(state.clone());
    if config.s3.is_some() {
        checks::spawn_replica_check(state.media.clone(), state.replica.clone());
        checks::spawn_backup_check(
            config.db_path.clone(),
            config.litestream_config.clone(),
            config.healthcheck_url.clone(),
        );
    }
    if config.surf {
        surf::spawn_fetch(state.clone(), config.nws_user_agent.clone());
    }
    if let (Some(cfg), Some(changed)) = (config.git_export.clone(), state.export_changed.clone()) {
        tracing::info!("git export to {} is on", cfg.repo);
        export::spawn_git_export(pool, cfg, changed, state.media.clone());
    }
    let app = app(&config, state);
    let listener = tokio::net::TcpListener::bind(config.addr)
        .await
        .map_err(|e| format!("cannot listen on {}: {e}", config.addr))?;
    tracing::info!("listening on http://{}", config.addr);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown())
    .await
    .map_err(|e| format!("server error: {e}"))
}

async fn seed_sample() -> Result<(), String> {
    let config = Config::from_env()?;
    let pool = db::connect(&config.db_path)
        .await
        .map_err(|e| format!("cannot open {}: {e}", config.db_path.display()))?;
    let n = seed::seed_sample(&pool).await?;
    tracing::info!("added {n} sample posts to {}", config.db_path.display());
    Ok(())
}

/// Prints a setup link to stdout, never to the log. The token is in the URL
/// fragment, so the browser never sends it in a request line or `Referer`.
async fn setup_link() -> Result<(), String> {
    let config = Config::from_env()?;
    let pool = db::connect(&config.db_path)
        .await
        .map_err(|e| format!("cannot open {}: {e}", config.db_path.display()))?;
    let token = auth::create_setup_token(&pool)
        .await
        .map_err(|e| format!("cannot create a setup token: {e}"))?;
    println!("{}/setup#{token}", config.origin);
    println!(
        "Open it within {} minutes. It works once.",
        auth::SETUP_MINUTES
    );
    Ok(())
}

/// Prints a new agent token to stdout, never to the log, or revokes the token.
async fn agent_token() -> Result<(), String> {
    let revoke = match std::env::args().nth(2).as_deref() {
        None => false,
        Some("revoke") => true,
        Some(other) => return Err(format!("unknown argument {other:?}; use `revoke`")),
    };
    let config = Config::from_env()?;
    let pool = db::connect(&config.db_path)
        .await
        .map_err(|e| format!("cannot open {}: {e}", config.db_path.display()))?;
    if revoke {
        let found = auth::revoke_agent_token(&pool)
            .await
            .map_err(|e| format!("cannot revoke the agent token: {e}"))?;
        println!(
            "{}",
            if found {
                "The agent token is revoked."
            } else {
                "There is no agent token."
            }
        );
        return Ok(());
    }
    let token = auth::create_agent_token(&pool)
        .await
        .map_err(|e| format!("cannot create an agent token: {e}"))?;
    println!("{token}");
    println!("Save it with `unclebill login`. It is not shown again.");
    Ok(())
}

/// Runs the backup check once, prints the result, and pings `HEALTHCHECK_URL`.
async fn check_backup() -> Result<(), String> {
    let config = Config::from_env()?;
    if config.s3.is_none() {
        return Err("no bucket: set S3_BUCKET".into());
    }
    let result = checks::check_backup(&config.db_path, &config.litestream_config).await;
    if let Some(url) = &config.healthcheck_url {
        checks::ping(url, &result).await;
    }
    println!("{}", result.as_ref().unwrap_or_else(|e| e));
    result.map(|_| ())
}

/// Resolves on Ctrl-C or SIGTERM (Docker stop).
async fn shutdown() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { () = ctrl_c => {}, () = term => {} }
    tracing::info!("shutting down");
}
