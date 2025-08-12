use napi::bindgen_prelude::*;
use napi_derive::napi;

use utils::collect_files;

#[napi]
pub fn import_routes(env: Env) -> napi::Result<()> {
  let global = env.get_global()?;
  let require = global.get_named_property::<Function<&str, ()>>("require")?;

  for path in
    collect_files("routes", "{ts,js}").map_err(|e| napi::Error::from_reason(e.to_string()))?
  {
    require.call(&path)?;
  }
  Ok(())
}
