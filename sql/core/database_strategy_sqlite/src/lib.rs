use std::sync::Arc;

use async_trait::async_trait;
use database_strategy::{BindWrapper, DatabaseStrategy, InsertResult, QueryParams};
use devup_sql_json::any_row::AnyRowJson;
use inflections::case::to_snake_case;
use model::{
    DevupModel, DevupModelFieldType,
    column::{DevupModelColumn, DevupModelColumnType},
};
use serde_json::{Map, Value};
use sqlx::{
    Any, AnyConnection, Error, Executor, Pool, Row, Sqlite, SqliteConnection, Transaction,
    any::{AnyQueryResult, AnyRow},
    sqlite::{SqliteQueryResult, SqliteRow},
};

pub struct SqliteDatabaseStrategy;

#[async_trait]
impl DatabaseStrategy for SqliteDatabaseStrategy {
    /// check to exists devup_revisions table
    async fn has_revision(&self, pool: &Pool<Any>) -> Result<bool, Error> {
        let query: sqlx::query::Query<'_, Any, sqlx::any::AnyArguments<'_>> = sqlx::query(
            "SELECT COUNT(*) as count FROM sqlite_master WHERE type = 'table' AND name = 'devup_revision'",
        );
        let result = pool.fetch_one(query).await?;
        Ok(result.try_get::<i32, usize>(0).unwrap_or(0) > 0)
    }

    async fn setup_revision(&self, tx: &mut Transaction<'_, Any>) -> Result<(), Error> {
        tx.execute(sqlx::query("CREATE TABLE devup_revision (version INT NOT NULL PRIMARY KEY, created_at DATETIME DEFAULT CURRENT_TIMESTAMP)")).await?;
        Ok(())
    }

    fn convert_sql_column_type(&self, column: &DevupModelColumn) -> String {
        match &column.r#type {
            DevupModelColumnType::String(length) => format!("VARCHAR({})", length),
            DevupModelColumnType::Integer => "INTEGER".to_string(),
            DevupModelColumnType::Text => "TEXT".to_string(),
            DevupModelColumnType::Boolean => "BOOLEAN".to_string(),
            DevupModelColumnType::SmallInteger => "SMALLINT".to_string(),
            DevupModelColumnType::BigInteger => "BIGINT".to_string(),
            DevupModelColumnType::Float => "FLOAT".to_string(),
            DevupModelColumnType::Number => "DECIMAL".to_string(),
            DevupModelColumnType::Date => "DATE".to_string(),
            DevupModelColumnType::Time(_) => "TIME".to_string(),
            DevupModelColumnType::DateTime(_) => "DATETIME".to_string(),
            DevupModelColumnType::Binary => "BLOB".to_string(),
            DevupModelColumnType::Enum(hash_set) => {
                format!(
                    "ENUM({})",
                    hash_set
                        .iter()
                        .map(|s| format!("'{}'", s))
                        .collect::<Vec<String>>()
                        .join(", ")
                )
            }
            DevupModelColumnType::Array(_) => "JSON".to_string(),
            DevupModelColumnType::Tuple(_) => "JSON".to_string(),
            DevupModelColumnType::Object(_) => "JSON".to_string(),
            DevupModelColumnType::Schema(_) => "JSON".to_string(),
            DevupModelColumnType::Any => "JSON".to_string(),
        }
    }

    fn get_query_params(&self) -> QueryParams {
        QueryParams::Number
    }

    fn get_auto_increment_sql(&self) -> Option<String> {
        None
    }

    fn get_default_function_sql(&self, default: &str) -> String {
        match default {
            "now()" => "CURRENT_TIMESTAMP".to_string(),
            _ => default.to_string(),
        }
    }

    async fn insert_sql_and_return_instance(
        &self,
        tx: &mut AnyConnection,
        model: Arc<DevupModel>,
        obj: &Value,
    ) -> Result<InsertResult, Error> {
        // if pk is single column, using last_insert_id()

        let mut fields = Vec::new();
        let mut values = Vec::new();
        for (key, value) in obj.as_object().unwrap().iter() {
            if key.starts_with("__devup_") {
                continue;
            }
            let model_field_type = model
                .fields
                .iter()
                .find_map(|field| {
                    if let DevupModelFieldType::Column(column) = field {
                        if &column.name == key {
                            Some(&column.r#type)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                })
                .unwrap_or(&DevupModelColumnType::Any);
            if let DevupModelColumnType::DateTime(_) = model_field_type {
                fields.push(to_snake_case(key));
                values.push(BindWrapper::Direct(value.clone()));
            } else {
                fields.push(to_snake_case(key));
                values.push(BindWrapper::Direct(value.clone()));
            }
        }
        println!("fields: {:?}", fields);
        println!("values: {:?}", values);
        // insert section
        let q = format!(
            "INSERT INTO {} ({}) VALUES ({}) RETURNING *",
            to_snake_case(&model.name),
            fields.join(", "),
            values
                .iter()
                .enumerate()
                .map(|(idx, v)| match &v {
                    BindWrapper::Bind(_) => "?".to_string(),
                    BindWrapper::Direct(value) => {
                        if value.is_string() {
                            format!("\"{}\"", value.as_str().unwrap())
                        } else {
                            value.to_string()
                        }
                    }
                })
                .collect::<Vec<String>>()
                .join(", "),
        );
        println!("q: {}", q);

        let mut query = sqlx::query(&q);

        for value in values {
            if let BindWrapper::Bind(value) = value {
                println!("value: {:?}", value);
                if value.is_string() {
                    query = query.bind(value.as_str().unwrap().to_string());
                } else {
                    query = query.bind(value.to_string());
                }
            }
        }

        // let result: AnyQueryResult = query.execute(&mut *tx).await?;
        let result: AnyRow = query.fetch_one(&mut *tx).await?;
        let instance = AnyRowJson::from(result).0;
        Ok(InsertResult {
            instance_id: {
                let mut instance_id = Map::new();
                for field in &model.fields {
                    if let DevupModelFieldType::Column(column) = field {
                        if column.primary_key {
                            instance_id.insert(
                                column.name.clone(),
                                instance
                                    .get(&column.name)
                                    .ok_or(Error::ColumnNotFound(column.name.clone()))?
                                    .clone(),
                            );
                        }
                    }
                }
                instance_id
            },
            instance,
        })
    }
}
