#![deny(clippy::all)]

#[macro_use]
extern crate napi_derive;

use devup_node_sql_pool::{DevupNodeSqlPool, DevupNodeSqlPoolOptions};
use napi::Result;

#[napi]
pub async fn create_postgres_connection(
  options: DevupNodeSqlPoolOptions,
) -> Result<DevupNodeSqlPool> {
  let mut pool = DevupNodeSqlPool::new(options);
  pool.connect().await?;
  Ok(pool)
}
