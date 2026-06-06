use crate::{
    middlewares::auth_middleware, repositories::user_repository::UserRepository, services::auth_service::AuthService, validations::auth_validation
};
use actix_auth::Response;
use actix_web::{HttpResponse, Responder, web};

pub async fn register(
    user: web::Json<auth_validation::RegisterRequest>,
    pool: web::Data<sqlx::MySqlPool>,
) -> impl Responder {
    let db_pool = pool.get_ref().clone();
    let user = user.into_inner();
    let user_repo = UserRepository::new(db_pool);
    let auth_service: AuthService = AuthService::new(user_repo);
    auth_service.register(user).await
}

pub async fn login(
    user: web::Json<auth_validation::LoginRequest>,
    pool: web::Data<sqlx::MySqlPool>,
) -> impl Responder {
    let db_pool = pool.get_ref().clone();
    let user = user.into_inner();
    let user_repo = UserRepository::new(db_pool);
    let auth_service: AuthService = AuthService::new(user_repo);
    auth_service.login(user).await
}

pub async fn me(auth: auth_middleware::AuthMiddleware) -> impl Responder {
    HttpResponse::Ok().json(Response::<String> {
        status_code: 200,
        message: "Data aman, lanjut proses! ".to_string(),
        data: Some(auth.user_id),
    })
}
