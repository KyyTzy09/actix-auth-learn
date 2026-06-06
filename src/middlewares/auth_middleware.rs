use std::future::ready;
use actix_web::{FromRequest, error::ErrorUnauthorized};
use crate::lib::verify_jwt;


pub struct AuthMiddleware {
    pub user_id: String
}

impl FromRequest for AuthMiddleware {
    type Error = actix_web::Error;
    type Future = std::future::Ready<Result<Self, Self::Error>>;

    fn from_request(
        req: &actix_web::HttpRequest,
        _payload: &mut actix_web::dev::Payload,
    ) -> Self::Future {
        let auth_header = match req.headers().get("Authorization") {
            Some(header) => header.to_str().unwrap_or(""),
            None => return ready(Err(ErrorUnauthorized("Header tidak ditemukan"))),
        };

        let token = match auth_header.strip_prefix("Bearer ") {
            Some(t) => t,
            None => return ready(Err(ErrorUnauthorized("Format token harus Bearer <token>")))
        };

        match verify_jwt(token) {
            Ok(c) => ready(Ok(AuthMiddleware{ user_id: c.sub })),
            Err(_) => ready(Err(ErrorUnauthorized("Token tidak valid")))
        }
    }
}