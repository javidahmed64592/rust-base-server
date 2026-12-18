//! The application's database.

use rocket::fairing::{self, AdHoc};
use rocket::{Build, Rocket};
use rocket_db_pools::{Database, sqlx};
use sqlx::SqlitePool;

/// The application's own data.
#[derive(Database)]
#[database("app_db")]
pub struct AppDb(SqlitePool);

/// Connects to the database, and creates the application's tables.
pub fn stage() -> AdHoc {
    AdHoc::on_ignite("Database", |rocket| async {
        rocket
            .attach(AppDb::init())
            .attach(AdHoc::try_on_ignite("App DB tables", create_app_tables))
    })
}

/// Creates the application's tables if they don't exist. Replace `app_data` with yours.
// Rocket decides the error type, so it can't be made smaller.
#[allow(clippy::result_large_err)]
async fn create_app_tables(rocket: Rocket<Build>) -> fairing::Result {
    let Some(db) = AppDb::fetch(&rocket) else {
        return Err(rocket);
    };

    let result = sqlx::query(
        "CREATE TABLE IF NOT EXISTS app_data (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            data TEXT NOT NULL
        )",
    )
    .execute(&**db)
    .await;

    match result {
        Ok(_) => Ok(rocket),
        Err(e) => {
            error!("Failed to create the tables in app_db: {}", e);
            Err(rocket)
        }
    }
}
