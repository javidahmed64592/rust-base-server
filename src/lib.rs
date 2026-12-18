//! A base for Rocket servers, with a SQLite database and a React frontend.
//!
//! There is no login here: [rocket-auth-server](https://github.com/javidahmed64592/rocket-auth-server)
//! handles it in front of the site.
//!
//! [`build`] puts the server together. See the [`maintenance_guide`] for how to set up a
//! development environment.

#[macro_use]
extern crate rocket;

pub mod api;
pub mod db;

#[cfg(doc)]
#[doc = include_str!("../docs/maintenance_guide.md")]
pub mod maintenance_guide {}

use rocket::fairing::AdHoc;
use rocket::figment::Figment;
use rocket::fs::{FileServer, NamedFile, Options};
use rocket::{Build, Rocket};
use serde::Deserialize;
use std::path::PathBuf;

/// The application's own settings, read from `ROCKET_` variables like Rocket's.
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Settings {
    /// Whether the site is behind rocket-auth-server, from `ROCKET_AUTH_ENABLED`. It only decides
    /// whether the frontend shows a log out button, and protects nothing.
    pub auth_enabled: bool,
}

/// Returns the folder that holds the built frontend.
///
/// Debug builds use `static/` in the repository. Release builds use `static/` next to the
/// executable.
pub fn static_dir() -> PathBuf {
    if cfg!(debug_assertions) {
        PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/static"))
    } else {
        std::env::current_exe()
            .expect("failed to get current exe path")
            .parent()
            .expect("exe has no parent dir")
            .join("static")
    }
}

/// Serves the frontend for any address that isn't a file, so that its own router can handle it.
#[get("/<_..>", rank = 20)]
async fn spa_fallback() -> Option<NamedFile> {
    NamedFile::open(static_dir().join("index.html")).await.ok()
}

/// Answers unknown API addresses with 404 instead of the frontend.
#[get("/<_..>", rank = 15)]
fn unknown_api_route() -> Option<()> {
    None
}

/// Builds the server from the given configuration.
///
/// The API still works when the frontend hasn't been built.
pub fn build(figment: Figment) -> Rocket<Build> {
    rocket::custom(figment)
        .attach(AdHoc::config::<Settings>())
        .attach(db::stage())
        .mount("/api", api::routes())
        .mount("/api", routes![unknown_api_route])
        .mount(
            "/",
            FileServer::new(static_dir(), Options::Index | Options::Missing).rank(10),
        )
        .mount("/", routes![spa_fallback])
}
