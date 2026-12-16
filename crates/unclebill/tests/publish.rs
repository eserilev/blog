//! The publisher against the real server, on a local port.

use std::{fs, path::PathBuf};

use logbook_server::{AppState, Config, app, auth, db};
use tokio::runtime::Runtime;
use unclebill::{
    Fields, Publisher,
    api::{Api, Input},
    links::Links,
};

struct Site {
    /// Runs the server until the test ends.
    _rt: Runtime,
    origin: String,
    token: String,
    dir: tempfile::TempDir,
}

impl Site {
    fn start() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let rt = Runtime::new().unwrap();
        let (origin, token) = rt.block_on(async {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();
            let origin = format!("http://localhost:{}", addr.port());
            let config = Config {
                addr,
                static_dir: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../static"),
                db_path: dir.path().join("test.db"),
                origin: origin.clone(),
                trusted_proxies: Vec::new(),
                auth_rate_limit: 1000,
                git_export: None,
                s3: None,
                media_dir: dir.path().join("media"),
                media_cache: dir.path().join("media-cache"),
                surf: false,
                nws_user_agent: "test".into(),
                litestream_config: "/etc/litestream.yml".into(),
                healthcheck_url: None,
            };
            let pool = db::connect(&config.db_path).await.unwrap();
            let token = auth::create_agent_token(&pool).await.unwrap();
            let router = app(&config, AppState::new(&config, pool).unwrap());
            tokio::spawn(async move { axum::serve(listener, router).await });
            (origin, token)
        });
        Self {
            _rt: rt,
            origin,
            token,
            dir,
        }
    }

    /// A publisher that reads the links file again, as each run of the program does.
    fn publisher(&self) -> Publisher {
        Publisher {
            api: Api::new(&self.origin, self.token.clone()).unwrap(),
            links: Links::load(self.dir.path().join("state/links.json")).unwrap(),
        }
    }

    fn write(&self, name: &str, text: &str) -> PathBuf {
        let path = self.dir.path().join(name);
        fs::write(&path, text).unwrap();
        path
    }

    /// The status of the public API for a slug, and the answer.
    fn guest(&self, slug: &str) -> (u16, String) {
        let r = reqwest::blocking::get(format!("{}/api/posts/{slug}", self.origin)).unwrap();
        (r.status().as_u16(), r.text().unwrap())
    }
}

fn rust() -> Fields {
    Fields {
        topic: Some("rust".into()),
        tags: Some(vec!["a".into(), "b".into()]),
        summary: Some("S.".into()),
    }
}

#[test]
fn a_draft_goes_to_the_blog_and_gets_updates() {
    let s = Site::start();
    image::RgbImage::new(2, 2)
        .save(s.dir.path().join("pic.png"))
        .unwrap();
    let file = s.write("post.md", "# My post\n\nHi.\n\n![p](pic.png)\n");

    // `check` changes nothing.
    let r = s.publisher().check(&file, &rust()).unwrap();
    assert_eq!((r.state.as_str(), r.uploads.len()), ("new", 1));
    assert_eq!(r.problems, Vec::<String>::new());
    assert!(s.publisher().api.posts().unwrap().is_empty());

    let r = s.publisher().save(&file, &rust(), false, false).unwrap();
    assert_eq!((r.state.as_str(), r.changed), ("draft", false));
    assert_eq!(r.url, format!("{}/posts/my-post", s.origin));
    assert_eq!(s.guest("my-post").0, 404);

    // The fields stay without options. The image is not uploaded again.
    let r = s
        .publisher()
        .save(&file, &Fields::default(), true, false)
        .unwrap();
    assert_eq!((r.state.as_str(), r.summary.as_str()), ("public", "S."));
    let (status, body) = s.guest("my-post");
    assert_eq!(status, 200);
    assert!(
        body.contains("/media/") && !body.contains("pic.png"),
        "{body}"
    );
    assert!(
        !body.contains("<h1>"),
        "the title is not in the body: {body}"
    );

    // An update keeps the post and its address, and needs `publish`.
    s.write("post.md", "# A new title\n\nHi again.\n");
    let r = s.publisher().check(&file, &Fields::default()).unwrap();
    assert!(r.changed && r.diff.contains("+Hi again."), "{}", r.diff);
    let keep = Fields::default();
    assert!(s.publisher().save(&file, &keep, false, false).is_err());
    s.publisher().save(&file, &keep, true, false).unwrap();
    assert!(s.guest("my-post").1.contains("Hi again."));
    assert_eq!(s.publisher().api.posts().unwrap().len(), 1);

    assert_eq!(s.publisher().unpublish(&file).unwrap().state, "draft");
    assert_eq!(s.guest("my-post").0, 404);
}

#[test]
fn a_change_on_the_blog_is_not_lost() {
    let s = Site::start();
    let file = s.write("post.md", "# T\n\nOne.\n");
    s.publisher().save(&file, &rust(), true, false).unwrap();
    let p = s.publisher();
    let post = p.api.post(p.api.posts().unwrap()[0].id).unwrap();
    let input = Input {
        title: "T",
        summary: "",
        topic: "rust",
        tags: &[],
        body_md: "Edited in the browser.\n",
    };
    p.api.save(post.id, post.version, &input).unwrap();

    let e = s
        .publisher()
        .save(&file, &Fields::default(), true, false)
        .unwrap_err();
    assert!(e.contains("-Edited in the browser."), "{e}");
    assert!(s.guest("t").1.contains("Edited in the browser."));
    s.publisher()
        .save(&file, &Fields::default(), true, true)
        .unwrap();
    assert!(s.guest("t").1.contains("One."));
}

#[test]
fn a_renamed_file_does_not_make_a_second_post() {
    let s = Site::start();
    let file = s.write("old.md", "# T\n\nOne.\n");
    s.publisher().save(&file, &rust(), true, false).unwrap();
    let new = s.dir.path().join("new.md");
    fs::rename(&file, &new).unwrap();

    let e = s.publisher().save(&new, &rust(), true, false).unwrap_err();
    assert!(e.contains("unclebill link"), "{e}");
    let r = s.publisher().link(&new, "t").unwrap();
    assert!(!r.changed && !r.edited_on_blog);
    assert_eq!(s.publisher().api.posts().unwrap().len(), 1);
}

#[test]
fn problems_stop_a_save() {
    let s = Site::start();
    let file = s.write("post.md", "# T\n\nTODO(you): x ![a](missing.png)\n");
    let e = s
        .publisher()
        .save(&file, &Fields::default(), true, false)
        .unwrap_err();
    for part in ["TODO(you)", "missing.png", "--topic"] {
        assert!(e.contains(part), "{e}");
    }
    assert!(s.publisher().api.posts().unwrap().is_empty());
}
