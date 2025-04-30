mod migrate;
mod object;

use database_strategy::DatabaseStrategy;
use devup_database::{DevupSqlPool, DevupSqlPoolOptions};
use napi::bindgen_prelude::*;

use object::create_object_from_row;
use serde_json::{Map, Value};
use sqlx::{Any, Pool, Transaction, query};

#[macro_use]
extern crate napi_derive;

#[napi(object)]
pub struct DevupNodeSqlPoolOptions {
    pub max_connections: Option<u32>,
    pub min_connections: Option<u32>,
    pub max_lifetime: Option<u32>,
    pub idle_timeout: Option<u32>,
    pub url: String,
}

#[napi(object)]
pub struct GenerateRevisionActionSqlWithParams {
    pub sql: String,
    pub params: Vec<String>,
}

#[napi]
pub struct DevupNodeSqlPool {
    inner: DevupSqlPool,
}

#[napi]
pub struct DevupNodeSqlTransaction {
    inner: Transaction<'static, Any>,
}

impl DevupNodeSqlTransaction {
    pub fn new(inner: Transaction<'static, Any>) -> Self {
        Self { inner }
    }
}

#[napi]
impl DevupNodeSqlPool {
    pub fn new(
        options: DevupNodeSqlPoolOptions,
        database_strategy: Box<dyn DatabaseStrategy>,
    ) -> Self {
        Self {
            inner: DevupSqlPool::new(DevupSqlPoolOptions {
                database_strategy,
                max_connections: options.max_connections,
                min_connections: options.min_connections,
                max_lifetime: options.max_lifetime,
                idle_timeout: options.idle_timeout,
                url: options.url,
            }),
        }
    }

    pub async fn connect(&mut self) -> napi::Result<()> {
        self.inner
            .connect()
            .await
            .map_err(|e| napi::Error::new(napi::Status::GenericFailure, e.to_string()))?;
        Ok(())
    }

    pub fn get_pool(&self) -> Option<&Pool<Any>> {
        self.inner.get_pool()
    }

    pub async fn close_pool(&mut self) -> napi::Result<()> {
        self.inner
            .close_pool()
            .await
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
        Ok(())
    }
    #[napi]
    pub async fn execute(
        &self,
        sql: String,
        params: Option<Vec<String>>,
        tx: Option<&mut DevupNodeSqlTransaction>,
    ) -> napi::Result<()> {
        let mut q = query(&sql);
        if let Some(params) = params {
            for param in params {
                q = q.bind(param);
            }
        }

        match tx {
            Some(tx) => q.execute(&mut *tx.inner).await,
            None => match self.get_pool() {
                Some(pool) => q.execute(pool).await,
                None => {
                    return Err(Error::new(
                        Status::GenericFailure,
                        "Pool is None".to_string(),
                    ));
                }
            },
        }
        .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;

        Ok(())
    }

    #[napi]
    pub async fn fetch_all(
        &self,
        sql: String,
        params: Option<Vec<String>>,
        tx: Option<&mut DevupNodeSqlTransaction>,
    ) -> napi::Result<Vec<Map<String, Value>>> {
        let mut q = query(&sql);
        if let Some(params) = params {
            for param in params {
                q = q.bind(param);
            }
        }

        let rows = match tx {
            Some(tx) => q.fetch_all(&mut *tx.inner).await,
            None => match self.get_pool() {
                Some(pool) => q.fetch_all(pool).await,
                None => {
                    return Err(Error::new(
                        Status::GenericFailure,
                        "Pool is None".to_string(),
                    ));
                }
            },
        }
        .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;

        let mut result = Vec::new();
        for row in rows {
            result.push(create_object_from_row(&row));
        }
        Ok(result)
    }

    #[napi]
    pub async fn fetch_one(
        &self,
        sql: String,
        params: Option<Vec<String>>,
        tx: Option<&mut DevupNodeSqlTransaction>,
    ) -> napi::Result<Map<String, Value>> {
        let mut q = query(&sql);
        if let Some(params) = params {
            for param in params {
                q = q.bind(param);
            }
        }

        Ok(create_object_from_row(
            &match tx {
                Some(tx) => q.fetch_one(&mut *tx.inner).await,
                None => match self.get_pool() {
                    Some(pool) => q.fetch_one(pool).await,
                    None => {
                        return Err(Error::new(
                            Status::GenericFailure,
                            "Pool is None".to_string(),
                        ));
                    }
                },
            }
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?,
        ))
    }

    #[napi]
    pub async fn fetch_optional(
        &self,
        sql: String,
        params: Option<Vec<String>>,
        tx: Option<&mut DevupNodeSqlTransaction>,
    ) -> napi::Result<Option<Map<String, Value>>> {
        let mut q = query(&sql);
        if let Some(params) = params {
            for param in params {
                q = q.bind(param);
            }
        }

        match match tx {
            Some(tx) => q.fetch_optional(&mut *tx.inner).await,
            None => match self.get_pool() {
                Some(pool) => q.fetch_optional(pool).await,
                None => {
                    return Err(Error::new(
                        Status::GenericFailure,
                        "Pool is None".to_string(),
                    ));
                }
            },
        }
        .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?
        {
            Some(row) => Ok(Some(create_object_from_row(&row))),
            None => Ok(None),
        }
    }

    #[napi]
    pub async fn begin(&self) -> napi::Result<DevupNodeSqlTransaction> {
        Ok(DevupNodeSqlTransaction::new(
            self.inner
                .begin()
                .await
                .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?,
        ))
    }

    #[napi]
    pub async fn get_current_revision(&self) -> napi::Result<i32> {
        self.inner
            .get_current_revision()
            .await
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub async fn create_revision(&self) -> napi::Result<i32> {
        self.inner
            .create_revision()
            .await
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub async fn migrate(&self, target_revision: i32) -> napi::Result<()> {
        self.inner
            .migrate(target_revision)
            .await
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub async fn has_revision(&self) -> napi::Result<bool> {
        self.inner
            .has_revision()
            .await
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub async fn get_revision_sql(
        &self,
        revision: i32,
        is_up: bool,
    ) -> napi::Result<Vec<GenerateRevisionActionSqlWithParams>> {
        self.inner
            .get_revision_sql(revision, is_up)
            .await
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
            .map(|result| {
                result
                    .iter()
                    .flat_map(|r| {
                        r.result
                            .iter()
                            .map(|r| GenerateRevisionActionSqlWithParams {
                                sql: r.sql.clone(),
                                params: r.params.clone(),
                            })
                            .collect::<Vec<_>>()
                    })
                    .collect()
            })
    }

    #[napi]
    pub async fn setup_revision(&self) -> napi::Result<()> {
        self.inner
            .setup_revision()
            .await
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub async unsafe fn commit(&self, tx: &mut DevupNodeSqlTransaction) -> napi::Result<()> {
        self.inner
            .commit(&mut *tx.inner)
            .await
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub async unsafe fn rollback(&self, tx: &mut DevupNodeSqlTransaction) -> napi::Result<()> {
        self.inner
            .rollback(&mut *tx.inner)
            .await
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub async unsafe fn save(
        &self,
        obj: Value,
        tx: Option<&mut DevupNodeSqlTransaction>,
    ) -> napi::Result<()> {
        self.inner
            .save(&obj, tx.map(|tx| &mut *tx.inner))
            .await
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
        Ok(())
    }
}
