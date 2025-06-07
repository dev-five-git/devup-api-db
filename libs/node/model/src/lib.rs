use ::utils::collect_files;
use napi::{Env, JsFunction};

#[macro_use]
extern crate napi_derive;

pub mod column;
pub mod model;
pub mod utils;

#[napi]
pub fn import_models(env: Env) -> napi::Result<()> {
  let global = env.get_global()?;
  let require = global.get_named_property::<JsFunction>("require")?;

  for path in
    collect_files("models", "{ts,js}").map_err(|e| napi::Error::from_reason(e.to_string()))?
  {
    require.call(None, &[env.create_string(&path)?])?;
  }
  Ok(())
}
