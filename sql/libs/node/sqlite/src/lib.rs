#![deny(clippy::all)]

#[macro_use]
extern crate napi_derive;

use database_strategy_sqlite::SqliteDatabaseStrategy;
use devup_node_sql_pool::{DevupNodeSqlPool, DevupNodeSqlPoolOptions};
use napi::Result;

#[napi]
pub async fn create_sqlite_connection(
  options: DevupNodeSqlPoolOptions,
) -> Result<DevupNodeSqlPool> {
  let mut pool = DevupNodeSqlPool::new(options, Box::new(SqliteDatabaseStrategy));
  pool.connect().await?;
  Ok(pool)
}
