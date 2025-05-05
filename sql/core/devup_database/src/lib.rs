use database_strategy::{DatabaseStrategy, QueryParams};

use devup_migrate::generate_revision_sql::GenerateRevisionActionSqlResult;
use devup_migrate::get_all_revisions;
use devup_migrate::revision::DevupSqlRevision;
use devup_migrate::{
    generate::generate_models_from_revisions, generate_revision_sql::generate_revision_action_sql,
};
use inflections::case::to_snake_case;
use model::{DevupModel, DevupModelFieldType, get_all_models, get_model};
use serde_json::Value;
use sqlx::any::AnyTransactionManager;
use sqlx::{AnyConnection, TransactionManager, query};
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
                .fetch_one("SELECT MAX(version) as version FROM devup_revision")
                .await?;
            if let Some(revision) = revision.try_get::<Option<i32>, usize>(0)? {
                Ok(revision)
            } else {
                Ok(0)
            }
        } else {
            Err(Error::PoolClosed)
        }
    }

    pub async fn create_revision(&self) -> Result<i32, Box<dyn std::error::Error>> {
        let revisions = get_all_revisions(None).await?;

        let old_models = generate_models_from_revisions(&revisions);
        let models: Vec<DevupModel> = get_all_models()?
            .iter()
            .map(|m| m.as_ref().clone())
            .collect();

        let diff_version = diff_models(&old_models, &models);
        if diff_version.is_empty() {
            return Err("No changes to apply".into());
        }
        Ok(revisions.last().map_or(0, |r| r.version) + 1)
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
                let sql = generate_revision_action_sql(action, &self.options.database_strategy);
                result.push(sql);
            }
            Ok(result)
        } else {
            if is_up && revisions.len() as i32 + 1 == revision {
                let old_models = generate_models_from_revisions(&revisions);
                let models: Vec<DevupModel> = get_all_models()?
                    .iter()
                    .map(|m| m.as_ref().clone())
                    .collect();

                let diff_version = diff_models(&old_models, &models);
                let mut result = Vec::new();
                for action in diff_version {
                    let sql =
                        generate_revision_action_sql(&action, &self.options.database_strategy);
                    result.push(sql);
                }
                Ok(result)
            } else {
                Err("Revision not found".into())
            }
        }
    }

    pub async fn migrate(&self, target_revision: i32) -> Result<(), Box<dyn std::error::Error>> {
        let revisions = get_all_revisions(None).await?;

        if target_revision == 1 && revisions.is_empty() {
            let old_models = generate_models_from_revisions(&revisions);
            let models: Vec<DevupModel> = get_all_models()?
                .iter()
                .map(|m| m.as_ref().clone())
                .collect();
            let diff_version = diff_models(&old_models, &models);
            let mut tx = self.begin().await?;
            for action in diff_version {
                let sql = generate_revision_action_sql(&action, &self.options.database_strategy);
                for action in sql.result {
                    let mut query = query(&action.sql);
                    for param in action.params {
                        query = query.bind(param);
                    }
                    query.execute(&mut *tx).await?;
                }
            }

            // add revision
            query(&format!(
                "INSERT INTO devup_revision (version, created_at) VALUES ({}, {})",
                match self.options.database_strategy.get_query_params() {
                    QueryParams::Number => "$1",
                    QueryParams::QuestionMark => "?",
                },
                self.options
                    .database_strategy
                    .get_default_function_sql("now()"),
            ))
            .bind(target_revision)
            .execute(&mut *tx)
            .await?;

            self.commit(&mut *tx).await?;
            return Ok(());
        }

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
                let result = generate_revision_action_sql(action, &self.options.database_strategy);
                for action in result.result {
                    let mut query = query(&action.sql);
                    for param in action.params {
                        query = query.bind(param);
                    }
                    query.execute(&mut *tx).await?;
                }
            }
        }
        // add revision
        query(&format!(
            "INSERT INTO devup_revision (version, created_at) VALUES ({}, {})",
            match self.options.database_strategy.get_query_params() {
                QueryParams::Number => "$1",
                QueryParams::QuestionMark => "?",
            },
            self.options
                .database_strategy
                .get_default_function_sql("now()"),
        ))
        .bind(target_revision)
        .execute(&mut *tx)
        .await?;
        self.commit(&mut *tx).await?;
        Ok(())
    }

    /// check to exists devup_revisions table
    pub async fn has_revision(&self) -> Result<bool, Error> {
        if let Some(pool) = &self.pool {
            let result = self.options.database_strategy.has_revision(pool);
            result.await
        } else {
            Err(Error::PoolClosed)
        }
    }

    pub async fn setup_revision(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut tx = self.begin().await?;
        self.options
            .database_strategy
            .setup_revision(&mut tx)
            .await?;
        self.commit(&mut *tx).await?;
        Ok(())
    }

    pub fn get_pool(&self) -> Option<&Pool<Any>> {
        self.pool.as_ref()
    }

    pub async fn close_pool(&mut self) -> Result<(), Error> {
        if let Some(pool) = self.pool.take() {
            pool.close().await;
            Ok(())
        } else {
            Err(Error::PoolClosed)
        }
    }

    pub async fn begin(&self) -> Result<Transaction<'static, Any>, Error> {
        if let Some(pool) = self.pool.as_ref() {
            pool.begin().await
        } else {
            Err(Error::PoolClosed)
        }
    }

    pub async fn commit(&self, tx: &mut AnyConnection) -> Result<(), Error> {
        AnyTransactionManager::commit(tx).await?;
        Ok(())
    }

    pub async fn rollback(&self, tx: &mut AnyConnection) -> Result<(), Error> {
        AnyTransactionManager::rollback(tx).await?;
        Ok(())
    }

    pub async fn save(&self, obj: &mut Value, tx: Option<&mut AnyConnection>) -> Result<(), Error> {
        let model_name = obj
            .get("__devup_name".to_string())
            .ok_or(Error::ColumnNotFound("__devup_name".to_string()))?
            .as_str()
            .ok_or(Error::ColumnNotFound("__devup_name".to_string()))?;

        let instance_id = obj
            .get("__devup_instance_id".to_string())
            .and_then(|v| v.as_object());
        let mut keys = Vec::new();
        let mut values = Vec::new();

        for (key, value) in obj
            .as_object()
            .ok_or(Error::ColumnNotFound("__devup_name".to_string()))?
            .iter()
        {
            if key.starts_with("__devup_") {
                continue;
            }
            if let Some(value) = value.as_str() {
                keys.push(to_snake_case(key));
                values.push(value.to_string());
            } else if let Some(value) = value.as_bool() {
                keys.push(to_snake_case(key));
                values.push(value.to_string());
            } else if let Some(value) = value.as_f64() {
                keys.push(to_snake_case(key));
                values.push(value.to_string());
            } else if let Some(value) = value.as_i64() {
                keys.push(to_snake_case(key));
                values.push(value.to_string());
            } else if let Some(value) = value.as_u64() {
                keys.push(to_snake_case(key));
                values.push(value.to_string());
            }
        }

        match instance_id {
            None => {
                self.options
                    .database_strategy
                    .insert_sql_and_return_instance(
                        tx.unwrap_or(&mut *self.pool.as_ref().unwrap().begin().await.unwrap()),
                        get_model(model_name).map_err(|e| Error::ColumnNotFound(e.to_string()))?,
                        obj,
                    )
                    .await?;
            }
            Some(instance_id) => {
                // format!(
                //                 "UPDATE {} SET {} WHERE {}",
                //                 to_snake_case(model_name),
                //                 keys.iter()
                //                     .enumerate()
                //                     .map(|(idx, key)| format!(
                //                         "{} = {}",
                //                         key,
                //                         match self.options.database_strategy.get_query_params() {
                //                             QueryParams::Number => format!("${}", idx + 1),
                //                             QueryParams::QuestionMark => "?".to_string(),
                //                         }
                //                     ))
                //                     .collect::<Vec<String>>()
                //                     .join(", "),
                //                 instance_id
                //                     .iter()
                //                     .map(|(key, value)| format!("{} = {}", to_snake_case(key), value))
                //                     .collect::<Vec<String>>()
                //                     .join(" AND ")
                //             )
            }
        };

        // let mut query = query(&sql);
        // for value in values {
        //     query = query.bind(value);
        // }
        // if let Some(tx) = tx {
        //     query.execute(&mut *tx).await?;
        // } else {
        //     query.execute(self.pool.as_ref().unwrap()).await?;
        // }
        Ok(())
    }
}
