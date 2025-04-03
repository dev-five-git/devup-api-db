use std::collections::HashMap;

use devup_database::{DevupSqlPool, DevupSqlPoolOptions};
use napi::{
    Env, Error, JsUndefined, Result, Status, Task,
    bindgen_prelude::{AsyncTask, Undefined},
};
use sqlx::{Any, AnyConnection, Column, Execute, Executor, Pool, Row, Transaction, query};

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

    pub async fn commit(self) -> Result<()> {
        self.inner
            .commit()
            .await
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    pub async fn rollback(self) -> Result<()> {
        self.inner
            .rollback()
            .await
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }
}

#[napi]
impl DevupNodeSqlPool {
    pub fn new(options: DevupNodeSqlPoolOptions) -> Self {
        Self {
            inner: DevupSqlPool::new(DevupSqlPoolOptions {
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

    pub async fn close_pool(&mut self) {
        self.inner.close_pool().await;
    }
    #[napi]
    pub async fn execute(
        &self,
        sql: String,
        params: Vec<String>,
        tx: Option<&mut DevupNodeSqlTransaction>,
    ) -> Result<()> {
        let mut q = query(&sql);
        for param in &params {
            q = q.bind(param);
        }
        match tx {
            Some(tx) => match q.execute(&mut *tx.inner).await {
                Ok(_) => Ok(()),
                Err(e) => Err(Error::new(Status::GenericFailure, e.to_string())),
            },
            None => match self.get_pool() {
                Some(pool) => match q.execute(pool).await {
                    Ok(_) => Ok(()),
                    Err(e) => Err(Error::new(Status::GenericFailure, e.to_string())),
                },
                None => Err(Error::new(
                    Status::GenericFailure,
                    "Pool is None".to_string(),
                )),
            },
        }
    }

    #[napi]
    pub async fn fetch_all(
        &self,
        sql: String,
        params: Vec<String>,
        tx: Option<&mut DevupNodeSqlTransaction>,
    ) -> Result<Vec<HashMap<String, String>>> {
        let mut q = query(&sql);
        for param in &params {
            q = q.bind(param);
        }
        match tx {
            Some(tx) => {
                let a = match q.fetch_all(&mut *tx.inner).await {
                    Ok(a) => a,
                    Err(e) => return Err(Error::new(Status::GenericFailure, e.to_string())),
                };
                for row in a {
                    for col in row.columns() {
                        println!("row in rust {:?}", col.type_info());
                        println!("row in rust {:?}", row.get::<i32, usize>(col.ordinal()));
                    }
                }
                Ok(vec![HashMap::new()])
            }
            None => match self.get_pool() {
                Some(pool) => {
                    let a = match q.fetch_all(pool).await {
                        Ok(a) => a,
                        Err(e) => return Err(Error::new(Status::GenericFailure, e.to_string())),
                    };
                    for row in a {
                        for col in row.columns() {
                            println!("row in rust {:?}", col.type_info());
                            println!("row in rust {:?}", row.get::<i32, usize>(col.ordinal()));
                        }
                    }
                    Ok(vec![HashMap::new()])
                }
                None => Err(Error::new(
                    Status::GenericFailure,
                    "Pool is None".to_string(),
                )),
            },
        }
    }

    #[napi]
    pub async fn fetch_one(
        &self,
        sql: String,
        params: Vec<String>,
        tx: Option<&mut DevupNodeSqlTransaction>,
    ) -> Result<HashMap<String, String>> {
        let mut q = query(&sql);
        for param in &params {
            q = q.bind(param);
        }
        match tx {
            Some(tx) => {
                let row = match q.fetch_one(&mut *tx.inner).await {
                    Ok(a) => a,
                    Err(e) => return Err(Error::new(Status::GenericFailure, e.to_string())),
                };
                for col in row.columns() {
                    println!("row in rust {:?}", col.type_info());
                    println!("row in rust {:?}", row.get::<i32, usize>(col.ordinal()));
                }
                Ok(HashMap::new())
            }
            None => match self.get_pool() {
                Some(pool) => {
                    let row = match q.fetch_one(pool).await {
                        Ok(a) => a,
                        Err(e) => return Err(Error::new(Status::GenericFailure, e.to_string())),
                    };
                    Ok(HashMap::new())
                }
                None => Err(Error::new(
                    Status::GenericFailure,
                    "Pool is None".to_string(),
                )),
            },
        }
    }

    #[napi]
    pub async fn fetch_optional(
        &self,
        sql: String,
        params: Vec<String>,
        tx: Option<&mut DevupNodeSqlTransaction>,
    ) -> Result<Option<HashMap<String, String>>> {
        let mut q = query(&sql);
        for param in &params {
            q = q.bind(param);
        }
        match tx {
            Some(tx) => {
                match match q.fetch_optional(&mut *tx.inner).await {
                    Ok(a) => a,
                    Err(e) => return Err(Error::new(Status::GenericFailure, e.to_string())),
                } {
                    Some(row) => {
                        for col in row.columns() {
                            println!("row in rust {:?}", col.type_info());
                            println!("row in rust {:?}", row.get::<i32, usize>(col.ordinal()));
                        }
                        Ok(Some(HashMap::new()))
                    }
                    None => Ok(None),
                }
            }
            None => match self.get_pool() {
                Some(pool) => {
                    match match q.fetch_optional(pool).await {
                        Ok(a) => a,
                        Err(e) => return Err(Error::new(Status::GenericFailure, e.to_string())),
                    } {
                        Some(row) => {
                            for col in row.columns() {
                                println!("row in rust {:?}", col.type_info());
                                println!("row in rust {:?}", row.get::<i32, usize>(col.ordinal()));
                            }
                            Ok(Some(HashMap::new()))
                        }
                        None => Ok(None),
                    }
                }
                None => Err(Error::new(
                    Status::GenericFailure,
                    "Pool is None".to_string(),
                )),
            },
        }
    }

    #[napi]
    pub async fn begin(&self) -> Result<DevupNodeSqlTransaction> {
        Ok(DevupNodeSqlTransaction::new(
            self.inner
                .begin()
                .await
                .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?,
        ))
    }
}
