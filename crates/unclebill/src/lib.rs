//! Publishes markdown drafts to the Logbook (spec 6.17).

pub mod api;
pub mod draft;
pub mod links;

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use logbook_core::make_slug;
use serde::Serialize;

use api::{Api, Input, Post};
use draft::Draft;
use links::{Link, Links};

/// Fields that the draft file does not have. `None` keeps the value on the blog.
#[derive(Debug, Clone, Default)]
pub struct Fields {
    pub topic: Option<String>,
    pub tags: Option<Vec<String>>,
    pub summary: Option<String>,
}

/// What a draft is now on the blog, and what a save changes.
#[derive(Debug, Serialize)]
pub struct Report {
    /// `new` (not on the blog), `draft`, `private`, or `public`.
    pub state: String,
    pub url: String,
    pub title: String,
    pub topic: String,
    pub tags: Vec<String>,
    pub summary: String,
    /// The draft file differs from the post.
    pub changed: bool,
    /// The post was changed on the blog after the last save from here.
    pub edited_on_blog: bool,
    /// The change to the title and body, as a unified diff from the post to the draft.
    pub diff: String,
    /// Images that a save uploads.
    pub uploads: Vec<String>,
    /// Anything here stops `draft` and `publish`.
    pub problems: Vec<String>,
}

/// A draft file with all that is known about it.
struct Plan {
    report: Report,
    draft: Draft,
    post: Option<Post>,
    link: Link,
    /// Image address in the draft → its file and SHA-256.
    files: BTreeMap<String, (PathBuf, String)>,
}

/// Works on one draft file at a time.
pub struct Publisher {
    pub api: Api,
    pub links: Links,
}

fn canonical(file: &Path) -> Result<PathBuf, String> {
    file.canonicalize()
        .map_err(|e| format!("cannot open {}: {e}", file.display()))
}

impl Publisher {
    fn plan(&self, file: &Path, fields: &Fields) -> Result<Plan, String> {
        let text = std::fs::read_to_string(file)
            .map_err(|e| format!("cannot read {}: {e}", file.display()))?;
        let draft = draft::parse(&text);
        let mut problems = draft.problems.clone();
        let mut link = self.links.get(file).cloned().unwrap_or_default();
        let post = match link.post {
            0 => None,
            // A post that was deleted on the blog can go there again as a new one.
            id if !self.api.posts()?.iter().any(|p| p.id == id) => {
                link.post = 0;
                None
            }
            id => Some(self.api.post(id)?),
        };

        // Images: the known ones get their address, the others wait for an upload.
        let (mut files, mut urls, mut uploads) = (BTreeMap::new(), BTreeMap::new(), Vec::new());
        let dir = file.parent().unwrap_or(Path::new("."));
        for url in &draft.images {
            let found = draft::image_file(dir, url).and_then(|path| {
                let bytes =
                    std::fs::read(&path).map_err(|e| format!("cannot read {url:?}: {e}"))?;
                Ok((path, links::sha256(&bytes)))
            });
            match found {
                Err(e) => problems.push(e),
                Ok((path, sha)) => {
                    match link.images.get(&sha) {
                        Some(known) => drop(urls.insert(url.clone(), known.clone())),
                        None => uploads.push(url.clone()),
                    }
                    files.insert(url.clone(), (path, sha));
                }
            }
        }
        let all: BTreeMap<_, _> = files
            .keys()
            .map(|u| (u.clone(), "/media/x".into()))
            .collect();
        if let Err(e) = draft::replace_images(&draft.body, &all) {
            problems.push(e);
        }
        let body = draft::replace_images(&draft.body, &urls).unwrap_or_else(|_| draft.body.clone());

        let old = post.as_ref();
        let topic = fields
            .topic
            .clone()
            .or_else(|| old.map(|p| p.topic.clone()))
            .unwrap_or_default();
        let topics = self.api.topics()?;
        if !topics.contains(&topic) {
            problems.push(format!("set --topic to one of: {}", topics.join(", ")));
        }
        let tags = fields
            .tags
            .clone()
            .or_else(|| old.map(|p| p.tags.clone()))
            .unwrap_or_default();
        let summary = fields
            .summary
            .clone()
            .or_else(|| old.map(|p| p.summary.clone()))
            .unwrap_or_default();

        let slug = self.slug(&draft.title, old, &mut problems)?;
        let before = old.map_or_else(String::new, |p| format!("# {}\n\n{}", p.title, p.body_md));
        let after = format!("# {}\n\n{body}", draft.title);
        let report = Report {
            state: old.map_or_else(|| "new".into(), |p| p.state.clone()),
            url: format!("{}/posts/{slug}", self.api.origin),
            changed: old.is_none_or(|p| {
                before != after || p.topic != topic || p.tags != tags || p.summary != summary
            }),
            edited_on_blog: old
                .is_some_and(|p| link.sent.as_ref() != Some(&links::hash(&p.title, &p.body_md))),
            diff: if old.is_some() {
                similar::TextDiff::from_lines(&before, &after)
                    .unified_diff()
                    .header("blog", "draft")
                    .to_string()
            } else {
                String::new()
            },
            title: draft.title.clone(),
            topic,
            tags,
            summary,
            uploads,
            problems,
        };
        Ok(Plan {
            report,
            draft,
            post,
            link,
            files,
        })
    }

