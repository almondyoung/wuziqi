use sqlx::PgPool;

pub struct ProgressDao {
    pub pool: PgPool,
}

impl ProgressDao {
    pub fn new(pool: PgPool) -> Self {
        ProgressDao { pool }
    }

    pub async fn create_table(&self) -> Result<(), sqlx::Error> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS learning_progress (
                id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
                user_id UUID REFERENCES users(id),
                chapter_id VARCHAR(64) NOT NULL,
                completed_at TIMESTAMPTZ,
                puzzle_results JSONB DEFAULT '{}',
                attempt_count INTEGER DEFAULT 0,
                UNIQUE(user_id, chapter_id)
            )",
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
