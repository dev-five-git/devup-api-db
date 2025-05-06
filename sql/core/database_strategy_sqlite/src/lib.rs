use std::{sync::Arc, time::Duration};

use async_trait::async_trait;
use database_strategy::{
    DatabaseStrategy, DatabaseStrategyOptions, DatabaseTransaction, InsertResult, QueryParams,
};
use inflections::case::to_snake_case;
use model::{
    DevupModel, DevupModelFieldType,
    column::{DevupModelColumn, DevupModelColumnType},
};
use serde_json::{Map, Value};
use sqlx::{
    Column, Error, Executor, Pool, Row, Sqlite, ValueRef,
    any::install_default_drivers,
    sqlite::{
        SqlitePoolOptions, SqliteQueryResult, SqliteRow, SqliteTransactionManager, SqliteTypeInfo,
    },
};

use sqlx::TransactionManager;

#[derive(Debug, Default)]
pub struct SqliteDatabaseStrategy {
    pool: Option<Pool<Sqlite>>,
}

#[async_trait]
impl DatabaseStrategy for SqliteDatabaseStrategy {
    async fn connect(&mut self, options: &DatabaseStrategyOptions) -> Result<(), Error> {
        install_default_drivers();
        let mut pool = SqlitePoolOptions::new();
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

        let pool = pool.connect(&options.url).await?;
        self.pool = Some(pool);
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
        let mut query = sqlx::query(query);
        for param in params {
            if let Some(value) = param.as_str() {
                query = query.bind(value);
            } else {
                query = query.bind(param);
            }
        }

        match tx {
            Some(tx) => {
                if let DatabaseTransaction::Sqlite(tx) = tx {
                    Ok(query
                        .fetch_one(&mut **tx)
                        .await
                        .and_then(|row| SqliteRowJson::try_from(row))?
                        .into())
                } else {
                    Err(Error::BeginFailed)
                }
            }
            None => Ok(query
                .fetch_one(self.pool.as_ref().ok_or(Error::PoolClosed)?)
                .await
                .and_then(|row| SqliteRowJson::try_from(row))?
                .into()),
        }
    }

    async fn fetch_optional(
        &self,
        query: &str,
        params: &[Value],
        tx: Option<&mut DatabaseTransaction>,
    ) -> Result<Option<Value>, Error> {
        let mut query = sqlx::query(query);
        for param in params {
            if let Some(value) = param.as_str() {
                query = query.bind(value);
            } else {
                query = query.bind(param);
            }
        }

        match tx {
            Some(tx) => {
                if let DatabaseTransaction::Sqlite(tx) = tx {
                    Ok(query
                        .fetch_optional(&mut **tx)
                        .await?
                        .and_then(|row| Some(SqliteRowJson::try_from(row)))
                        .transpose()?
                        .map(|e| e.into()))
                } else {
                    Err(Error::BeginFailed)
                }
            }
            None => Ok(query
                .fetch_optional(self.pool.as_ref().ok_or(Error::PoolClosed)?)
                .await?
                .and_then(|row| Some(SqliteRowJson::try_from(row)))
                .transpose()?
                .map(|row| row.into())),
        }
    }

    async fn fetch_all(
        &self,
        query: &str,
        params: &[Value],
        tx: Option<&mut DatabaseTransaction>,
    ) -> Result<Vec<Value>, Error> {
        let mut query = sqlx::query(query);
        for param in params {
            if let Some(value) = param.as_str() {
                query = query.bind(value);
            } else {
                query = query.bind(param);
            }
        }
        match tx {
            Some(tx) => {
                if let DatabaseTransaction::Sqlite(tx) = tx {
                    Ok(query
                        .fetch_all(&mut **tx)
                        .await?
                        .into_iter()
                        .map(|row| SqliteRowJson::try_from(row).map(|row| row.into()))
                        .collect::<Result<Vec<Value>, Error>>()?)
                } else {
                    Err(Error::BeginFailed)
                }
            }
            None => Ok(query
                .fetch_all(self.pool.as_ref().ok_or(Error::PoolClosed)?)
                .await?
                .into_iter()
                .map(|row| SqliteRowJson::try_from(row).map(|row| row.into()))
                .collect::<Result<Vec<Value>, Error>>()?),
        }
    }

