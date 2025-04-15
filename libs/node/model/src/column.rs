use std::collections::HashSet;

use model::{
  DevupModelFieldType,
  column::{
    DevupModelColumn, DevupModelColumnDefault, DevupModelColumnIndex, DevupModelColumnType,
    DevupModelColumnUnique,
  },
};

use napi::{
  Env, JSON, JsFunction, JsObject, JsString, JsTypedArray, JsUnknown, NapiRaw, NapiValue,
  bindgen_prelude::*,
};
use serde::{Deserialize, Serialize};

// #[derive(Debug, Serialize, Deserialize)]
#[napi(string_enum)]
pub enum JsDevupModelColumnType {
  String,
  Text,
  Boolean,
  Integer,
  SmallInteger,
  BigInteger,
  Float,
  Number,
  Date,
  Time,
  DateTime,
  Binary,
  Enum,
  // JSON Column
  Any,
}

impl From<JsDevupModelColumnType> for DevupModelColumnType {
  fn from(value: JsDevupModelColumnType) -> Self {
    match value {
      JsDevupModelColumnType::String => DevupModelColumnType::String(25),
      JsDevupModelColumnType::Text => DevupModelColumnType::Text,
      JsDevupModelColumnType::Boolean => DevupModelColumnType::Boolean,
      JsDevupModelColumnType::Integer => DevupModelColumnType::Integer,
      JsDevupModelColumnType::SmallInteger => DevupModelColumnType::SmallInteger,
      JsDevupModelColumnType::BigInteger => DevupModelColumnType::BigInteger,
      JsDevupModelColumnType::Float => DevupModelColumnType::Float,
      JsDevupModelColumnType::Number => DevupModelColumnType::Number,
      JsDevupModelColumnType::Date => DevupModelColumnType::Date,
      JsDevupModelColumnType::Time => DevupModelColumnType::Time { timezone: false },
      JsDevupModelColumnType::DateTime => DevupModelColumnType::DateTime { timezone: false },
      JsDevupModelColumnType::Binary => DevupModelColumnType::Binary,
      JsDevupModelColumnType::Enum => DevupModelColumnType::Enum(HashSet::new()),
      JsDevupModelColumnType::Any => DevupModelColumnType::Any,
    }
  }
}

// #[derive(Debug, Serialize, Deserialize)]
#[napi(object)]
pub struct JsDevupModelColumn {
  pub name: Option<String>,

  pub r#type: Option<JsDevupModelColumnType>,

  #[napi(
    ts_type = "Func | string | boolean | number | null | (() => string | number | boolean | null)"
  )]
  pub default: Option<JsUnknown>,
  pub nullable: Option<bool>,
  pub primary_key: Option<bool>,
  pub auto_increment: Option<bool>,
  pub foreign_key: Option<String>,
  #[napi(ts_type = "string | boolean")]
  pub unique: Option<JsUnknown>,
  #[napi(ts_type = "string | boolean")]
  pub index: Option<JsUnknown>,
  pub comment: Option<String>,
}

#[napi(js_name = "Column")]
pub fn column(env: Env, options: Option<JsDevupModelColumn>) -> Result<JsFunction> {
  env.create_function_from_closure("column", move |ctx| {
    let global = ctx.env.get_global()?;
    let reflect: JsObject = global.get_named_property("Reflect")?;
    let define_metadata: JsFunction = reflect.get_named_property("defineMetadata")?;
    let get_metadata: JsFunction = reflect.get_named_property("getMetadata")?;
    let first: JsObject = ctx.get(0)?;
    let constructor: JsFunction = first.get_named_property("constructor")?;
    let constructor = constructor.into_unknown();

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

    let default_name = ctx.get::<JsString>(1)?.into_utf8()?.as_str()?.to_string();

    array.insert(
      ctx.env.to_js_value(&DevupModelFieldType::Column(
        options
          .as_ref()
          .map(|options| {
            Ok::<_, Error>(DevupModelColumn {
              name: options.name.clone().unwrap_or(default_name.clone()),
              r#type: options
                .r#type
                .unwrap_or(JsDevupModelColumnType::String)
                .into(),
              default: options
                .default
                .as_ref()
                .map(|d| get_default(ctx.env, d))
                .and_then(|d| d.ok())
                .unwrap_or(None),
              nullable: options.nullable.unwrap_or(false),
              primary_key: options.primary_key.unwrap_or(false),
              foreign_key: options.foreign_key.clone(),
              auto_increment: options.auto_increment.unwrap_or(false),
              comment: options.comment.clone(),
              unique: options
                .unique
                .as_ref()
                .map(|u| get_unique(ctx.env, u))
                .and_then(|u| u.ok())
                .unwrap_or(None),
              index: options
                .index
                .as_ref()
                .map(|i| get_index(ctx.env, i))
                .and_then(|i| i.ok())
                .unwrap_or(None),
              dto: None,
            })
          })
          .unwrap_or_else(|| {
            Ok(DevupModelColumn {
              name: default_name,
              r#type: DevupModelColumnType::String(25),
              default: None,
              nullable: false,
              primary_key: false,
              foreign_key: None,
              auto_increment: false,
              comment: None,
              unique: None,
              index: None,
              dto: None,
            })
          })?,
      ))?,
    )?;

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

fn get_default(env: &Env, value: &JsUnknown) -> Result<Option<DevupModelColumnDefault>> {
  let ty = value.get_type()?;

  if ty == ValueType::String || ty == ValueType::Number || ty == ValueType::Boolean {
    let default: String = env.from_js_value(value)?;
    Ok(Some(DevupModelColumnDefault::ServerDefault(default)))
  } else if ty == ValueType::Function {
    let default: String = env.from_js_value(value)?;
    Ok(Some(DevupModelColumnDefault::Default(default)))
  } else if ty == ValueType::Object {
    let default: JsFunc = env.from_js_value(value)?;
    Ok(Some(DevupModelColumnDefault::Func(default.value)))
  } else {
    Ok(None)
  }
}

fn get_unique(env: &Env, value: &JsUnknown) -> Result<Option<DevupModelColumnUnique>> {
  let ty = value.get_type()?;

  if ty == ValueType::Boolean {
    if env.from_js_value(value)? {
      Ok(Some(DevupModelColumnUnique::True))
    } else {
      Ok(None)
    }
  } else if ty == ValueType::String {
    Ok(Some(DevupModelColumnUnique::Key(env.from_js_value(value)?)))
  } else {
    Ok(None)
  }
}

fn get_index(env: &Env, value: &JsUnknown) -> Result<Option<DevupModelColumnIndex>> {
  let ty = value.get_type()?;

  if ty == ValueType::Boolean {
    if env.from_js_value(value)? {
      Ok(Some(DevupModelColumnIndex::True))
    } else {
      Ok(None)
    }
  } else if ty == ValueType::String {
    Ok(Some(DevupModelColumnIndex::Key(env.from_js_value(value)?)))
  } else {
    Ok(None)
  }
}

#[napi(js_name = "Func")]
#[derive(Debug, Serialize, Deserialize)]
pub struct JsFunc {
  pub value: String,
}

#[napi]
impl JsFunc {
  #[napi(factory)]
  pub fn new(value: String) -> Self {
    Self { value }
  }
  #[napi(factory)]
  pub fn now() -> Self {
    Self {
      value: "now()".to_string(),
    }
  }
}
