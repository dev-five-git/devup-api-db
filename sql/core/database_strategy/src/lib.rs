use std::sync::Arc;

use async_trait::async_trait;
use model::{DevupModel, column::DevupModelColumn};
use serde_json::{Map, Value};
use sqlx::{Error, MySql, Postgres, Sqlite, Transaction};

pub enum QueryParams {
    Number,
    QuestionMark,
}

#[derive(Debug)]
pub struct SqlResult {
    pub instance: Map<String, Value>,
    pub instance_id: Map<String, Value>,
}

pub struct DatabaseStrategyOptions {
    pub max_connections: Option<u32>,
    pub min_connections: Option<u32>,
    pub max_lifetime: Option<u64>,
    pub idle_timeout: Option<u64>,
    pub url: String,
}

#[derive(Debug)]
pub enum DatabaseTransaction {
    Mysql(Transaction<'static, MySql>),
    Postgres(Transaction<'static, Postgres>),
    Sqlite(Transaction<'static, Sqlite>),
}

#[async_trait]
pub trait DatabaseStrategy: Send + Sync {
    async fn connect(&mut self, options: &DatabaseStrategyOptions) -> Result<(), Error>;
    async fn close(&mut self) -> Result<(), Error>;

    async fn has_revision(&self) -> Result<bool, Error>;
    async fn setup_revision(&self, tx: &mut DatabaseTransaction) -> Result<(), Error>;
    fn convert_sql_column_type(&self, column: &DevupModelColumn) -> String;

    async fn fetch_one(
        &self,
        query: &str,
        params: &[Value],
        tx: Option<&mut DatabaseTransaction>,
    ) -> Result<Value, Error>;
    async fn fetch_optional(
        &self,
        query: &str,
        params: &[Value],
        tx: Option<&mut DatabaseTransaction>,
    ) -> Result<Option<Value>, Error>;
    async fn fetch_all(
        &self,
        query: &str,
        params: &[Value],
        tx: Option<&mut DatabaseTransaction>,
    ) -> Result<Vec<Value>, Error>;
    async fn execute(
        &self,
        query: &str,
        params: &[Value],
        tx: Option<&mut DatabaseTransaction>,
    ) -> Result<(), Error>;

    async fn begin(&self) -> Result<DatabaseTransaction, Error>;
    async fn commit(&self, tx: &mut DatabaseTransaction) -> Result<(), Error>;
    async fn rollback(&self, tx: &mut DatabaseTransaction) -> Result<(), Error>;

    fn get_query_params(&self) -> QueryParams;
    fn get_auto_increment_sql(&self) -> Option<String>;
    fn get_default_function_sql(&self, default: &str) -> String;

    async fn insert_sql_and_return_instance(
        &self,
        model: Arc<DevupModel>,
        obj: &Value,
        tx: &mut DatabaseTransaction,
    ) -> Result<SqlResult, Error>;

    async fn update_sql(
        &self,
        model: Arc<DevupModel>,
        instance_id: &Map<String, Value>,
        obj: &Value,
        tx: &mut DatabaseTransaction,
    ) -> Result<SqlResult, Error>;

    async fn delete_sql(
        &self,
        model: Arc<DevupModel>,
        instance_id: &Map<String, Value>,
        tx: &mut DatabaseTransaction,
    ) -> Result<(), Error>;
}
