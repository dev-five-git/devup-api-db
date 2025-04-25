use database_strategy::DatabaseStrategy;
use devup_migrate::generate_revision_sql::GenerateRevisionActionSqlResult;
use devup_migrate::get_all_revisions;
use devup_migrate::revision::DevupSqlRevision;
use devup_migrate::{
    generate::generate_models_from_revisions, generate_revision_sql::generate_revision_action_sql,
};
use model::{DevupModel, get_all_models};
use sqlx::query;
use std::time::Duration;

use devup_database_diff::diff_models;
use sqlx::{
    Any, Error, Executor, Pool, Row, Transaction,
    any::{AnyPoolOptions, install_default_drivers},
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
    pub database_strategy: Box<dyn DatabaseStrategy>,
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

        self.pool = Some(pool.connect(&self.options.url).await?);
        Ok(())
    }

    pub async fn get_current_revision(&self) -> Result<i32, Error> {
        if let Some(pool) = &self.pool {
            let revision = pool
                .fetch_one("SELECT MAX(version) as version FROM devup_revisions")
                .await?;
            Ok(revision.try_get::<i32, usize>(0).unwrap())
        } else {
            Err(Error::PoolClosed)
        }
    }

    pub async fn create_revision(&self) -> Result<i32, Box<dyn std::error::Error>> {
        let revisions = get_all_revisions(None).await?;
        if revisions.is_empty() {
            return Err("No revisions found".into());
        }

        let old_models = generate_models_from_revisions(&revisions);
        let revision = revisions.last().unwrap();
        let models: Vec<DevupModel> = get_all_models()
            .iter()
            .map(|m| m.as_ref().clone())
            .collect();
        let revisions = diff_models(&old_models, &models);
        if revisions.is_empty() {
            return Err("No changes to apply".into());
        }
        Ok(revision.version)
    }

    pub async fn get_revision_sql(
        &self,
        revision: i32,
        is_up: bool,
    ) -> Result<Vec<GenerateRevisionActionSqlResult>, Box<dyn std::error::Error>> {
        let revisions = get_all_revisions(None).await?;
        if let Some(revision) = revisions.iter().find(|r| r.version == revision) {
            let mut result = Vec::new();
            for action in if is_up { &revision.up } else { &revision.down } {
                let sql = generate_revision_action_sql(action);
                result.push(sql);
            }
            Ok(result)
        } else {
            Err("Revision not found".into())
        }
    }

    pub async fn migrate(&self, target_revision: i32) -> Result<(), Box<dyn std::error::Error>> {
        let revisions = get_all_revisions(None).await?;
        if revisions.is_empty() {
            return Err("No revisions found".into());
        }

        let current_revision = self.get_current_revision().await?;
        if current_revision == target_revision {
            return Ok(());
        }

        // not found target revision
        if !revisions.iter().any(|r| r.version == target_revision) {
            return Err("Target revision not found".into());
        }
        let target_max_revision = current_revision.max(target_revision);
        let target_min_revision = current_revision.min(target_revision);

        let mut tmp_revisions: Vec<DevupSqlRevision> = vec![];
        for revision in revisions {
            if revision.version <= target_max_revision && revision.version >= target_min_revision {
                tmp_revisions.push(revision);
            }
        }

        if target_revision < current_revision {
            tmp_revisions.reverse();
        }

        let mut tx = self.begin().await?;
        // if revision is greater than current revision, apply up actions
        // if revision is less than current revision, apply down actions
        for revision in tmp_revisions {
            for action in if target_revision > current_revision {
                &revision.up
            } else {
                &revision.down
            } {
                let result = generate_revision_action_sql(action);
                for action in result.result {
                    let mut query = query(&action.sql);
                    for param in action.params {
                        query = query.bind(param);
                    }
                    query.execute(&mut *tx).await?;
                }
            }
        }
        self.commit(tx).await?;
        Ok(())
    }

    /// check to exists devup_revisions table
    pub async fn has_revision(&self) -> Result<bool, Error> {
        let result = self
            .options
            .database_strategy
            .has_revision(self.pool.as_ref().unwrap());
        result.await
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
