use actix_web::HttpResponse;
use validator::Validate;

use crate::{
    lib::{self, Response, hash_password},
    models::user_model,
    repositories::user_repository,
    validations::auth_validation,
};

pub struct AuthService {
    user_repo: user_repository::UserRepository,
}

impl AuthService {
    pub fn new(user_repo: user_repository::UserRepository) -> Self {
        Self {  user_repo }
    }

    pub async fn register(&self, user: auth_validation::RegisterRequest) -> HttpResponse {
        if let Err(errors) = user.validate() {
            return HttpResponse::BadRequest().json(Response::<String> {
                status_code: 400,
                message: "Validation Error".to_string(),
                data: Some(format!("{:?}", errors)),
            });
        }

        let new_user_id = uuid::Uuid::new_v4().to_string();

        let existing_user_result = self
            .user_repo
            .find_user_by_email(&user.email)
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
            }
            None => {
                let hashed_password = hash_password(&user.password);
                let insert_result = self
                    .user_repo
                    .create_user(&new_user_id, &user.email, &hashed_password, &user.username)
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

    pub async fn login(&self, user: auth_validation::LoginRequest) -> HttpResponse {
        if let Err(errors) = user.validate() {
            return HttpResponse::BadRequest().json(Response::<String> {
                status_code: 400,
                message: "Validation Error".to_string(),
                data: Some(format!("{:?}", errors)),
            });
        }

        let existing_user_result = self
            .user_repo
            .find_user_by_email(&user.email)
            .await;

        let existing_user: Option<user_model::UserByEmailResponse> = match existing_user_result {
            Ok(user_opt) => user_opt,
            Err(_) => {
                return HttpResponse::InternalServerError().json(Response::<String> {
                    status_code: 500,
                    message: "Internal Server Error".to_string(),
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
}
