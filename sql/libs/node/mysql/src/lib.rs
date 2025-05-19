#![deny(clippy::all)]

#[macro_use]
extern crate napi_derive;

use database_strategy_mysql::MysqlDatabaseStrategy;
use devup_node_sql_pool::{DevupNodeSqlPool, DevupNodeSqlPoolOptions};
use napi::Result;

#[napi]
pub async fn create_mysql_connection(options: DevupNodeSqlPoolOptions) -> Result<DevupNodeSqlPool> {
  let mut pool = DevupNodeSqlPool::new(
    Box::new(MysqlDatabaseStrategy::default()),
    options.revision_path.as_deref(),
  );
  pool.connect(options).await?;
  Ok(pool)
}
