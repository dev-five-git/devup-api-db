use model::{DevupModel, add_model};
use napi::{Env, JsFunction, JsObject, JsString, bindgen_prelude::*};

/// Model decorator
#[napi(js_name = "Model")]
pub fn model(env: Env, name: Option<String>) -> Result<JsFunction> {
  env.create_function_from_closure("model", move |ctx| {
    let global = ctx.env.get_global()?;
    let reflect: JsObject = global.get_named_property("Reflect")?;
    let get_metadata: JsFunction = reflect.get_named_property("getMetadata")?;
    let mut cls: JsObject = ctx.get(0)?;
    let model_name: JsString = cls.get_named_property("name")?;
    let model_name = match name.clone() {
      Some(name) => name,
      None => model_name.into_utf8()?.as_str()?.to_string(),
    };
    cls.set_named_property(
      "__devup_name",
      &ctx.env.create_string(model_name.as_str())?.into_unknown(),
    )?;
    add_model(DevupModel {
      name: model_name.clone(),
      fields: ctx.env.from_js_value(get_metadata.call(
        None,
        &[
          &ctx.env.create_string("devup-api:fields")?.into_unknown(),
          &cls.into_unknown(),
        ],
      )?)?,
    })
    .map_err(|e| napi::Error::from_reason(e.to_string()))?;

    Ok(ctx.env.get_undefined())
  })
}
