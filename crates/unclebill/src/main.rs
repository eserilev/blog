//! `unclebill` — publishes markdown drafts to the blog (spec 6.17). See [`USAGE`].

use std::{
    env,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

use unclebill::{Fields, Publisher, api::Api, links::Links};

const USAGE: &str = "\
Usage:
  unclebill check <file> [fields]      say what a save would do; change nothing
  unclebill draft <file> [fields]      save as a draft that only the owner sees
  unclebill publish <file> [fields]    save and make the post public
  unclebill unpublish <file>           make the post a draft again
  unclebill link <file> <slug>         this file is the post at /posts/<slug>
  unclebill topics                     list the topics
  unclebill login                      save the token from `logbook agent-token`

Fields (without one, the post keeps its value):
  --topic <slug>  --tags <a,b,c>  --summary <text>

  --overwrite     with draft or publish: replace changes made on the blog

The title is the first `# ` heading of the file. Answers are JSON.";

const ORIGIN: &str = "https://unclebill.blog";
/// The macOS Keychain item.
const KEYCHAIN: [&str; 4] = ["-s", "unclebill", "-a", "agent"];

fn home() -> Result<PathBuf, String> {
    env::home_dir().ok_or_else(|| "no home folder".into())
}

fn token_file() -> Result<PathBuf, String> {
    Ok(home()?.join(".config/unclebill/token"))
}

/// The address and the token. A test server (`UNCLEBILL_ORIGIN`) needs its own token
/// in `UNCLEBILL_TOKEN`, so the saved token goes only to the blog.
fn settings() -> Result<(String, String), String> {
    if let Ok(origin) = env::var("UNCLEBILL_ORIGIN") {
        let token = env::var("UNCLEBILL_TOKEN")
            .map_err(|_| "UNCLEBILL_ORIGIN needs UNCLEBILL_TOKEN too")?;
        return Ok((origin, token));
    }
    let token = if cfg!(target_os = "macos") {
        let out = Command::new("/usr/bin/security")
            .arg("find-generic-password")
            .args(KEYCHAIN)
            .arg("-w")
            .output()
            .map_err(|e| format!("cannot read the Keychain: {e}"))?;
        String::from_utf8_lossy(&out.stdout).into_owned()
    } else {
        std::fs::read_to_string(token_file()?).unwrap_or_default()
    };
    let token = token.trim().to_string();
    if token.is_empty() {
        return Err("no token: run `unclebill login`".into());
    }
    Ok((ORIGIN.into(), token))
}

/// Saves the token: in the Keychain on macOS, else in a file that only the user reads.
fn login() -> Result<(), String> {
    if cfg!(target_os = "macos") {
        println!("Paste the token two times. It does not show.");
        // With `-w` last, `security` asks for the value, so it is never an argument.
        let ok = Command::new("/usr/bin/security")
            .args(["add-generic-password", "-U"])
            .args(KEYCHAIN)
            .arg("-w")
            .status()
            .is_ok_and(|s| s.success());
        return if ok {
            Ok(())
        } else {
            Err("the Keychain did not save the token".into())
        };
    }
    println!("Paste the token:");
    let mut token = String::new();
    std::io::stdin()
        .read_line(&mut token)
        .map_err(|e| format!("cannot read the token: {e}"))?;
    write_private(&token_file()?, token.trim()).map_err(|e| format!("cannot save the token: {e}"))
}

#[cfg(unix)]
fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    use std::{io::Write as _, os::unix::fs::OpenOptionsExt as _};
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // A new file, because `mode` does not change the mode of an old one.
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?
        .write_all(text.as_bytes())
}

#[cfg(not(unix))]
fn write_private(_: &Path, _: &str) -> std::io::Result<()> {
    Err(std::io::Error::other("only macOS and Linux are supported"))
}

fn print(value: &impl serde::Serialize) -> Result<(), String> {
    println!(
        "{}",
        serde_json::to_string_pretty(value).map_err(|e| e.to_string())?
    );
    Ok(())
}

fn run() -> Result<(), String> {
    let (mut words, mut fields, mut overwrite) = (Vec::new(), Fields::default(), false);
    let mut args = env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--topic" => fields.topic = Some(value()?),
            "--summary" => fields.summary = Some(value()?),
            "--tags" => {
                fields.tags = Some(
                    value()?
                        .split(',')
                        .map(|t| t.trim().to_string())
                        .filter(|t| !t.is_empty())
                        .collect(),
                );
            }
            "--overwrite" => overwrite = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ if a.starts_with('-') => return Err(format!("unknown option {a}\n\n{USAGE}")),
            _ => words.push(a),
        }
    }
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    if words == ["login"] {
        return login();
    }
    let publisher = || -> Result<Publisher, String> {
        let (origin, token) = settings()?;
        let links = env::var_os("UNCLEBILL_LINKS").map_or_else(
            || Ok(home()?.join(".local/state/unclebill/links.json")),
            |p| Ok::<_, String>(PathBuf::from(p)),
        )?;
        Ok(Publisher {
            api: Api::new(&origin, token)?,
            links: Links::load(links)?,
        })
    };
    match words[..] {
        ["topics"] => print(&publisher()?.api.topics()?),
        ["check", f] => print(&publisher()?.check(Path::new(f), &fields)?),
        ["draft", f] => print(&publisher()?.save(Path::new(f), &fields, false, overwrite)?),
        ["publish", f] => print(&publisher()?.save(Path::new(f), &fields, true, overwrite)?),
        ["unpublish", f] => print(&publisher()?.unpublish(Path::new(f))?),
        ["link", f, slug] => print(&publisher()?.link(Path::new(f), slug)?),
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
