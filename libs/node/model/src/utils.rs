use napi::{Env, JsFunction, JsObject, JsUnknown, bindgen_prelude::*};

pub fn log(env: &Env, value: JsUnknown) -> Result<()> {
  let global = env.get_global()?;
  let console: JsObject = global.get_named_property("console")?;
  let log_fn = console.get_named_property::<JsFunction>("log")?;
  log_fn.call(None, &[value])?;
  Ok(())
}
