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
  let mut pool = DevupNodeSqlPool::new(
    Box::new(SqliteDatabaseStrategy::default()),
    options.revision_path.as_deref(),
  );
  pool.connect(options).await?;
  Ok(pool)
}
