use std::{sync::Arc, time::Duration};

use async_trait::async_trait;
use database_strategy::{
    DatabaseStrategy, DatabaseStrategyOptions, DatabaseTransaction, QueryParams, SqlResult,
};
use inflections::case::to_snake_case;
use model::{
    DevupModel, DevupModelFieldType,
    column::{DevupModelColumn, DevupModelColumnType},
};
use serde_json::{Map, Value};
use sql_utils::generate_where_sql;
use sqlx::{MySql, TransactionManager};

use sqlx::{
    Error, Executor, Pool, Row,
    any::install_default_drivers,
    mysql::{MySqlPoolOptions, MySqlTransactionManager},
};

#[derive(Debug, Default)]
pub struct MysqlDatabaseStrategy {
    pool: Option<Pool<MySql>>,
}

#[async_trait]
impl DatabaseStrategy for MysqlDatabaseStrategy {
    async fn connect(&mut self, options: &DatabaseStrategyOptions) -> Result<(), Error> {
        install_default_drivers();
        let mut pool = MySqlPoolOptions::new();
        if let Some(max_connections) = options.max_connections {
            pool = pool.max_connections(max_connections);
        }
        if let Some(min_connections) = options.min_connections {
            pool = pool.min_connections(min_connections);
        }
        if let Some(max_lifetime) = options.max_lifetime {
            pool = pool.max_lifetime(Duration::from_secs(max_lifetime));
        }
        if let Some(idle_timeout) = options.idle_timeout {
            pool = pool.idle_timeout(Duration::from_secs(idle_timeout));
        }

        self.pool = Some(pool.connect(&options.url).await?);
        Ok(())
    }

    async fn close(&mut self) -> Result<(), Error> {
        self.pool.take().ok_or(Error::PoolClosed)?.close().await;
        Ok(())
    }

    async fn fetch_one(
        &self,
        query: &str,
        params: &[Value],
        tx: Option<&mut DatabaseTransaction>,
    ) -> Result<Value, Error> {
        let mut query = sqlx::query::<MySql>(query);
        for param in params {
            query = query.bind(param);
        }
        match tx {
            Some(tx) => {
                if let DatabaseTransaction::Mysql(tx) = tx {
                    query.fetch_one(&mut **tx).await?.try_get::<Value, usize>(0)
                } else {
                    Err(Error::BeginFailed)
                }
            }
            None => query
                .fetch_one(self.pool.as_ref().ok_or(Error::PoolClosed)?)
                .await?
                .try_get::<Value, usize>(0),
        }
    }

    async fn fetch_optional(
        &self,
        query: &str,
        params: &[Value],
        tx: Option<&mut DatabaseTransaction>,
    ) -> Result<Option<Value>, Error> {
        let mut query = sqlx::query::<MySql>(query);
        for param in params {
            query = query.bind(param);
        }
        match tx {
            Some(tx) => {
                if let DatabaseTransaction::Mysql(tx) = tx {
                    Ok(query
                        .fetch_optional(&mut **tx)
                        .await?
                        .map(|row| row.try_get::<Value, usize>(0).unwrap_or(Value::Null)))
                } else {
                    Err(Error::BeginFailed)
                }
            }
            None => Ok(query
                .fetch_optional(self.pool.as_ref().ok_or(Error::PoolClosed)?)
                .await?
                .map(|row| row.try_get::<Value, usize>(0).unwrap_or(Value::Null))),
        }
    }

    async fn fetch_all(
        &self,
        query: &str,
        params: &[Value],
        tx: Option<&mut DatabaseTransaction>,
    ) -> Result<Vec<Value>, Error> {
        let mut query = sqlx::query::<MySql>(query);
        for param in params {
            query = query.bind(param);
        }
        match tx {
            Some(tx) => {
                if let DatabaseTransaction::Mysql(tx) = tx {
                    Ok(query
                        .fetch_all(&mut **tx)
                        .await?
                        .iter()
                        .map(|row| row.try_get::<Value, usize>(0).unwrap_or(Value::Null))
                        .collect::<Vec<Value>>())
                } else {
                    Err(Error::BeginFailed)
                }
            }
            None => Ok(query
                .fetch_all(self.pool.as_ref().ok_or(Error::PoolClosed)?)
                .await?
                .iter()
                .map(|row| row.try_get::<Value, usize>(0).unwrap_or(Value::Null))
                .collect::<Vec<Value>>()),
        }
    }

    async fn execute(
        &self,
        query: &str,
        params: &[Value],
        tx: Option<&mut DatabaseTransaction>,
    ) -> Result<(), Error> {
        let mut query = sqlx::query::<MySql>(query);
        for param in params {
            query = query.bind(param);
        }
        match tx {
            Some(tx) => {
                if let DatabaseTransaction::Mysql(tx) = tx {
                    query.execute(&mut **tx).await?;
                    Ok(())
                } else {
                    Err(Error::BeginFailed)
                }
            }
            None => {
                query
                    .execute(self.pool.as_ref().ok_or(Error::PoolClosed)?)
                    .await?;
                Ok(())
            }
        }
    }

