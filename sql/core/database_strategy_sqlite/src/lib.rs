use async_trait::async_trait;
use database_strategy::{DatabaseStrategy, QueryParams};
use model::column::{DevupModelColumn, DevupModelColumnType};
use sqlx::{Any, Error, Executor, Pool, Row, Transaction};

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
        tx.execute(sqlx::query("CREATE TABLE devup_revision (version INT NOT NULL PRIMARY KEY, created_at TEXT DEFAULT CURRENT_TIMESTAMP)")).await?;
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
            DevupModelColumnType::Time { timezone } => {
                format!("TIME{}", if *timezone { " WITH TIME ZONE" } else { "" })
            }
            DevupModelColumnType::DateTime { timezone } => {
                format!("DATETIME{}", if *timezone { " WITH TIME ZONE" } else { "" })
            }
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
}
