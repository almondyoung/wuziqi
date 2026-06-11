use sqlx::PgPool;

pub struct UserDao {
    pub pool: PgPool,
}

impl UserDao {
    pub fn new(pool: PgPool) -> Self {
        UserDao { pool }
    }

    /// 创建用户表
    pub async fn create_table(&self) -> Result<(), sqlx::Error> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS users (
                id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
                username VARCHAR(255) UNIQUE NOT NULL,
                password_hash VARCHAR(255) NOT NULL,
                created_at TIMESTAMPTZ DEFAULT NOW()
            )",
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
