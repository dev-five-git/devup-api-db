use std::sync::Arc;

use async_trait::async_trait;
use database_strategy::DatabaseStrategy;
use database_strategy::InsertResult;
use database_strategy::QueryParams;
use devup_sql::where_query::generate_where_sql;
use devup_sql_json::any_row::AnyRowJson;
use inflections::case::to_snake_case;
use model::DevupModel;
use model::DevupModelFieldType;
use model::column::DevupModelColumn;
use model::column::DevupModelColumnType;
use serde_json::Map;
use serde_json::Value;
use sqlx::AnyConnection;
use sqlx::any::AnyRow;
use sqlx::{Any, Error, Executor, Pool, Row, Transaction};

pub struct MysqlDatabaseStrategy;

#[async_trait]
impl DatabaseStrategy for MysqlDatabaseStrategy {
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
            DevupModelColumnType::Integer => "INTEGER".to_string(),
            DevupModelColumnType::Float => "FLOAT".to_string(),
            DevupModelColumnType::Boolean => "BOOLEAN".to_string(),
            DevupModelColumnType::Text => "TEXT".to_string(),
            DevupModelColumnType::SmallInteger => "SMALLINT".to_string(),
            DevupModelColumnType::BigInteger => "BIGINT".to_string(),
            DevupModelColumnType::Number => "DECIMAL".to_string(),
            DevupModelColumnType::Date => "DATE".to_string(),
            DevupModelColumnType::Time(timezone) => {
                format!("TIME{}", if *timezone { " WITH TIME ZONE" } else { "" })
            }
            DevupModelColumnType::DateTime(timezone) => {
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
            DevupModelColumnType::Any => "JSON".to_string(),
            DevupModelColumnType::Array(_) => "JSON".to_string(),
            DevupModelColumnType::Tuple(_) => "JSON".to_string(),
            DevupModelColumnType::Object(_) => "JSON".to_string(),
            DevupModelColumnType::Schema(_) => "JSON".to_string(),
        }
    }

    fn get_query_params(&self) -> QueryParams {
        QueryParams::QuestionMark
    }

    fn get_auto_increment_sql(&self) -> Option<String> {
        Some("AUTO_INCREMENT".to_string())
    }

    fn get_default_function_sql(&self, default: &str) -> String {
        match default {
            _ => default.to_string(),
        }
    }

    // fn convert_value_to_sql_value(
    //     &self,
    //     value: String,
    //     column_type: &DevupModelColumnType,
    // ) -> String {
    //     match column_type {
    //         DevupModelColumnType::Date => format!("'{}'", value),
    //         DevupModelColumnType::Time { timezone } => format!("'{}'", value),
    //         DevupModelColumnType::DateTime { timezone } => format!("'{}'", value),
    //         _ => value,
    //     }
    // }

    async fn insert_sql_and_return_instance(
        &self,
        tx: &mut AnyConnection,
        model: Arc<DevupModel>,
        obj: &Value,
    ) -> Result<InsertResult, Error> {
        // if pk is single column, using last_insert_id()
        // if pk is multiple columns, using where pk = values(pk)
        let pk_field = model
            .fields
            .iter()
            .filter(|field| {
                if let DevupModelFieldType::Column(column) = field {
                    column.primary_key
                } else {
                    false
                }
            })
            .collect::<Vec<&DevupModelFieldType>>();

        // insert section
        let pk_field_len = pk_field.len();
        let pk_field = pk_field[0];
        let pk_field_name = pk_field.get_name();

        let mut fields = Vec::new();
        let mut values = Vec::new();
        for (key, value) in obj.as_object().unwrap().iter() {
            if key.starts_with("__devup_") {
                continue;
            }
            fields.push(to_snake_case(key));
            values.push(value.to_string());
        }
        let q = format!(
            "INSERT INTO {} ({}) VALUES ({})",
            to_snake_case(&model.name),
            fields.join(", "),
            values.iter().map(|_| "?").collect::<Vec<&str>>().join(", "),
        );

        let mut query = sqlx::query(&q);
        for value in values {
            query = query.bind(value);
        }
        query.execute(&mut *tx).await?;

        // select section
        if pk_field_len == 1 {
            let q = format!(
                "SELECT * FROM {} WHERE {} = LAST_INSERT_ID()",
                to_snake_case(&model.name),
                pk_field_name,
            );
            let result: AnyRow = sqlx::query(&q).fetch_one(&mut *tx).await?;
            let instance = AnyRowJson::from(result).0;
            let primary_key_field: String = pk_field.get_name();
            Ok(InsertResult {
                instance_id: {
                    let mut instance_id = Map::new();
                    let value = instance
                        .get(&primary_key_field)
                        .ok_or(Error::ColumnNotFound(primary_key_field.clone()))?;
                    instance_id.insert(primary_key_field, value.clone());
                    instance_id
                },
                instance,
            })
        } else {
            let q = format!(
                "SELECT * FROM {} WHERE {}",
                to_snake_case(&model.name),
                generate_where_sql(obj).unwrap(),
            );
            let query = sqlx::query(&q);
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
}
