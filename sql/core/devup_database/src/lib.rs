use std::{path::Path, time::Duration};

use sqlx::{
    Any, Error, Pool, Transaction,
    any::{AnyPoolOptions, install_default_drivers},
    error::ErrorKind,
    migrate::{MigrationType, Migrator},
};

pub struct DevupSqlPool {
    pool: Option<Pool<Any>>,
    options: DevupSqlPoolOptions,
}

pub struct DevupSqlPoolOptions {
    pub max_connections: Option<u32>,
    pub min_connections: Option<u32>,
    pub max_lifetime: Option<u32>,
    pub idle_timeout: Option<u32>,
    pub url: String,
}

impl DevupSqlPool {
    pub fn new(options: DevupSqlPoolOptions) -> Self {
        Self {
            pool: None,
            options,
        }
    }

    pub async fn connect(&mut self) -> Result<(), Error> {
        install_default_drivers();
        let mut pool = AnyPoolOptions::new();
        if let Some(max_connections) = self.options.max_connections {
            pool = pool.max_connections(max_connections);
        }
        if let Some(min_connections) = self.options.min_connections {
            pool = pool.min_connections(min_connections);
        }
        if let Some(max_lifetime) = self.options.max_lifetime {
            pool = pool.max_lifetime(Duration::from_secs(max_lifetime as u64));
        }
        if let Some(idle_timeout) = self.options.idle_timeout {
            pool = pool.idle_timeout(Duration::from_secs(idle_timeout as u64));
        }
        let pool = pool.connect(&self.options.url).await?;

        self.pool = Some(pool);
        Ok(())
    }

    pub fn get_pool(&self) -> Option<&Pool<Any>> {
        self.pool.as_ref()
    }

    pub async fn close_pool(&mut self) {
        self.pool.take().unwrap().close().await;
    }

    pub async fn begin(&self) -> Result<Transaction<'static, Any>, Error> {
        self.pool.as_ref().unwrap().begin().await
    }

    pub async fn commit(&self, tx: Transaction<'_, Any>) -> Result<(), Error> {
        tx.commit().await
    }

    pub async fn rollback(&self, tx: Transaction<'_, Any>) -> Result<(), Error> {
        tx.rollback().await
    }
}
