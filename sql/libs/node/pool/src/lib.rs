mod migrate;

use core::fmt;

use database_strategy::{DatabaseStrategy, DatabaseStrategyOptions, DatabaseTransaction};
use devup_database::{DevupSqlPool, DevupSqlPoolOptions};
use napi::bindgen_prelude::*;

use serde_json::Value;

#[macro_use]
extern crate napi_derive;

#[napi(object)]
pub struct DevupNodeSqlPoolOptions {
    pub max_connections: Option<u32>,
    pub min_connections: Option<u32>,
    pub max_lifetime: Option<i64>,
    pub idle_timeout: Option<i64>,
    pub url: String,
    pub revision_path: Option<String>,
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
    inner: DatabaseTransaction,
}

impl DevupNodeSqlTransaction {
    pub fn new(inner: DatabaseTransaction) -> Self {
        Self { inner }
    }
}

#[napi]
impl DevupNodeSqlPool {
    pub fn new(database_strategy: Box<dyn DatabaseStrategy>, revision_path: Option<&str>) -> Self {
        Self {
            inner: DevupSqlPool::new(DevupSqlPoolOptions { database_strategy }, revision_path),
        }
    }

    pub async fn connect(&mut self, options: DevupNodeSqlPoolOptions) -> napi::Result<()> {
        self.inner
            .connect(&DatabaseStrategyOptions {
                max_connections: options.max_connections,
                min_connections: options.min_connections,
                max_lifetime: options.max_lifetime.map(|v| v as u64),
                idle_timeout: options.idle_timeout.map(|v| v as u64),
                url: options.url,
            })
            .await
            .map_err(to_napi_error)?;
        Ok(())
    }

    pub async fn close(&mut self) -> napi::Result<()> {
        self.inner.close().await.map_err(to_napi_error)?;
        Ok(())
    }
    #[napi]
    pub async fn execute(
        &self,
        sql: String,
        params: Option<Vec<Value>>,
        tx: Option<&mut DevupNodeSqlTransaction>,
    ) -> napi::Result<()> {
        match tx {
            Some(tx) => {
                self.inner
                    .options
                    .database_strategy
                    .execute(&sql, &params.unwrap_or_default(), Some(&mut tx.inner))
                    .await
            }
            None => {
                self.inner
                    .options
                    .database_strategy
                    .execute(&sql, &params.unwrap_or_default(), None)
                    .await
            }
        }
        .map_err(to_napi_error)?;

        Ok(())
    }

    #[napi]
    pub async fn fetch_all(
        &self,
        sql: String,
        params: Option<Vec<Value>>,
        tx: Option<&mut DevupNodeSqlTransaction>,
    ) -> napi::Result<Vec<Value>> {
        self.inner
            .options
            .database_strategy
            .fetch_all(
                &sql,
                &params.unwrap_or_default(),
                tx.map(|tx| &mut tx.inner),
            )
            .await
            .map_err(to_napi_error)
    }

    #[napi]
    pub async fn fetch_one(
        &self,
        sql: String,
        params: Option<Vec<Value>>,
        tx: Option<&mut DevupNodeSqlTransaction>,
    ) -> napi::Result<Value> {
        self.inner
            .options
            .database_strategy
            .fetch_one(
                &sql,
                &params.unwrap_or_default(),
                tx.map(|tx| &mut tx.inner),
            )
            .await
            .map_err(to_napi_error)
    }

    #[napi]
    pub async fn fetch_optional(
        &self,
        sql: String,
        params: Option<Vec<Value>>,
        tx: Option<&mut DevupNodeSqlTransaction>,
    ) -> napi::Result<Option<Value>> {
        self.inner
            .options
            .database_strategy
            .fetch_optional(
                &sql,
                &params.unwrap_or_default(),
                tx.map(|tx| &mut tx.inner),
            )
            .await
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub async fn begin(&self) -> napi::Result<DevupNodeSqlTransaction> {
        Ok(DevupNodeSqlTransaction::new(
            self.inner.begin().await.map_err(to_napi_error)?,
        ))
    }

    #[napi]
    pub async fn get_current_revision(&self) -> napi::Result<i32> {
        self.inner
            .get_current_revision()
            .await
            .map_err(to_napi_error)
    }

    #[napi]
    pub async fn create_revision(&self, name: String, description: String) -> napi::Result<i32> {
        self.inner
            .create_revision(&name, &description)
            .await
            .map_err(to_napi_error)
    }

    #[napi]
    pub async fn migrate(&self, target_revision: i32) -> napi::Result<()> {
        self.inner
            .migrate(target_revision)
            .await
            .map_err(to_napi_error)
    }

    #[napi]
    pub async fn has_revision(&self) -> napi::Result<bool> {
        self.inner.has_revision().await.map_err(to_napi_error)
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
            .map_err(to_napi_error)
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
        self.inner.setup_revision().await.map_err(to_napi_error)
    }

    #[napi]
    pub async unsafe fn commit(&self, tx: &mut DevupNodeSqlTransaction) -> napi::Result<()> {
        self.inner
            .commit(&mut tx.inner)
            .await
            .map_err(to_napi_error)
    }

    #[napi]
    pub async unsafe fn rollback(&self, tx: &mut DevupNodeSqlTransaction) -> napi::Result<()> {
        self.inner
            .rollback(&mut tx.inner)
            .await
            .map_err(to_napi_error)
    }

    #[napi]
    pub fn num_idle(&self) -> napi::Result<i32> {
        self.inner
            .num_idle()
            .map(|v| v as i32)
            .map_err(to_napi_error)
    }

    #[napi]
    pub fn size(&self) -> napi::Result<u32> {
        self.inner.size().map_err(to_napi_error)
    }

    #[napi]
    pub async fn save(
        &self,
        mut obj: Value,
        tx: Option<&mut DevupNodeSqlTransaction>,
    ) -> napi::Result<Value> {
        Ok(self
            .inner
            .save(&mut obj, tx.map(|tx| &mut tx.inner))
            .await
            .map_err(to_napi_error)?)
    }

    #[napi]
    pub async fn delete(
        &self,
        obj: Value,
        tx: Option<&mut DevupNodeSqlTransaction>,
    ) -> napi::Result<()> {
        Ok(self
            .inner
            .delete(&obj, tx.map(|tx| &mut tx.inner))
            .await
            .map_err(to_napi_error)?)
    }

    #[napi]
    pub async fn find(
        &self,
        model_name: String,
        tx: Option<&mut DevupNodeSqlTransaction>,
    ) -> napi::Result<Vec<Value>> {
        Ok(self
            .inner
            .find(&model_name, tx.map(|tx| &mut tx.inner))
            .await
            .map_err(to_napi_error)?)
    }
}

fn to_napi_error<T: fmt::Display>(e: T) -> napi::Error {
    return napi::Error::new(napi::Status::GenericFailure, e.to_string());
}
