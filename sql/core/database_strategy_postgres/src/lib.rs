use async_trait::async_trait;
use database_strategy::DatabaseStrategy;
use sqlx::Any;
use sqlx::Error;
use sqlx::Executor;
use sqlx::Pool;
use sqlx::Row;

pub struct PostgresDatabaseStrategy;

#[async_trait]
impl DatabaseStrategy for PostgresDatabaseStrategy {
    /// check to exists devup_revisions table
    async fn has_revision(&self, pool: &Pool<Any>) -> Result<bool, Error> {
        let query: sqlx::query::Query<'_, Any, sqlx::any::AnyArguments<'_>> = sqlx::query(
            "SELECT COUNT(*) as count FROM information_schema.tables WHERE table_name = 'devup_revisions'",
        );
        let result = pool.fetch_one(query).await?;
        Ok(result.try_get::<i32, usize>(0).unwrap_or(0) > 0)
    }
}
