
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct UserByEmailResponse {
    pub id: String,
    pub email: String,
    pub hashed_password: String,
}