//! A draft file: the title, the body, and its local images.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Component, Path, PathBuf},
};

use comrak::{
    Arena, Options,
    nodes::{AstNode, NodeValue, Sourcepos},
    parse_document,
};

/// Image types that the blog accepts (spec 6.8).
const IMAGE_TYPES: [&str; 5] = ["png", "jpg", "jpeg", "webp", "gif"];

/// A parsed draft.
#[derive(Debug, PartialEq, Eq)]
pub struct Draft {
    /// The text of the first `# ` heading. Empty if there is none.
    pub title: String,
    /// The markdown without that heading.
    pub body: String,
    /// The addresses of the images that are local files, as the draft has them.
    pub images: BTreeSet<String>,
    /// What stops the draft from going to the blog.
    pub problems: Vec<String>,
}

fn options() -> Options<'static> {
    // The same syntax as `logbook_render::render`.
    let mut o = Options::default();
    o.extension.table = true;
    o.extension.strikethrough = true;
    o.extension.autolink = true;
    o.extension.tasklist = true;
    o.extension.footnotes = true;
    o
}

/// True for an address inside the draft's folder, not on the web or the blog.
fn is_local(url: &str) -> bool {
    let has_scheme = url
        .split(['/', '?', '#'])
        .next()
        .is_some_and(|s| s.contains(':'));
    !(url.is_empty() || url.starts_with(['/', '#']) || has_scheme)
}

fn plain_text<'a>(node: &'a AstNode<'a>) -> String {
    let mut out = String::new();
    for n in node.descendants() {
        match &n.data().value {
            NodeValue::Text(t) => out.push_str(t),
            NodeValue::Code(c) => out.push_str(&c.literal),
            NodeValue::SoftBreak | NodeValue::LineBreak => out.push(' '),
            _ => {}
        }
    }
    out.trim().to_string()
}

/// Reads a draft.
#[must_use]
pub fn parse(text: &str) -> Draft {
    let text = text.replace("\r\n", "\n");
    let arena = Arena::new();
    let root = parse_document(&arena, &text, &options());
    let mut problems = Vec::new();

    let heading = root
        .children()
        .find(|n| matches!(&n.data().value, NodeValue::Heading(h) if h.level == 1));
    let title = heading.map(plain_text).unwrap_or_default();
    if title.is_empty() {
        problems.push("the draft has no title: start it with a `# ` heading".into());
    }
    let body = match heading.map(|h| h.data().sourcepos) {
        None => text.clone(),
        Some(pos) => text
            .split_inclusive('\n')
            .enumerate()
            .filter(|(i, _)| !(pos.start.line..=pos.end.line).contains(&(i + 1)))
            .map(|(_, line)| line)
            .collect(),
    };

    let mut images = BTreeSet::new();
    for n in root.descendants() {
        match &n.data().value {
            NodeValue::Image(l) if is_local(&l.url) => {
                images.insert(l.url.clone());
            }
            NodeValue::Link(l) if is_local(&l.url) => {
                problems.push(format!("the link to {:?} does not work on the blog", l.url));
            }
            _ => {}
        }
    }
    if text.contains("TODO(you)") {
        problems.push("the draft still has a TODO(you)".into());
    }
    let body = body.trim_matches('\n');
    if body.trim().is_empty() {
        problems.push("the draft has no text".into());
    }
    Draft {
        title,
        body: format!("{body}\n"),
        images,
        problems,
    }
}

/// The file of a local image. It must be in the draft's folder.
///
/// # Errors
///
/// A message if the file is missing, is not in the folder, or has the wrong type.
pub fn image_file(dir: &Path, url: &str) -> Result<PathBuf, String> {
    let rel = Path::new(url);
    if rel
        .components()
        .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
    {
        return Err(format!("the image {url:?} is not in the draft's folder"));
    }
    let ext = rel
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !IMAGE_TYPES.contains(&ext.as_str()) {
        return Err(format!(
            "the image {url:?} is not a PNG, JPEG, WebP, or GIF"
        ));
    }
    let file = dir
        .join(rel)
        .canonicalize()
        .map_err(|_| format!("the image {url:?} does not exist"))?;
    // A symlink can point out of the folder.
    if !dir.canonicalize().is_ok_and(|d| file.starts_with(d)) {
        return Err(format!("the image {url:?} is not in the draft's folder"));
    }
    Ok(file)
}

/// The byte range of a node in `text`. `starts` has the offset of each line.
fn byte_range(starts: &[usize], pos: Sourcepos) -> Option<std::ops::Range<usize>> {
    let start = starts.get(pos.start.line.checked_sub(1)?)? + pos.start.column.checked_sub(1)?;
    let end = starts.get(pos.end.line.checked_sub(1)?)? + pos.end.column;
    Some(start..end)
}

