//! Which draft file is which post. One JSON file on this computer.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The post of a draft file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub post: i64,
    /// [`hash`] of the title and body that the last save sent. The post on the blog
    /// has another hash if someone changed it there.
    pub sent: Option<String>,
    /// SHA-256 of each uploaded image → its address on the blog.
    #[serde(default)]
    pub images: BTreeMap<String, String>,
}

/// SHA-256 in hex.
#[must_use]
pub fn sha256(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut s, b| {
            // Writing to a String cannot fail.
            let _ = write!(s, "{b:02x}");
            s
        })
}

/// The hash of a title and a body.
#[must_use]
pub fn hash(title: &str, body: &str) -> String {
    sha256(format!("{title}\n{body}").as_bytes())
}

/// The links file.
pub struct Links {
    path: PathBuf,
    map: BTreeMap<String, Link>,
}

impl Links {
    /// Reads the file. A missing file has no links.
    ///
    /// # Errors
    ///
    /// Fails if the file cannot be read or does not parse.
    pub fn load(path: PathBuf) -> Result<Self, String> {
        let map = match fs::read(&path) {
            Ok(b) => serde_json::from_slice(&b)
                .map_err(|e| format!("{} does not parse: {e}", path.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
            Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
        };
        Ok(Self { path, map })
    }

    /// The link of a draft. `file` is a canonical path.
    #[must_use]
    pub fn get(&self, file: &Path) -> Option<&Link> {
        self.map.get(&*file.to_string_lossy())
    }

    /// The link with this post, from any draft.
    #[must_use]
    pub fn with_post(&self, post: i64) -> Option<&Link> {
        self.map.values().find(|l| l.post == post)
    }

    /// Sets the link of a draft and writes the file. Another draft with the same post
    /// loses its link: it was renamed.
    ///
    /// # Errors
    ///
    /// Fails if the file cannot be written.
    pub fn set(&mut self, file: &Path, link: Link) -> Result<(), String> {
        self.map.retain(|_, l| l.post != link.post);
        self.map.insert(file.to_string_lossy().into_owned(), link);
        let write = || -> std::io::Result<()> {
            if let Some(dir) = self.path.parent() {
                fs::create_dir_all(dir)?;
            }
            // Write, then rename, so a crash never leaves half a file.
            let tmp = self.path.with_extension("tmp");
            fs::write(&tmp, serde_json::to_vec_pretty(&self.map)?)?;
            fs::rename(&tmp, &self.path)
        };
        write().map_err(|e| format!("cannot write {}: {e}", self.path.display()))
    }
}
