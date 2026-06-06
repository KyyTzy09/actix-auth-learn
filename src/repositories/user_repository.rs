use crate::models::{self, table_model, user_model};

pub struct UserRepository {
    pool: sqlx::MySqlPool,
}

impl UserRepository {
    pub fn new(pool: sqlx::MySqlPool) -> Self {
        UserRepository { pool }
    }

    pub async fn create_user(
        &self,
        new_user_id: &str,
        email: &str,
        hashed_password: &str,
        username: &str,
    ) -> Result<(), sqlx::Error> {
        let result =
            sqlx::query("INSERT INTO users (id, username, email, password) VALUES (?, ?, ?, ?)")
                .bind(new_user_id)
                .bind(&username)
                .bind(&email)
                .bind(&hashed_password)
                .fetch_one(&self.pool)
                .await;

        match result {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    pub async fn find_user_by_email(
        &self,
        email: &str,
    ) -> Result<Option<user_model::UserByEmailResponse>, sqlx::Error> {
        let result = sqlx::query_as(
            "SELECT id, email, password AS hashed_password FROM users WHERE email = ? LIMIT 1",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await;

        match result {
            Ok(user_opt) => Ok(user_opt),
            Err(err) => Err(err),
        }
    }
}
