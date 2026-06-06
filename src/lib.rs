use serde::{Deserialize, Serialize};


#[derive(Debug, Serialize, Deserialize)]
pub struct Response<T> {
    pub status_code: u16,
    pub message: String,
    pub data: Option<T>, 
}

pub fn hash_password(password: &str) -> String {
    bcrypt::hash(password, bcrypt::DEFAULT_COST).unwrap_or_else(|_| {
        panic!("Failed to hash password");
    })
}
