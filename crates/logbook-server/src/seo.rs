//! `/sitemap.xml`, `/robots.txt`, and `/llms.txt` (spec 6.16). They list public posts
//! only, through `filter_public`.

use std::collections::BTreeSet;

use axum::{
    extract::State,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use logbook_core::{Post, filter_public};

use crate::{
    AppState,
    head::{AUTHOR_NAME, escape},
    posts::{self, ListItem},
    site::{self, Site, long_date},
    topic::{self, Topic},
};

/// The sitemap: the home page, every public post, and every topic with a public
/// post. A post `lastmod` is the date of its `updated_at`.
#[must_use]
pub fn sitemap(origin: &str, posts: &[Post], topics: &[Topic]) -> String {
    use std::fmt::Write as _;
    let public = filter_public(posts);
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    let _ = writeln!(out, "<url><loc>{}/</loc></url>", escape(origin));
    let mut used = BTreeSet::new();
    for pp in &public {
        let p = pp.post();
        let slug = String::from_utf8_lossy(&p.slug);
        let updated = String::from_utf8_lossy(&p.updated_at);
        let date = updated.get(..10).unwrap_or_default();
        let _ = writeln!(
            out,
            "<url><loc>{}</loc><lastmod>{}</lastmod></url>",
            escape(&format!("{origin}/posts/{slug}")),
            escape(date)
        );
        used.insert(p.topic.clone());
    }
    for t in topics.iter().filter(|t| used.contains(t.slug.as_bytes())) {
        let _ = writeln!(
            out,
            "<url><loc>{}</loc></url>",
            escape(&format!("{origin}/topics/{}", t.slug))
        );
    }
    out.push_str("</urlset>\n");
    out
}

/// The robots file. Crawlers skip the owner pages and the owner API.
#[must_use]
pub fn robots(origin: &str) -> String {
    format!(
        "User-agent: *\n\
Allow: /\n\
Disallow: /write\n\
Disallow: /setup\n\
Disallow: /api/owner/\n\
\n\
Sitemap: {origin}/sitemap.xml\n"
    )
}

/// One line of text for a markdown link or list item.
fn md_line(s: &str) -> String {
    let mut out = String::new();
    for word in s.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        for c in word.chars() {
            if matches!(c, '[' | ']' | '\\') {
                out.push('\\');
            }
            out.push(c);
        }
    }
    out
}

/// The guide for AI readers (<https://llmstxt.org>): what the site is, and a link to
/// each public post. The post pages have the full text in the HTML.
#[must_use]
pub fn llms(origin: &str, site: &Site, posts: &[ListItem]) -> String {
    use std::fmt::Write as _;
    let mut out = format!("# {}\n\n", md_line(&site.title));
    if !site.tagline.is_empty() {
        let _ = writeln!(out, "> {}\n", md_line(&site.tagline));
    }
    let _ = writeln!(
        out,
        "The blog of {AUTHOR_NAME}. Each link below opens a page with the full text of the post in its HTML. The RSS feed has the full text of all posts.\n\n## Posts\n"
    );
    for p in posts {
        let _ = write!(
            out,
            "- [{}]({origin}/posts/{}): {}, {}",
            md_line(&p.title),
            p.slug,
            md_line(&p.topic_name),
            long_date(p.published_at.as_deref().unwrap_or_default()),
        );
        if !p.summary.is_empty() {
            let _ = write!(out, ". {}", md_line(&p.summary));
        }
        out.push('\n');
    }
    let _ = write!(
        out,
        "\n## Other formats\n\n- [RSS feed]({origin}/feed.xml)\n- [Sitemap]({origin}/sitemap.xml)\n"
    );
    out
}

/// `GET /llms.txt`.
pub async fn llms_txt(State(s): State<AppState>) -> Response {
    let loaded = async {
        Ok::<_, sqlx::Error>((
            posts::all(&s.pool).await?,
            topic::names(&s.pool).await?,
            site::get(&s.pool).await?,
        ))
    };
    let (posts, names, site) = match loaded.await {
        Ok(v) => v,
        Err(e) => {
            tracing::error!("database error: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "internal error").into_response();
        }
    };
    let items: Vec<ListItem> = filter_public(&posts)
        .iter()
        .map(|pp| ListItem::new(pp, &names))
        .collect();
    (
        [
            (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=300"),
        ],
        llms(&s.origin, &site, &items),
    )
        .into_response()
}

/// `GET /sitemap.xml`.
pub async fn sitemap_xml(State(s): State<AppState>) -> Response {
    let loaded =
        async { Ok::<_, sqlx::Error>((posts::all(&s.pool).await?, topic::all(&s.pool).await?)) };
    let (posts, topics) = match loaded.await {
        Ok(v) => v,
        Err(e) => {
            tracing::error!("database error: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "internal error").into_response();
        }
    };
    (
        [
            (header::CONTENT_TYPE, "application/xml; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=300"),
        ],
        sitemap(&s.origin, &posts, &topics),
    )
        .into_response()
}

/// `GET /robots.txt`.
pub async fn robots_txt(State(s): State<AppState>) -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=300"),
        ],
        robots(&s.origin),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn robots_points_to_the_sitemap() {
        assert_eq!(
            robots("https://e.com"),
            "User-agent: *\nAllow: /\nDisallow: /write\nDisallow: /setup\nDisallow: /api/owner/\n\nSitemap: https://e.com/sitemap.xml\n"
        );
    }
}
