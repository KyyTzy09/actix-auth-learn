use chrono::Utc;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Response<T> {
    pub status_code: u16,
    pub message: String,
    pub data: Option<T>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: i64,
}

pub fn generate_jwt(user_id: &str) -> Result<String, String> {
    let expiration = Utc::now()
        .checked_add_signed(chrono::Duration::hours(24))
        .expect("valid timestamp")
        .timestamp();

    let claims = Claims {
        sub: user_id.to_string(),
        exp: expiration,
    };

    let secret_key = std::env::var("JWT_SECRET").unwrap_or_else(|_| "secret".to_string());
    let token = jsonwebtoken::encode(
        &jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256),
        &claims,
        &jsonwebtoken::EncodingKey::from_secret(secret_key.as_ref()),
    )
    .map_err(|_| "Failed to generate JWT".to_string())?;

    Ok(token)
}

pub fn verify_jwt(token: &str) -> Result<Claims, String> {
    let secret_key = std::env::var("JWT_SECRET").unwrap_or_else(|_| "secret".to_string());
    let token_data = jsonwebtoken::decode::<Claims>(
        token,
        &jsonwebtoken::DecodingKey::from_secret(secret_key.as_ref()),
        &jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::HS256),
    )
    .map_err(|_| "Invalid JWT".to_string())?;

    Ok(token_data.claims)
}

pub fn hash_password(password: &str) -> String {
    bcrypt::hash(password, bcrypt::DEFAULT_COST).unwrap_or_else(|_| {
        panic!("Failed to hash password");
    })
}

pub fn compare_password(password: &str, hashed_password: &str) -> bool {
    match bcrypt::verify(password, hashed_password) {
        Ok(valid) => valid,
        Err(_) => false,
    }
}
