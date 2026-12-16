//! The owner API of the blog (spec 6.4), with the agent token.

use std::{path::Path, time::Duration};

use reqwest::{
    Method,
    blocking::{Client, RequestBuilder, multipart},
    header,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

/// A post in the owner's list.
#[derive(Debug, Deserialize)]
pub struct ListItem {
    pub id: i64,
    pub slug: String,
}

/// A post with its markdown.
#[derive(Debug, Deserialize)]
pub struct Post {
    pub id: i64,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub topic: String,
    pub tags: Vec<String>,
    pub body_md: String,
    pub state: String,
    pub version: i64,
}

/// The fields that a save sets.
#[derive(Debug, Serialize)]
pub struct Input<'a> {
    pub title: &'a str,
    pub summary: &'a str,
    pub topic: &'a str,
    pub tags: &'a [String],
    pub body_md: &'a str,
}

#[derive(Debug, Deserialize)]
pub struct Topic {
    pub slug: String,
}

/// A connection to the blog.
pub struct Api {
    pub origin: String,
    token: String,
    client: Client,
}

impl Api {
    /// # Errors
    ///
    /// Fails if the HTTP client cannot start.
    pub fn new(origin: &str, token: String) -> Result<Self, String> {
        let client = Client::builder()
            .timeout(Duration::from_mins(1))
            // A redirect must not take a write to another address.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| format!("cannot start the HTTP client: {e}"))?;
        Ok(Self {
            origin: origin.trim_end_matches('/').into(),
            token,
            client,
        })
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.client
            .request(method, format!("{}{path}", self.origin))
            .bearer_auth(&self.token)
            // The server refuses a write without its own origin (spec 6.6).
            .header(header::ORIGIN, &self.origin)
    }

    fn send<T: DeserializeOwned>(&self, req: RequestBuilder) -> Result<T, String> {
        let res = req
            .send()
            .map_err(|e| format!("cannot reach {}: {e}", self.origin))?;
        let status = res.status();
        if status.is_success() {
            return res
                .json()
                .map_err(|e| format!("the blog sent an answer that does not parse: {e}"));
        }
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err("the blog refused the token: run `unclebill login` with a new one".into());
        }
        let text = res.text().unwrap_or_default();
        let msg = serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|v| v["error"].as_str().map(String::from))
            .unwrap_or(text);
        Err(format!("the blog answered {status}: {msg}"))
    }

    /// # Errors
    ///
    /// The blog does not answer, or refuses the request. The same for each method.
    pub fn posts(&self) -> Result<Vec<ListItem>, String> {
        self.send(self.request(Method::GET, "/api/owner/posts"))
    }

    /// # Errors
    ///
    /// See [`Api::posts`].
    pub fn topics(&self) -> Result<Vec<String>, String> {
        let topics: Vec<Topic> = self.send(self.request(Method::GET, "/api/topics"))?;
        Ok(topics.into_iter().map(|t| t.slug).collect())
    }

    /// # Errors
    ///
    /// See [`Api::posts`].
    pub fn post(&self, id: i64) -> Result<Post, String> {
        self.send(self.request(Method::GET, &format!("/api/owner/posts/{id}")))
    }

    /// # Errors
    ///
    /// See [`Api::posts`].
    pub fn create(&self) -> Result<Post, String> {
        self.send(
            self.request(Method::POST, "/api/owner/posts")
                .json(&serde_json::json!({})),
        )
    }

    /// # Errors
    ///
    /// See [`Api::posts`].
    pub fn save(&self, id: i64, version: i64, input: &Input<'_>) -> Result<Post, String> {
        self.send(
            self.request(Method::PUT, &format!("/api/owner/posts/{id}"))
                .header(header::IF_MATCH, version)
                .json(input),
        )
    }

    /// # Errors
    ///
    /// See [`Api::posts`].
    pub fn set_state(&self, id: i64, version: i64, state: &str) -> Result<Post, String> {
        self.send(
            self.request(Method::POST, &format!("/api/owner/posts/{id}/state"))
                .header(header::IF_MATCH, version)
                .json(&serde_json::json!({ "state": state })),
        )
    }

    /// Uploads an image. Returns its address on the blog.
    ///
    /// # Errors
    ///
    /// The file cannot be read. Also see [`Api::posts`].
    pub fn upload(&self, file: &Path) -> Result<String, String> {
        #[derive(Deserialize)]
        struct Uploaded {
            url: String,
        }
        let form = multipart::Form::new()
            .file("file", file)
            .map_err(|e| format!("cannot read {}: {e}", file.display()))?;
        let up: Uploaded = self
            .send(
                self.request(Method::POST, "/api/owner/uploads")
                    .multipart(form),
            )
            .map_err(|e| format!("{}: {e}", file.display()))?;
        Ok(up.url)
    }
}
