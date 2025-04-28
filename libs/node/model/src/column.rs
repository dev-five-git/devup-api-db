use devup_node_struct::column::{devup_model_column_type::JsDevupModelColumnType, func::JsFunc};
use model::{
  DevupModelFieldType,
  column::{
    DevupModelColumn, DevupModelColumnDefault, DevupModelColumnIndex, DevupModelColumnUnique,
  },
};

use napi::{Env, JsFunction, JsObject, JsString, JsUnknown, bindgen_prelude::*};
use serde_json::Value;

#[derive(Default)]
#[napi(object, js_name = "DevupModelColumnOptions")]
pub struct JsDevupModelColumnOptions {
  pub name: Option<String>,

  #[napi(ts_type = "DevupModelColumnType")]
  pub r#type: Option<JsDevupModelColumnType>,

  #[napi(
    ts_type = "Func | string | boolean | number | null | (() => string | number | boolean | null)"
  )]
  pub default: Option<JsUnknown>,
  pub nullable: Option<bool>,
  pub primary_key: Option<bool>,
  pub auto_increment: Option<bool>,
  #[napi(ts_type = "string | string[]")]
  pub foreign_key: Option<JsUnknown>,
  #[napi(ts_type = "string | boolean | string[]")]
  pub unique: Option<JsUnknown>,
  #[napi(ts_type = "string | boolean | string[]")]
  pub index: Option<JsUnknown>,
  pub comment: Option<String>,
}

/// Column decorator
#[napi(js_name = "Column")]
pub fn column(env: Env, options: Option<JsDevupModelColumnOptions>) -> Result<JsFunction> {
  let default_value = match &options
    .as_ref()
    .unwrap_or(&JsDevupModelColumnOptions::default())
    .default
  {
    Some(default) => get_default(&env, default)?,
    None => None,
  };

  env.create_function_from_closure("column", move |ctx| {
    let global = ctx.env.get_global()?;
    let reflect: JsObject = global.get_named_property("Reflect")?;
    let define_metadata: JsFunction = reflect.get_named_property("defineMetadata")?;
    let get_metadata: JsFunction = reflect.get_named_property("getMetadata")?;
    let first: JsObject = ctx.get(0)?;

    let constructor: JsFunction = first.get_named_property("constructor")?;
    let constructor = constructor.into_unknown();

    let default_name = ctx.get::<JsString>(1)?.into_utf8()?.as_str()?.to_string();
    // metadata type
    let ty = get_metadata.call(
      None,
      &[
        &ctx.env.create_string("design:type")?.into_unknown(),
        &first.into_unknown(),
        &ctx.env.create_string(&default_name)?.into_unknown(),
      ],
    )?;
    let column_type = type_metadata_to_column_type(ty)?;

    let column = match &options {
      Some(options) => column_options_to_column(
        &env,
        options,
        default_name,
        column_type,
        default_value.clone(),
      )?,
      None => column_options_to_column(
        &env,
        &JsDevupModelColumnOptions::default(),
        default_name,
        column_type,
        default_value.clone(),
      )?,
    };

    let mut fields = get_metadata.call(
      None,
      &[
        &ctx.env.create_string("devup-api:fields")?.into_unknown(),
        &constructor,
      ],
    )?;
    if !fields.is_array()? {
      fields = ctx.env.create_array(0)?.coerce_to_object()?.into_unknown()
    }
    let mut array = Array::from_unknown(fields)?;
    array.insert(ctx.env.to_js_value(&DevupModelFieldType::Column(column))?)?;

    define_metadata.call(
      None,
      &[
        ctx.env.create_string("devup-api:fields")?.into_unknown(),
        array.coerce_to_object()?.into_unknown(),
        constructor,
      ],
    )?;

    Ok(ctx.env.get_undefined())
  })
}

