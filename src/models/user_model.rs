
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct UserByEmailResponse {
    pub id: String,
    pub email: String,
    pub hashed_password: String,
}