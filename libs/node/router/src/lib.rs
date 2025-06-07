use napi::{Env, JsFunction};
use utils::collect_files;

#[macro_use]
extern crate napi_derive;

#[napi]
pub fn import_routes(env: Env) -> napi::Result<()> {
  let global = env.get_global()?;
  let require = global.get_named_property::<JsFunction>("require")?;

  for path in
    collect_files("routes", "{ts,js}").map_err(|e| napi::Error::from_reason(e.to_string()))?
  {
    require.call(None, &[env.create_string(&path)?])?;
  }
  Ok(())
}
