use sqlx::PgPool;

pub struct ReplayDao {
    pub pool: PgPool,
}

impl ReplayDao {
    pub fn new(pool: PgPool) -> Self {
        ReplayDao { pool }
    }

    pub async fn create_table(&self) -> Result<(), sqlx::Error> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS replays (
                id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
                user_id UUID REFERENCES users(id),
                moves JSONB NOT NULL,
                game_type VARCHAR(16) NOT NULL,
                winner VARCHAR(16),
                created_at TIMESTAMPTZ DEFAULT NOW()
            )"
        ).execute(&self.pool).await?;
        Ok(())
    }
}