fn type_metadata_to_column_type(value: JsUnknown) -> Result<Option<JsDevupModelColumnType>> {
  let type_function: JsString = value.coerce_to_object()?.get_named_property("name")?;
  match type_function.into_utf8()?.as_str()? {
    "String" => Ok(Some(JsDevupModelColumnType::String)),
    "Number" => Ok(Some(JsDevupModelColumnType::Integer)),
    "Boolean" => Ok(Some(JsDevupModelColumnType::Boolean)),
    "Date" => Ok(Some(JsDevupModelColumnType::Date)),
    "Object" => Ok(Some(JsDevupModelColumnType::Any)),
    _ => Ok(None),
  }
}

fn column_options_to_column(
  env: &Env,
  options: &JsDevupModelColumnOptions,
  default_name: String,
  ty: Option<JsDevupModelColumnType>,
  default_value: Option<DevupModelColumnDefault>,
) -> Result<DevupModelColumn> {
  Ok(DevupModelColumn {
    name: options.name.clone().unwrap_or(default_name),
    r#type: options
      .r#type
      .unwrap_or(ty.unwrap_or(JsDevupModelColumnType::String))
      .into(),
    default: default_value,
    nullable: options.nullable.unwrap_or(false),
    primary_key: options.primary_key.unwrap_or(false),
    auto_increment: options.auto_increment.unwrap_or(false),
    foreign_key: match &options.foreign_key {
      Some(foreign_key) => get_foreign_key(&env.from_js_value(foreign_key)?)?,
      None => None,
    },
    unique: match &options.unique {
      Some(unique) => get_unique(&env.from_js_value(unique)?)?,
      None => None,
    },
    index: match &options.index {
      Some(index) => get_index(&env.from_js_value(index)?)?,
      None => None,
    },
    comment: options.comment.clone(),
    dto: None,
  })
}
fn get_default(env: &Env, value: &JsUnknown) -> Result<Option<DevupModelColumnDefault>> {
  let ty = value.get_type()?;

  if ty == ValueType::String || ty == ValueType::Number || ty == ValueType::Boolean {
    let default: String = env.from_js_value(value)?;
    Ok(Some(DevupModelColumnDefault::ServerDefault(default)))
  } else if ty == ValueType::Function {
    // local default
    Ok(None)
  } else if ty == ValueType::Object {
    let default: JsFunc = env.from_js_value(value)?;
    Ok(Some(DevupModelColumnDefault::Func(default.value)))
  } else {
    Ok(None)
  }
}

fn get_unique(value: &Value) -> Result<Option<Vec<DevupModelColumnUnique>>> {
  if value.is_boolean() {
    if value.as_bool().unwrap() {
      Ok(Some(vec![DevupModelColumnUnique::True]))
    } else {
      Ok(None)
    }
  } else if value.is_string() {
    Ok(Some(vec![DevupModelColumnUnique::Key(
      value.as_str().unwrap().to_string(),
    )]))
  } else if value.is_array() {
    let value = value.as_array().unwrap();
    let mut unique = Vec::new();
    for v in value {
      if let Some(u) = get_unique(v)? {
        unique.extend(u);
      }
    }
    Ok(Some(unique))
  } else {
    Ok(None)
  }
}

fn get_index(value: &Value) -> Result<Option<Vec<DevupModelColumnIndex>>> {
  if value.is_boolean() {
    if value.as_bool().unwrap() {
      Ok(Some(vec![DevupModelColumnIndex::True]))
    } else {
      Ok(None)
    }
  } else if value.is_string() {
    Ok(Some(vec![DevupModelColumnIndex::Key(
      value.as_str().unwrap().to_string(),
    )]))
  } else if value.is_array() {
    let value = value.as_array().unwrap();
    let mut index = Vec::new();
    for v in value {
      if let Some(i) = get_index(v)? {
        index.extend(i);
      }
    }
    Ok(Some(index))
  } else {
    Ok(None)
  }
}

fn get_foreign_key(value: &Value) -> Result<Option<Vec<String>>> {
  if value.is_string() {
    Ok(Some(vec![value.as_str().unwrap().to_string()]))
  } else if value.is_array() {
    let value = value.as_array().unwrap();
    let mut foreign_key = Vec::new();
    for v in value {
      if let Some(f) = get_foreign_key(v)? {
        foreign_key.extend(f);
      }
    }
    Ok(Some(foreign_key))
  } else {
    Ok(None)
  }
}
