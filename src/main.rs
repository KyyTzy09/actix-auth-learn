use actix_web::{App, HttpServer, web};
use sqlx::mysql::MySqlPoolOptions;

mod handlers;
mod routes;
mod models;


#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to the database");


    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .configure(routes::config) 
    }
    )
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