    /// The slug that the post has or gets (spec 4.3). A slug of another post is a
    /// problem: most likely the file was renamed, and a save would make a second post.
    fn slug(
        &self,
        title: &str,
        post: Option<&Post>,
        problems: &mut Vec<String>,
    ) -> Result<String, String> {
        // A post that was public keeps its slug. Only the server knows if a draft was.
        if let Some(p) = post.filter(|p| p.title == title || p.state == "public") {
            return Ok(p.slug.clone());
        }
        let id = post.map_or(0, |p| p.id);
        let slug = String::from_utf8(make_slug(title.as_bytes(), u64::try_from(id).unwrap_or(0)))
            .unwrap_or_default();
        if self
            .api
            .posts()?
            .iter()
            .any(|p| p.slug == slug && p.id != id)
        {
            problems.push(format!(
                "the blog already has a post at /posts/{slug}: run `unclebill link <file> {slug}` if this file is that post, or change the title"
            ));
        }
        Ok(slug)
    }

    /// Says what `draft` or `publish` would do. Changes nothing.
    ///
    /// # Errors
    ///
    /// The file cannot be read, or the blog does not answer.
    pub fn check(&self, file: &Path, fields: &Fields) -> Result<Report, String> {
        Ok(self.plan(&canonical(file)?, fields)?.report)
    }

    /// Saves the draft to the blog. With `publish`, guests can read it.
    ///
    /// # Errors
    ///
    /// The draft has problems, the post was changed on the blog (unless `overwrite`),
    /// or the blog refuses a request.
    pub fn save(
        &mut self,
        file: &Path,
        fields: &Fields,
        publish: bool,
        overwrite: bool,
    ) -> Result<Report, String> {
        let file = canonical(file)?;
        let Plan {
            report,
            draft,
            post,
            mut link,
            files,
        } = self.plan(&file, fields)?;
        if !report.problems.is_empty() {
            return Err(report.problems.join("\n"));
        }
        if report.edited_on_blog && !overwrite {
            return Err(format!(
                "the post was changed on the blog. Put the changes into the draft, or use --overwrite to lose them:\n{}",
                report.diff
            ));
        }
        if !publish && report.state == "public" {
            return Err(
                "the post is public, so a save changes it for readers: use `publish`".into(),
            );
        }

        let mut urls = BTreeMap::new();
        for (url, (path, sha)) in files {
            let known = match link.images.get(&sha) {
                Some(k) => k.clone(),
                None => self.api.upload(&path)?,
            };
            link.images.insert(sha, known.clone());
            urls.insert(url, known);
        }
        let body = draft::replace_images(&draft.body, &urls)?;

        let post = if let Some(p) = post {
            p
        } else {
            let p = self.api.create()?;
            // Keep the link now: if the save fails, the next run uses this post.
            link.post = p.id;
            link.sent = Some(links::hash(&p.title, &p.body_md));
            self.links.set(&file, link.clone())?;
            p
        };
        // No save without a change, so the update time of the post stays right.
        let post = if report.changed || !report.uploads.is_empty() {
            self.api.save(
                post.id,
                post.version,
                &Input {
                    title: &draft.title,
                    summary: &report.summary,
                    topic: &report.topic,
                    tags: &report.tags,
                    body_md: &body,
                },
            )?
        } else {
            post
        };
        link.sent = Some(links::hash(&post.title, &post.body_md));
        self.links.set(&file, link)?;
        if publish && post.state != "public" {
            self.api.set_state(post.id, post.version, "public")?;
        }
        self.check(&file, &Fields::default())
    }

    /// Makes the post a draft again. Guests get 404.
    ///
    /// # Errors
    ///
    /// The file has no post, or the blog refuses the request.
    pub fn unpublish(&mut self, file: &Path) -> Result<Report, String> {
        let file = canonical(file)?;
        let link = self.links.get(&file).ok_or("this file has no post")?;
        let post = self.api.post(link.post)?;
        self.api.set_state(post.id, post.version, "draft")?;
        self.check(&file, &Fields::default())
    }

    /// Links a file to a post that is on the blog, for example after a rename.
    ///
    /// # Errors
    ///
    /// No post has the slug.
    pub fn link(&mut self, file: &Path, slug: &str) -> Result<Report, String> {
        let file = canonical(file)?;
        let posts = self.api.posts()?;
        let item = posts
            .iter()
            .find(|p| p.slug == slug)
            .ok_or_else(|| format!("the blog has no post at /posts/{slug}"))?;
        let old = self.links.with_post(item.id).cloned();
        self.links.set(
            &file,
            old.unwrap_or(Link {
                post: item.id,
                ..Link::default()
            }),
        )?;
        self.check(&file, &Fields::default())
    }
}