    async fn execute(
        &self,
        query: &str,
        params: &[Value],
        tx: Option<&mut DatabaseTransaction>,
    ) -> Result<(), Error> {
        let mut query = sqlx::query(query);
        for param in params {
            if let Some(value) = param.as_str() {
                query = query.bind(value);
            } else {
                query = query.bind(param);
            }
        }
        match tx {
            Some(tx) => {
                if let DatabaseTransaction::Sqlite(tx) = tx {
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
        Ok(DatabaseTransaction::Sqlite(tx))
    }

    async fn commit(&self, tx: &mut DatabaseTransaction) -> Result<(), Error> {
        match tx {
            DatabaseTransaction::Sqlite(tx) => {
                SqliteTransactionManager::commit(&mut **tx).await?;
                Ok(())
            }
            _ => Err(Error::BeginFailed),
        }
    }

    async fn rollback(&self, tx: &mut DatabaseTransaction) -> Result<(), Error> {
        match tx {
            DatabaseTransaction::Sqlite(tx) => {
                SqliteTransactionManager::rollback(&mut **tx).await?;
                Ok(())
            }
            _ => Err(Error::BeginFailed),
        }
    }
    /// check to exists devup_revisions table
    ///
    async fn has_revision(&self) -> Result<bool, Error> {
        Ok(self.fetch_one("SELECT COUNT(*) as count FROM sqlite_master WHERE type = 'table' AND name = 'devup_revision'", &[],None).await?.as_u64().unwrap_or(0) > 0)
    }

    async fn setup_revision(&self, tx: &mut DatabaseTransaction) -> Result<(), Error> {
        if let DatabaseTransaction::Sqlite(tx) = tx {
            tx.execute(sqlx::query("CREATE TABLE devup_revision (version INT NOT NULL PRIMARY KEY, created_at DATETIME DEFAULT CURRENT_TIMESTAMP)")).await?;
        }
        Ok(())
    }

    fn convert_sql_column_type(&self, column: &DevupModelColumn) -> String {
        match &column.r#type {
            DevupModelColumnType::String(length) => format!("VARCHAR({length})"),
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
                        .map(|s| format!("'{s}'"))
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
        model: Arc<DevupModel>,
        obj: &Value,
        tx: &mut DatabaseTransaction,
    ) -> Result<InsertResult, Error> {
        // if pk is single column, using last_insert_id()

        let mut fields = Vec::new();
        let mut values = Vec::new();
        for (key, value) in obj.as_object().unwrap().iter() {
            if key.starts_with("__devup_") {
                continue;
            }
            fields.push(to_snake_case(key));
            values.push(value.clone());
        }
        // insert section
        let q = format!(
            "INSERT INTO {} ({}) VALUES ({}) RETURNING *",
            to_snake_case(&model.name),
            fields.join(", "),
            values
                .iter()
                .enumerate()
                .map(|(idx, v)| "?".to_string())
                .collect::<Vec<String>>()
                .join(", "),
        );

        let instance = self.fetch_one(&q, &values, Some(tx)).await?;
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
            instance: instance.as_object().unwrap().clone(),
        })
    }
}
pub struct SqliteRowJson(Value);

impl From<SqliteRowJson> for Value {
    fn from(row: SqliteRowJson) -> Self {
        row.0
    }
}

impl TryFrom<SqliteRow> for SqliteRowJson {
    type Error = Error;
    fn try_from(row: SqliteRow) -> Result<Self, Self::Error> {
        let mut res = Map::new();
        for col in row.columns() {
            let ty = col.type_info();
            let value = get_value_from_type_info(&ty.to_string(), &row, col.ordinal(), true)?;
            res.insert(col.name().to_string(), value);
        }
        Ok(SqliteRowJson(res.into()))
    }
}
fn get_value_from_type_info(
    ty: &str,
    row: &SqliteRow,
    col_ordinal: usize,
    first: bool,
) -> Result<Value, Error> {
    match ty {
        "INTEGER" => Ok(row.get::<i64, usize>(col_ordinal).into()),
        "TEXT" => Ok(row.get::<String, usize>(col_ordinal).into()),
        "NULL" => {
            if !first {
                Ok(Value::Null)
            } else {
                get_value_from_type_info(
                    row.try_get_raw(col_ordinal)
                        .unwrap()
                        .type_info()
                        .to_string()
                        .as_str(),
                    row,
                    col_ordinal,
                    false,
                )
            }
        }
        "BOOLEAN" => Ok(row.get::<bool, usize>(col_ordinal).into()),
        "SMALLINT" => Ok(row.get::<i32, usize>(col_ordinal).into()),
        "BIGINT" => Ok(row.get::<i64, usize>(col_ordinal).into()),
        "REAL" => Ok(row.get::<f64, usize>(col_ordinal).into()),
        "DOUBLE" => Ok(row.get::<f64, usize>(col_ordinal).into()),
        "BLOB" => Ok(row.get::<Vec<u8>, usize>(col_ordinal).into()),
        "DATE" => Ok(row.get::<String, usize>(col_ordinal).into()),
        "TIME" => Ok(row.get::<String, usize>(col_ordinal).into()),
        "DATETIME" => Ok(row.get::<String, usize>(col_ordinal).into()),
        _ => Err(Error::ColumnDecode {
            index: col_ordinal.to_string(),
            source: ty.into(),
        }),
    }
}