fn image_urls(body: &str) -> Vec<String> {
    let arena = Arena::new();
    parse_document(&arena, body, &options())
        .descendants()
        .filter_map(|n| match &n.data().value {
            NodeValue::Image(l) => Some(l.url.clone()),
            _ => None,
        })
        .collect()
}

/// Puts the new address of each image in `urls` into the markdown. Only image
/// addresses change: the same text in a code block stays.
///
/// # Errors
///
/// A message if an image is written in a form that this cannot change.
pub fn replace_images(body: &str, urls: &BTreeMap<String, String>) -> Result<String, String> {
    let mut starts = vec![0];
    starts.extend(body.match_indices('\n').map(|(i, _)| i + 1));
    let arena = Arena::new();
    let root = parse_document(&arena, body, &options());
    let (mut edits, mut want) = (Vec::new(), Vec::new());
    for n in root.descendants() {
        let data = n.data();
        let NodeValue::Image(l) = &data.value else {
            continue;
        };
        let Some(new) = urls.get(&l.url) else {
            want.push(l.url.clone());
            continue;
        };
        want.push(new.clone());
        let at = byte_range(&starts, data.sourcepos).and_then(|r| {
            let source = body.get(r.clone())?;
            let open = source.rfind(&format!("]({}", l.url))?;
            Some(r.start + open + 2)
        });
        let at = at.ok_or_else(|| {
            format!(
                "write the image {:?} as ![text](file.png), without spaces in the name",
                l.url
            )
        })?;
        edits.push((at..at + l.url.len(), new));
    }
    let mut out = body.to_string();
    edits.sort_by_key(|(r, _)| std::cmp::Reverse(r.start));
    for (range, new) in edits {
        out.replace_range(range, new);
    }
    if image_urls(&out) != want {
        return Err("cannot change the image addresses in this draft".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_h1_is_the_title_and_leaves_the_body() {
        let d = parse("# A *new* `post`\n\nHi.\n\n```python\n# not a title\n```\n");
        assert_eq!(d.title, "A new post");
        assert_eq!(d.body, "Hi.\n\n```python\n# not a title\n```\n");
        assert_eq!(d.problems, Vec::<String>::new());

        let d = parse("```sh\n# a comment\n```\n");
        assert_eq!(d.title, "");
        assert_eq!(d.problems.len(), 1);
    }

    #[test]
    fn unfinished_drafts_have_problems() {
        assert_eq!(parse("# T\n\nTODO(you): a joke\n").problems.len(), 1);
        assert_eq!(parse("# T\n").problems.len(), 1);
        assert_eq!(parse("# T\n\n[a](other.md)\n").problems.len(), 1);
        let ok = "# T\n\n[a](#b) [c](/posts/x) [d](https://e.f) [g](mailto:h@i.j)\n";
        assert_eq!(parse(ok).problems, Vec::<String>::new());
    }

    #[test]
    fn only_image_addresses_change() {
        let body = "é ![a.png](a.png \"t\") and ![b](img/b.png)\n\n> - ![a](a.png)\n\n`![a](a.png)`\n\n![w](https://x.y/a.png)\n";
        let urls = BTreeMap::from([
            ("a.png".to_string(), "/media/1.png".to_string()),
            ("img/b.png".to_string(), "/media/2.png".to_string()),
        ]);
        assert_eq!(
            replace_images(body, &urls).unwrap(),
            "é ![a.png](/media/1.png \"t\") and ![b](/media/2.png)\n\n> - ![a](/media/1.png)\n\n`![a](a.png)`\n\n![w](https://x.y/a.png)\n"
        );
        let reference = "![a][r]\n\n[r]: a.png\n";
        assert!(replace_images(reference, &urls).is_err());
    }

    #[test]
    fn images_stay_in_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let drafts = dir.path().join("drafts");
        std::fs::create_dir(&drafts).unwrap();
        std::fs::write(drafts.join("a.png"), "x").unwrap();
        std::fs::write(dir.path().join("secret.png"), "x").unwrap();
        assert!(image_file(&drafts, "./a.png").is_ok());
        for bad in ["../secret.png", "/etc/x.png", "missing.png", "a.svg"] {
            assert!(image_file(&drafts, bad).is_err(), "{bad}");
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(dir.path().join("secret.png"), drafts.join("l.png"))
                .unwrap();
            assert!(image_file(&drafts, "l.png").is_err());
        }
    }
}
