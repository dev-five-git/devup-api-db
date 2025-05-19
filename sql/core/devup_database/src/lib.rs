use database_strategy::{
    DatabaseStrategy, DatabaseStrategyOptions, DatabaseTransaction, QueryParams,
};

use devup_migrate::{
    generate::generate_models_from_revisions,
    generate_revision_sql::{GenerateRevisionActionSqlResult, generate_revision_action_sql},
    get_all_revisions,
    revision::DevupSqlRevision,
    write_revision,
};
use inflections::case::{to_camel_case, to_snake_case};
use model::{DevupModel, get_all_models, get_model};
use serde_json::Value;

use devup_database_diff::diff_models;
use sqlx::Error;

pub struct DevupSqlPool {
    pub options: DevupSqlPoolOptions,
    pub revision_path: Option<String>,
}

pub struct DevupSqlPoolOptions {
    pub database_strategy: Box<dyn DatabaseStrategy>,
}

impl DevupSqlPool {
    pub fn new(options: DevupSqlPoolOptions, revision_path: Option<&str>) -> Self {
        Self {
            options,
            revision_path: revision_path.map(|s| s.to_string()),
        }
    }

    pub async fn connect(&mut self, options: &DatabaseStrategyOptions) -> Result<(), Error> {
        self.options.database_strategy.connect(options).await?;
        Ok(())
    }

    pub async fn get_current_revision(&self) -> Result<i32, Error> {
        self.options
            .database_strategy
            .fetch_one(
                "SELECT MAX(version) as version FROM devup_revision",
                &[],
                None,
            )
            .await
            .map(|e| {
                e.as_object()
                    .and_then(|obj| obj.get("version"))
                    .and_then(|val| val.as_i64())
                    .unwrap_or(0) as i32
            })
    }

    pub async fn create_revision(
        &self,
        name: &str,
        description: &str,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        let revisions = get_all_revisions(self.revision_path.as_deref()).await?;

        let old_models = generate_models_from_revisions(&revisions);
        let models: Vec<DevupModel> = get_all_models()?
            .iter()
            .map(|m| m.as_ref().clone())
            .collect();

        let diff_version = diff_models(&old_models, &models);
        if diff_version.is_empty() {
            return Err("No changes to apply".into());
        }
        let next_revision = revisions.last().map_or(0, |r| r.version) + 1;
        let revision = DevupSqlRevision {
            version: next_revision,
            up: diff_version,
            // todo: add down
            down: vec![],
            name: name.to_string(),
            description: description.to_string(),
            created_at: chrono::Utc::now(),
        };

        write_revision(self.revision_path.as_deref(), &revision).await?;

        Ok(next_revision)
    }

    pub async fn get_revision_sql(
        &self,
        revision: i32,
        is_up: bool,
    ) -> Result<Vec<GenerateRevisionActionSqlResult>, Box<dyn std::error::Error>> {
        let revisions = get_all_revisions(self.revision_path.as_deref()).await?;
        if let Some(revision) = revisions.iter().find(|r| r.version == revision) {
            let mut result = Vec::new();
            for action in if is_up { &revision.up } else { &revision.down } {
                let sql = generate_revision_action_sql(action, &self.options.database_strategy);
                result.push(sql);
            }
            Ok(result)
        } else if is_up && revisions.len() as i32 + 1 == revision {
            let old_models = generate_models_from_revisions(&revisions);
            let models: Vec<DevupModel> = get_all_models()?
                .iter()
                .map(|m| m.as_ref().clone())
                .collect();

            let diff_version = diff_models(&old_models, &models);
            let mut result = Vec::new();
            for action in diff_version {
                let sql = generate_revision_action_sql(&action, &self.options.database_strategy);
                result.push(sql);
            }
            Ok(result)
        } else {
            Err("Revision not found".into())
        }
    }

