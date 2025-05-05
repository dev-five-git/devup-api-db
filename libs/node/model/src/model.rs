use model::{DevupModel, add_model};
use napi::{Env, JsFunction, JsObject, JsString, bindgen_prelude::*};

use crate::utils::{console_dir, log};

/// Model decorator
#[napi(js_name = "Model")]
pub fn model(env: Env, name: Option<String>) -> Result<JsFunction> {
  env.create_function_from_closure("model", move |ctx| {
    let global = ctx.env.get_global()?;
    let reflect: JsObject = global.get_named_property("Reflect")?;
    let get_metadata: JsFunction = reflect.get_named_property("getMetadata")?;
    let cls: JsObject = ctx.get(0)?;
    let model_name: JsString = cls.get_named_property("name")?;
    let model_name = name.clone().unwrap_or_else(|| {
      model_name
        .into_utf8()
        .unwrap()
        .as_str()
        .unwrap()
        .to_string()
    });
    let cls = cls.into_unknown();

    println!("get_metadata:");
    let f = get_metadata.call(
      None,
      &[
        &ctx.env.create_string("devup-api:fields")?.into_unknown(),
        &cls,
      ],
    )?;
    {
      let f = get_metadata.call(
        None,
        &[
          &ctx.env.create_string("devup-api:fields")?.into_unknown(),
          &cls,
        ],
      )?;
      console_dir(&env, f)?;
    }

    let fields = ctx.env.from_js_value(f);
    println!("fields: {:?}", fields);
    add_model(DevupModel {
      name: model_name,
      fields: fields?,
    })
    .map_err(|e| napi::Error::from_reason(e.to_string()))?;

    Ok(ctx.env.get_undefined())
  })
}
