use std::sync::Arc;

use async_trait::async_trait;
use database_strategy::{DatabaseStrategy, InsertResult, QueryParams};
use devup_sql_json::any_row::AnyRowJson;
use inflections::case::to_snake_case;
use model::{
    DevupModel, DevupModelFieldType,
    column::{DevupModelColumn, DevupModelColumnType},
};
use serde_json::{Map, Value};
use sqlx::{Any, AnyConnection, Error, Executor, Pool, Row, Transaction, any::AnyRow};

pub struct PostgresDatabaseStrategy;

#[async_trait]
impl DatabaseStrategy for PostgresDatabaseStrategy {
    /// check to exists devup_revisions table
    async fn has_revision(&self, pool: &Pool<Any>) -> Result<bool, Error> {
        let query: sqlx::query::Query<'_, Any, sqlx::any::AnyArguments<'_>> = sqlx::query(
            "SELECT COUNT(*) as count FROM information_schema.tables WHERE table_name = 'devup_revision'",
        );
        let result = pool.fetch_one(query).await?;
        Ok(result.try_get::<i32, usize>(0).unwrap_or(0) > 0)
    }

    async fn setup_revision(&self, tx: &mut Transaction<'_, Any>) -> Result<(), Error> {
        tx.execute(sqlx::query("CREATE TABLE devup_revision (version INT NOT NULL PRIMARY KEY, created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP)")).await?;
        Ok(())
    }

    fn convert_sql_column_type(&self, column: &DevupModelColumn) -> String {
        match &column.r#type {
            DevupModelColumnType::String(length) => format!("VARCHAR({})", length),
            DevupModelColumnType::Integer => {
                if column.auto_increment {
                    "SERIAL".to_string()
                } else {
                    "INTEGER".to_string()
                }
            }
            DevupModelColumnType::Text => "TEXT".to_string(),
            DevupModelColumnType::Boolean => "BOOLEAN".to_string(),
            DevupModelColumnType::SmallInteger => "SMALLINT".to_string(),
            DevupModelColumnType::BigInteger => "BIGINT".to_string(),
            DevupModelColumnType::Float => "FLOAT".to_string(),
            DevupModelColumnType::Number => "DECIMAL".to_string(),
            DevupModelColumnType::Date => "DATE".to_string(),
            DevupModelColumnType::Time(timezone) => {
                format!("TIME{}", if *timezone { " WITH TIME ZONE" } else { "" })
            }
            DevupModelColumnType::DateTime(timezone) => {
                format!("DATETIME{}", if *timezone { " WITH TIME ZONE" } else { "" })
            }
            DevupModelColumnType::Binary => "BYTEA".to_string(),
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
            DevupModelColumnType::Any => "JSONB".to_string(),
            DevupModelColumnType::Array(_) => "JSONB".to_string(),
            DevupModelColumnType::Tuple(_) => "JSONB".to_string(),
            DevupModelColumnType::Object(_) => "JSONB".to_string(),
            DevupModelColumnType::Schema(_) => "JSONB".to_string(),
        }
    }

    fn get_query_params(&self) -> QueryParams {
        QueryParams::QuestionMark
    }

    fn get_auto_increment_sql(&self) -> Option<String> {
        None
    }

    fn get_default_function_sql(&self, default: &str) -> String {
        match default {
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
            fields.push(to_snake_case(key));
            values.push(value.to_string());
        }
        // insert section
        let q = format!(
            "INSERT INTO {} ({}) VALUES ({}) RETURNING *",
            to_snake_case(&model.name),
            fields.join(", "),
            values.iter().map(|_| "?").collect::<Vec<&str>>().join(", "),
        );
        let mut query = sqlx::query(&q);
        for value in values {
            query = query.bind(value);
        }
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
