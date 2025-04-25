use async_trait::async_trait;
use sqlx::{Any, Error, Pool};

#[async_trait]
pub trait DatabaseStrategy: Send + Sync {
    async fn has_revision(&self, pool: &Pool<Any>) -> Result<bool, Error>;
}
