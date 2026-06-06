use actix_auth::Response;
use actix_web::{HttpResponse, Responder, web};
use validator::Validate;

use crate::{lib::{self, hash_password}, middlewares::{self, auth_middleware}, models::user_model, validations::auth_validation};

pub async fn register(user: web::Json<auth_validation::RegisterRequest>, pool: web::Data<sqlx::MySqlPool>) -> impl Responder {
    if let Err(errors) = user.validate() {
        return HttpResponse::BadRequest().json(Response::<String> {
            status_code: 400,
            message: "Validation Error".to_string(),
            data: Some(format!("{:?}", errors)),
        });
    }

    let new_user_id = uuid::Uuid::new_v4().to_string();
    let user = user.into_inner();

    let existing_user_result = sqlx::query_as(
        "SELECT id, email, password AS hashed_password FROM users WHERE email = ? LIMIT 1",
    )
    .bind(&user.email)
    .fetch_optional(pool.get_ref())
    .await;

    let existing_user: Option<user_model::UserByEmailResponse> = match existing_user_result {
        Ok(user_opt) => user_opt,
        Err(err) => {
            return HttpResponse::InternalServerError().json(Response::<String> {
                status_code: 500,
                message: "Internal Server Error: ".to_string() + &err.to_string(),
                data: None, 
            });
        } 
    };

    match existing_user {
        Some(_) => {
            return HttpResponse::Conflict().json(Response::<String> {
                status_code: 409,
                message: "Email sudah terdaftar, silakan gunakan email lain! 📧".to_string(),
                data: None, 
            });
        },
        None => {
            let hashed_password = hash_password(&user.password);
            let insert_result = sqlx::query(
                "INSERT INTO users (id, username, email, password) VALUES (?, ?, ?, ?)",
            )
            .bind(new_user_id)
            .bind(&user.username)
            .bind(&user.email)
            .bind(&hashed_password)
            .execute(pool.get_ref())
            .await;

            if let Err(err) = insert_result {
                return HttpResponse::InternalServerError().json(Response::<String> {
                    status_code: 500,
                    message: "Failed to register user: ".to_string() + &err.to_string(),
                    data: None, 
                });
            }   
        }
    }

    HttpResponse::Ok().json(Response::<String> {
        status_code: 200,
        message: "Data aman, lanjut proses registrasi! 🚀".to_string(),
        data: None, 
    })
}

pub async fn login(user: web::Json<auth_validation::LoginRequest>, pool: web::Data<sqlx::MySqlPool>) -> impl Responder {
    if let Err(errors) = user.validate() {
        return HttpResponse::BadRequest().json(Response::<String> {
            status_code: 400,
            message: "Validation Error".to_string(),
            data: Some(format!("{:?}", errors)),
        });
    }

    let user = user.into_inner();
    let existing_user_result = sqlx::query_as(
        "SELECT id, email, password AS hashed_password FROM users WHERE email = ? LIMIT 1",
    )
    .bind(&user.email)
    .fetch_optional(pool.get_ref())
    .await;

    let existing_user : Option<user_model::UserByEmailResponse> = match existing_user_result {
        Ok(user_opt) => user_opt,
        Err(_) => {
            return HttpResponse::Unauthorized().json(Response::<String> {
                status_code: 401,
                message: "Email tidak ditemukan, pastikan email benar! 📧".to_string(),
                data: None, 
            });
        }
    };

    let existing_user = match existing_user {
            Some(user) => user,
            None => {
                return HttpResponse::Unauthorized().json(Response::<String> {
                    status_code: 401,
                    message: "Email tidak ditemukan, pastikan email benar! 📧".to_string(),
                    data: None, 
                });
            }
    };

    if !lib::compare_password(&user.password, &existing_user.hashed_password) {
        return HttpResponse::Unauthorized().json(Response::<String> {
            status_code: 401,
            message: "Password salah, pastikan password benar! 🔒".to_string(),
            data: None, 
        });
    }

    let token = lib::generate_jwt(&existing_user.id).unwrap();

    HttpResponse::Ok().json(Response::<String> {
        status_code: 200,
        message: "Login successful! 🎉".to_string(),
        data: Some(token), 
    })
}

pub async fn me(auth: auth_middleware::AuthMiddleware) -> impl Responder {
    HttpResponse::Ok().json(Response::<String> {
        status_code: 200,
        message: "Data aman, lanjut proses! ".to_string(),
        data: Some(auth.user_id),
    })
}