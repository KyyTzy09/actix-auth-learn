use std::env;

use actix_web::{App, HttpServer, web};
use sqlx::mysql::MySqlPoolOptions;

mod handlers;
mod services;
mod repositories;
mod lib;
pub mod models;
pub mod routes;
mod validations;
mod middlewares;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to the database");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Gagal menjalankan migrasi database!");

    println!("Database sukses di-migrate otomatis!");

    println!("server berjalan pada http://localhost:8080");
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .configure(routes::config)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
