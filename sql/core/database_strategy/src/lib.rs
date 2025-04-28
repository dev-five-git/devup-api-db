use async_trait::async_trait;
use model::column::DevupModelColumn;
use sqlx::{Any, Error, Pool, Transaction};

pub enum QueryParams {
    Number,
    QuestionMark,
}

#[async_trait]
pub trait DatabaseStrategy: Send + Sync {
    async fn has_revision(&self, pool: &Pool<Any>) -> Result<bool, Error>;
    async fn setup_revision(&self, tx: &mut Transaction<'_, Any>) -> Result<(), Error>;
    fn convert_sql_column_type(&self, column: &DevupModelColumn) -> String;
    fn get_query_params(&self) -> QueryParams;
    fn get_auto_increment_sql(&self) -> Option<String>;
    fn get_default_function_sql(&self, default: &str) -> String;
}
