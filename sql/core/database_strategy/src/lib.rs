use std::{io, sync::Arc};

use api::get_model_storage;
use async_trait::async_trait;
use devup_sql::{DevupSqlFindOption, generate_find_sql_result};
use inflections::case::to_snake_case;
use model::{DevupModel, DevupModelFieldType, ObjectFieldNameType, column::DevupModelColumn};
use serde_json::{Map, Value};
use sql_utils::generate_where_sql;
use sqlx::{Error, MySql, Postgres, Sqlite, Transaction};

pub enum QueryParams {
    Number,
    QuestionMark,
}

#[derive(Debug)]
pub struct SqlResult {
    pub instance: Map<String, Value>,
    pub instance_id: Map<String, Value>,
}

pub struct DatabaseStrategyOptions {
    pub max_connections: Option<u32>,
    pub min_connections: Option<u32>,
    pub max_lifetime: Option<u64>,
    pub idle_timeout: Option<u64>,
    pub url: String,
}

#[derive(Debug)]
pub enum DatabaseTransaction {
    Mysql(Transaction<'static, MySql>),
    Postgres(Transaction<'static, Postgres>),
    Sqlite(Transaction<'static, Sqlite>),
}

#[async_trait]
pub trait DatabaseStrategy: Send + Sync {
    async fn connect(&mut self, options: &DatabaseStrategyOptions) -> Result<(), Error>;
    async fn close(&mut self) -> Result<(), Error>;

    async fn has_revision(&self) -> Result<bool, Error>;
    async fn setup_revision(&self, tx: &mut DatabaseTransaction) -> Result<(), Error>;
    fn convert_sql_column_type(&self, column: &DevupModelColumn) -> String;

    async fn fetch_one(
        &self,
        query: &str,
        params: &[Value],
        tx: Option<&mut DatabaseTransaction>,
    ) -> Result<Value, Error>;
    async fn fetch_optional(
        &self,
        query: &str,
        params: &[Value],
        tx: Option<&mut DatabaseTransaction>,
    ) -> Result<Option<Value>, Error>;
    async fn fetch_all(
        &self,
        query: &str,
        params: &[Value],
        tx: Option<&mut DatabaseTransaction>,
    ) -> Result<Vec<Value>, Error>;
    async fn execute(
        &self,
        query: &str,
        params: &[Value],
        tx: Option<&mut DatabaseTransaction>,
    ) -> Result<(), Error>;

    async fn begin(&self) -> Result<DatabaseTransaction, Error>;
    async fn commit(&self, tx: &mut DatabaseTransaction) -> Result<(), Error>;
    async fn rollback(&self, tx: &mut DatabaseTransaction) -> Result<(), Error>;

    fn num_idle(&self) -> Result<usize, Error>;
    fn size(&self) -> Result<u32, Error>;

    fn get_query_params(&self) -> QueryParams;
    fn get_auto_increment_sql(&self) -> Option<String>;
    fn get_default_function_sql(&self, default: &str) -> String;

    async fn insert_sql_and_return_instance(
        &self,
        model: Arc<DevupModel>,
        obj: &Value,
        tx: &mut DatabaseTransaction,
    ) -> Result<SqlResult, Error>;

    async fn update_sql(
        &self,
        model: Arc<DevupModel>,
        instance_id: &Map<String, Value>,
        obj: &Value,
        tx: &mut DatabaseTransaction,
    ) -> Result<SqlResult, Error> {
        let (fields, values): (Vec<_>, Vec<_>) = obj
            .as_object()
            .ok_or(Error::Protocol("Wrong object".to_string()))?
            .into_iter()
            .filter_map(|(key, value)| {
                if key.starts_with("__devup_") {
                    None
                } else {
                    Some((to_snake_case(key), value.clone()))
                }
            })
            .unzip();
        let q = format!(
            "UPDATE {} SET {} WHERE {}",
            to_snake_case(&model.name),
            fields
                .into_iter()
                .map(|f| format!("{} = ?", f))
                .collect::<Vec<String>>()
                .join(","),
            generate_where_sql(&Value::Object(instance_id.clone()))?
        );
        self.execute(&q, &values, Some(tx))
            .await
            .map_err(|e| Error::Protocol(format!("Update Error {} {} {:?}", e, q, values)))?;
        Ok(SqlResult {
            instance_id: instance_id.clone(),
            instance: obj
                .as_object()
                .ok_or(Error::Protocol("Wrong object".to_string()))?
                .clone(),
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
        self.execute(&q, &[], Some(tx))
            .await
            .map_err(|e| Error::Protocol(format!("Delete Error {} {} {:?}", e, q, instance_id)))?;
        Ok(())
    }

    async fn find(
        &self,
        model: &DevupModel,
        option: Option<DevupSqlFindOption>,
        tx: Option<&mut DatabaseTransaction>,
        field_name_type: ObjectFieldNameType,
        // option: Option<DevupApiQueryOption>,
    ) -> Result<Vec<Value>, Error> {
        let q = generate_find_sql_result(&model, option, &get_model_storage());
        let s = &q.to_sql(field_name_type);
        dbg!(s);
        let result = self.fetch_all(s, &[], tx).await?;
        Ok(result
            .into_iter()
            .map(|v| add_instance_id(model, v, field_name_type))
            .collect::<Result<Vec<_>, _>>()?)
    }
}

pub fn add_instance_id(
    model: &DevupModel,
    mut obj: Value,
    field_name_type: ObjectFieldNameType,
) -> Result<Value, io::Error> {
    let _obj = obj
        .as_object_mut()
        .ok_or(io::Error::new(io::ErrorKind::InvalidData, "Not an object"))?;
    // create instance id object
    let instance_id = {
        let mut instance_id = Map::new();

        for field in model.fields.iter() {
            if let DevupModelFieldType::Column(column) = field {
                if column.primary_key {
                    instance_id.insert(
                        match field_name_type {
                            ObjectFieldNameType::SnakeCase => to_snake_case(&column.name),
                            // column name is already camel case
                            ObjectFieldNameType::CamelCase => column.name.clone(),
                        },
                        _obj.get(&match field_name_type {
                            ObjectFieldNameType::SnakeCase => to_snake_case(&column.name),
                            // column name is already camel case
                            ObjectFieldNameType::CamelCase => column.name.clone(),
                        })
                        .ok_or(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "Primary key not found",
                        ))?
                        .clone(),
                    );
                }
            }
        }
        instance_id
    };

    _obj.insert(
        "__devup_instance_id".to_string(),
        Value::Object(instance_id),
    );
    Ok(obj)
}
