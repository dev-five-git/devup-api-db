use std::sync::Arc;

use async_trait::async_trait;
use model::{
    DevupModel,
    column::{DevupModelColumn, DevupModelColumnType},
};
use serde_json::{Map, Value};
use sqlx::{Any, AnyConnection, Error, Pool, Transaction};

pub enum QueryParams {
    Number,
    QuestionMark,
}

pub struct InsertResult {
    pub instance: Map<String, Value>,
    pub instance_id: Map<String, Value>,
}

#[derive(Debug)]
pub enum BindWrapper {
    Bind(Value),
    Direct(Value),
}

#[async_trait]
pub trait DatabaseStrategy: Send + Sync {
    async fn has_revision(&self, pool: &Pool<Any>) -> Result<bool, Error>;
    async fn setup_revision(&self, tx: &mut Transaction<'_, Any>) -> Result<(), Error>;
    fn convert_sql_column_type(&self, column: &DevupModelColumn) -> String;
    // fn convert_value_to_sql_value(
    //     &self,
    //     value: String,
    //     column_type: &DevupModelColumnType,
    // ) -> String;
    fn get_query_params(&self) -> QueryParams;
    fn get_auto_increment_sql(&self) -> Option<String>;
    fn get_default_function_sql(&self, default: &str) -> String;
    async fn insert_sql_and_return_instance(
        &self,
        tx: &mut AnyConnection,
        model: Arc<DevupModel>,
        obj: &Value,
    ) -> Result<InsertResult, Error>;
}
