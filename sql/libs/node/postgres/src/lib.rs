#![deny(clippy::all)]

#[macro_use]
extern crate napi_derive;

use database_strategy_postgres::PostgresDatabaseStrategy;
use devup_node_sql_pool::{DevupNodeSqlPool, DevupNodeSqlPoolOptions};
use napi::Result;

#[napi]
pub async fn create_postgres_connection(
  options: DevupNodeSqlPoolOptions,
) -> Result<DevupNodeSqlPool> {
  let mut pool = DevupNodeSqlPool::new(
    Box::new(PostgresDatabaseStrategy::default()),
    options.revision_path.as_deref(),
  );
  pool.connect(options).await?;
  Ok(pool)
}
