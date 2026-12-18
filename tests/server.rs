//! Tests that send requests to the whole server, with the database in a temporary folder.

use rocket::figment::providers::Serialized;
use rocket::http::Status;
use rocket::local::asynchronous::Client;
use rust_base_server::build;
use tempfile::TempDir;

/// A running server.
struct TestServer {
    client: Client,
    /// Deletes the database when the test ends.
    _folder: TempDir,
}

impl TestServer {
    /// Starts the server, with `auth_enabled` set to the given value.
    async fn start(auth_enabled: bool) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let app_db = folder.path().join("app.sqlite");

        let figment = rocket::Config::figment()
            .merge(Serialized::global("databases.app_db.url", &app_db))
            .merge(Serialized::global("auth_enabled", auth_enabled))
            .merge(("log_level", "off"));

        Self {
            client: Client::tracked(build(figment)).await.unwrap(),
            _folder: folder,
        }
    }

    /// Sends a GET request and returns the status and body.
    async fn get(&self, path: &str) -> (Status, String) {
        let response = self.client.get(path.to_string()).dispatch().await;
        let status = response.status();
        (status, response.into_string().await.unwrap_or_default())
    }
}

/// The health check answers.
#[rocket::async_test]
async fn health_answers() {
    let server = TestServer::start(false).await;
    assert_eq!(server.get("/api/health").await, (Status::Ok, "OK".into()));
}

/// The application's endpoints need no login.
#[rocket::async_test]
async fn message_needs_no_login() {
    let server = TestServer::start(false).await;
    let (status, body) = server.get("/api/message").await;
    assert_eq!(status, Status::Ok);
    assert!(body.contains("Hello from Rust Base Server!"));
}

/// `/api/auth_enabled` reports the `auth_enabled` setting.
#[rocket::async_test]
async fn auth_enabled_reports_the_setting() {
    for enabled in [false, true] {
        let server = TestServer::start(enabled).await;
        assert_eq!(
            server.get("/api/auth_enabled").await,
            (Status::Ok, format!(r#"{{"auth_enabled":{enabled}}}"#))
        );
    }
}

/// The login endpoints are gone. nginx answers `/api/logout` behind rocket-auth-server.
#[rocket::async_test]
async fn login_endpoints_are_gone() {
    let server = TestServer::start(true).await;
    for path in ["/api/login", "/api/logout"] {
        let response = server.client.post(path).dispatch().await;
        assert_eq!(response.status(), Status::NotFound, "{path}");
    }
}

/// An unknown API address is a 404, not the frontend.
#[rocket::async_test]
async fn unknown_api_address_is_not_found() {
    let server = TestServer::start(false).await;
    assert_eq!(server.get("/api/missing").await.0, Status::NotFound);
}
