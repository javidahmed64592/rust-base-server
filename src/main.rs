//! Starts the server.

use rust_base_server::build;

/// Loads `.env` and starts the server.
#[rocket::launch]
fn rocket() -> _ {
    dotenvy::dotenv().ok();
    build(rocket::Config::figment())
}
