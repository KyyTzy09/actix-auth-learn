use actix_web::web;

use crate::handlers;


pub fn config(cfg : &mut web::ServiceConfig) {
    cfg.service(
        web::scope("api")
        .service(
            web::scope("auth")
            .route("register", web::post().to(handlers::auth_handler::register))
            .route("login", web::post().to(handlers::auth_handler::login))
            .route("me", web::get().to(handlers::auth_handler::me))
        )
    );
}