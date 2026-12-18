//! The application's own endpoints. Replace `/message` with yours.

use rocket::serde::json::Json;
use rocket::{Route, State};
use serde::Serialize;

use crate::Settings;

/// A response that only holds a message.
#[derive(Serialize)]
struct Message {
    message: String,
}

/// Whether the site is behind rocket-auth-server, which the frontend uses to show a log out
/// button.
#[derive(Serialize)]
struct AuthEnabled {
    auth_enabled: bool,
}

/// Reports that the server is running.
#[get("/health")]
fn health() -> &'static str {
    "OK"
}

/// Reports whether the site is behind rocket-auth-server. nginx answers `/api/logout` there, so
/// the site has nothing else to do for logging out.
#[get("/auth_enabled")]
fn auth_enabled(settings: &State<Settings>) -> Json<AuthEnabled> {
    Json(AuthEnabled {
        auth_enabled: settings.auth_enabled,
    })
}

/// An example endpoint for the home page.
#[get("/message")]
fn message() -> Json<Message> {
    Json(Message {
        message: "Hello from Rust Base Server!".to_string(),
    })
}

/// Returns the routes to mount at `/api`.
pub fn routes() -> Vec<Route> {
    routes![health, auth_enabled, message]
}