    async fn begin(&self) -> Result<DatabaseTransaction, Error> {
        let pool = self.pool.as_ref().ok_or(Error::PoolClosed)?;
        let tx = pool.begin().await?;
        Ok(DatabaseTransaction::Mysql(tx))
    }

    async fn commit(&self, tx: &mut DatabaseTransaction) -> Result<(), Error> {
        match tx {
            DatabaseTransaction::Mysql(tx) => {
                MySqlTransactionManager::commit(tx).await?;
                Ok(())
            }
            _ => Err(Error::BeginFailed),
        }
    }

    async fn rollback(&self, tx: &mut DatabaseTransaction) -> Result<(), Error> {
        match tx {
            DatabaseTransaction::Mysql(tx) => {
                MySqlTransactionManager::rollback(tx).await?;
                Ok(())
            }
            _ => Err(Error::BeginFailed),
        }
    }

    /// check to exists devup_revisions table
    async fn has_revision(&self) -> Result<bool, Error> {
        Ok(self.fetch_one("SELECT COUNT(*) as count FROM information_schema.tables WHERE table_name = 'devup_revision'", &[], None).await?.as_u64().unwrap_or(0) > 0)
    }

    async fn setup_revision(&self, tx: &mut DatabaseTransaction) -> Result<(), Error> {
        if let DatabaseTransaction::Mysql(tx) = tx {
            tx.execute(sqlx::query("CREATE TABLE devup_revision (version INT NOT NULL PRIMARY KEY, created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP)")).await?;
        }
        Ok(())
    }

    fn convert_sql_column_type(&self, column: &DevupModelColumn) -> String {
        match &column.r#type {
            DevupModelColumnType::String(length) => format!("VARCHAR({length})"),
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
                        .map(|s| format!("'{s}'"))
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
        default.to_string()
    }

    async fn insert_sql_and_return_instance(
        &self,
        model: Arc<DevupModel>,
        obj: &Value,
        tx: &mut DatabaseTransaction,
    ) -> Result<SqlResult, Error> {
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
            values.push(value.clone());
        }
        let q = format!(
            "INSERT INTO {} ({}) VALUES ({})",
            to_snake_case(&model.name),
            fields.join(", "),
            values.iter().map(|_| "?").collect::<Vec<&str>>().join(", "),
        );

        self.execute(&q, &values, Some(tx)).await?;

        // select section
        if pk_field_len == 1 {
            let q = format!(
                "SELECT * FROM {} WHERE {} = LAST_INSERT_ID()",
                to_snake_case(&model.name),
                pk_field_name,
            );
            let instance = self.fetch_one(&q, &[], Some(tx)).await?;
            let primary_key_field: String = pk_field.get_name();
            Ok(SqlResult {
                instance_id: {
                    let mut instance_id = Map::new();
                    let value = instance
                        .get(&primary_key_field)
                        .ok_or(Error::ColumnNotFound(primary_key_field.clone()))?;
                    instance_id.insert(primary_key_field, value.clone());
                    instance_id
                },
                instance: instance.as_object().unwrap().clone(),
            })
        } else {
            let q = format!(
                "SELECT * FROM {} WHERE {}",
                to_snake_case(&model.name),
                generate_where_sql(obj).unwrap(),
            );
            let instance = self.fetch_one(&q, &[], Some(tx)).await?;
            Ok(SqlResult {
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
                instance: instance.as_object().unwrap().clone(),
            })
        }
    }

    async fn update_sql(
        &self,
        model: Arc<DevupModel>,
        instance_id: &Map<String, Value>,
        obj: &Value,
        tx: &mut DatabaseTransaction,
    ) -> Result<SqlResult, Error> {
        let mut fields = Vec::new();
        let mut values = Vec::new();
        for (key, value) in obj
            .as_object()
            .ok_or(Error::Protocol("Wrong object".to_string()))?
            .iter()
        {
            if key.starts_with("__devup_") {
                continue;
            }
            fields.push(to_snake_case(key));
            values.push(value.clone());
        }
        let q = format!(
            "UPDATE {} SET {} WHERE {}",
            to_snake_case(&model.name),
            model
                .fields
                .iter()
                .filter_map(|field| {
                    if let DevupModelFieldType::Column(column) = field {
                        Some(format!("{} = ?", to_snake_case(&column.name)))
                    } else {
                        None
                    }
                })
                .collect::<Vec<String>>()
                .join(", "),
            generate_where_sql(&Value::Object(instance_id.clone()))?
        );
        self.execute(&q, &values, Some(tx)).await?;
        Ok(SqlResult {
            instance_id: instance_id.clone(),
            instance: obj.as_object().unwrap().clone(),
        })
    }

    async fn delete_sql(
        &self,
        model: Arc<DevupModel>,
        instance_id: &Map<String, Value>,
        tx: &mut DatabaseTransaction,
    ) -> Result<(), Error> {
        let q = format!(
            "DELETE FROM {} WHERE {}",
            to_snake_case(&model.name),
            generate_where_sql(&Value::Object(instance_id.clone()))?
        );
        self.execute(&q, &[], Some(tx)).await?;
        Ok(())
    }
}
