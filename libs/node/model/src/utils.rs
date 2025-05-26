use napi::{Env, JsFunction, JsObject, JsUnknown, bindgen_prelude::*};

pub fn log(env: &Env, value: &JsUnknown) -> Result<()> {
  let global = env.get_global()?;
  let console: JsObject = global.get_named_property("console")?;
  let log_fn = console.get_named_property::<JsFunction>("log")?;
  log_fn.call(None, &[value])?;
  Ok(())
}

pub fn console_dir(env: &Env, value: JsUnknown) -> Result<()> {
  let global = env.get_global()?;
  let console: JsObject = global.get_named_property("console")?;
  let log_fn = console.get_named_property::<JsFunction>("dir")?;
  let mut options = env.create_object()?;
  options.set_named_property("depth", env.get_null())?;
  log_fn.call(None, &[value, options.into_unknown()])?;
  Ok(())
}
