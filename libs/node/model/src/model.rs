use model::{DevupModel, add_model};
use napi::{Env, JsFunction, JsObject, JsString, bindgen_prelude::*};

/// Model decorator
#[napi(js_name = "Model")]
pub fn model(env: Env, name: Option<String>) -> Result<JsFunction> {
  env.create_function_from_closure("model", |ctx| {
    let global = ctx.env.get_global()?;
    let console: JsObject = global.get_named_property("console")?;
    let reflect: JsObject = global.get_named_property("Reflect")?;
    let get_metadata: JsFunction = reflect.get_named_property("getMetadata")?;
    let cls: JsObject = ctx.get(0)?;
    let model_name: JsString = cls.get_named_property("name")?;
    let model_name = model_name.into_utf8()?;
    // console.log 함수 가져오기
    let log_fn = console.get_named_property::<JsFunction>("log")?;

    let fields = get_metadata.call(
      None,
      &[
        &ctx.env.create_string("devup-api:fields")?.into_unknown(),
        &cls.into_unknown(),
      ],
    )?;
    log_fn.call(None, &[fields])?;

    add_model(DevupModel {
      name: model_name.as_str()?.to_string(),
      fields: vec![],
    });

    Ok(ctx.env.get_undefined())
  })
}
