use async_trait::async_trait;
use database_strategy::DatabaseStrategy;
use sqlx::Any;
use sqlx::Error;
use sqlx::Executor;
use sqlx::Pool;
use sqlx::Row;

pub struct SqliteDatabaseStrategy;

#[async_trait]
impl DatabaseStrategy for SqliteDatabaseStrategy {
    /// check to exists devup_revisions table
    async fn has_revision(&self, pool: &Pool<Any>) -> Result<bool, Error> {
        let query: sqlx::query::Query<'_, Any, sqlx::any::AnyArguments<'_>> = sqlx::query(
            "SELECT COUNT(*) as count FROM sqlite_master WHERE type = 'table' AND name = 'devup_revisions'",
        );
        let result = pool.fetch_one(query).await?;
        Ok(result.try_get::<i32, usize>(0).unwrap_or(0) > 0)
    }
}