    pub async fn migrate(&self, target_revision: i32) -> Result<(), Box<dyn std::error::Error>> {
        let revisions = get_all_revisions(self.revision_path.as_deref()).await?;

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
                    self.options
                        .database_strategy
                        .execute(
                            &action.sql,
                            &action
                                .params
                                .iter()
                                .map(|p| p.to_string().into())
                                .collect::<Vec<Value>>(),
                            Some(&mut tx),
                        )
                        .await?;
                }
            }

            // add revision
            self.options
                .database_strategy
                .execute(
                    &format!(
                        "INSERT INTO devup_revision (version, created_at) VALUES ({}, {})",
                        match self.options.database_strategy.get_query_params() {
                            QueryParams::Number => "$1",
                            QueryParams::QuestionMark => "?",
                        },
                        self.options
                            .database_strategy
                            .get_default_function_sql("now()"),
                    ),
                    &[target_revision.into()],
                    Some(&mut tx),
                )
                .await?;

            self.options.database_strategy.commit(&mut tx).await?;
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
            if revision.version <= target_max_revision && revision.version > target_min_revision {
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
                    self.options
                        .database_strategy
                        .execute(
                            &action.sql,
                            &action
                                .params
                                .iter()
                                .map(|p| p.to_string().into())
                                .collect::<Vec<Value>>(),
                            Some(&mut tx),
                        )
                        .await?;
                }
            }
        }
        // add revision
        self.options
            .database_strategy
            .execute(
                &format!(
                    "INSERT INTO devup_revision (version, created_at) VALUES ({}, {})",
                    match self.options.database_strategy.get_query_params() {
                        QueryParams::Number => "$1",
                        QueryParams::QuestionMark => "?",
                    },
                    self.options
                        .database_strategy
                        .get_default_function_sql("now()"),
                ),
                &[target_revision.into()],
                Some(&mut tx),
            )
            .await?;
        self.options.database_strategy.commit(&mut tx).await?;
        Ok(())
    }

    /// check to exists devup_revisions table
    pub async fn has_revision(&self) -> Result<bool, Error> {
        self.options.database_strategy.has_revision().await
    }

    pub async fn setup_revision(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut tx = self.begin().await?;
        self.options
            .database_strategy
            .setup_revision(&mut tx)
            .await?;
        self.options.database_strategy.commit(&mut tx).await?;
        Ok(())
    }

    pub async fn close(&mut self) -> Result<(), Error> {
        self.options.database_strategy.close().await
    }

    pub async fn begin(&self) -> Result<DatabaseTransaction, Error> {
        self.options.database_strategy.begin().await
    }

    pub async fn commit(&self, tx: &mut DatabaseTransaction) -> Result<(), Error> {
        self.options.database_strategy.commit(tx).await?;

        Ok(())
    }

    pub async fn rollback(&self, tx: &mut DatabaseTransaction) -> Result<(), Error> {
        self.options.database_strategy.rollback(tx).await?;
        Ok(())
    }

    pub async fn save(
        &self,
        obj: &Value,
        tx: Option<&mut DatabaseTransaction>,
    ) -> Result<Value, Error> {
        let mut obj = obj.clone();
        let model_name = obj
            .get("__devup_name")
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
            } else {
                keys.push(to_snake_case(key));
                values.push(value.to_string());
            }
        }

        let result = match instance_id {
            None => match tx {
                Some(tx) => {
                    self.options
                        .database_strategy
                        .insert_sql_and_return_instance(
                            get_model(model_name)
                                .map_err(|e| Error::ColumnNotFound(e.to_string()))?,
                            &obj,
                            tx,
                        )
                        .await?
                }
                None => {
                    let mut tx = self.begin().await?;
                    match self
                        .options
                        .database_strategy
                        .insert_sql_and_return_instance(
                            get_model(model_name)
                                .map_err(|e| Error::ColumnNotFound(e.to_string()))?,
                            &obj,
                            &mut tx,
                        )
                        .await
                    {
                        Ok(result) => {
                            self.options.database_strategy.commit(&mut tx).await?;
                            result
                        }
                        Err(e) => {
                            self.options.database_strategy.rollback(&mut tx).await?;
                            return Err(e);
                        }
                    }
                }
            },
            Some(instance_id) => match tx {
                Some(tx) => {
                    self.options
                        .database_strategy
                        .insert_sql_and_return_instance(
                            get_model(model_name)
                                .map_err(|e| Error::ColumnNotFound(e.to_string()))?,
                            &obj,
                            tx,
                        )
                        .await?
                }
                None => {
                    let mut tx = self.begin().await?;
                    match self
                        .options
                        .database_strategy
                        .insert_sql_and_return_instance(
                            get_model(model_name)
                                .map_err(|e| Error::ColumnNotFound(e.to_string()))?,
                            &obj,
                            &mut tx,
                        )
                        .await
                    {
                        Ok(result) => {
                            self.options.database_strategy.commit(&mut tx).await?;
                            result
                        }
                        Err(e) => {
                            self.options.database_strategy.rollback(&mut tx).await?;
                            return Err(e);
                        }
                    }
                }
            },
        };
        let obj_mut = obj
            .as_object_mut()
            .ok_or(Error::ColumnNotFound("__devup_instance_id".to_string()))?;
        result.instance.iter().for_each(|(key, value)| {
            if let Some(value) = value.as_str() {
                obj_mut.insert(to_camel_case(key), value.to_string().into());
            } else {
                obj_mut.insert(to_camel_case(key), value.clone());
            }
        });
        obj_mut.insert("__devup_instance_id".to_string(), result.instance_id.into());

        Ok(obj.into())
    }
}
