use model::column::DevupModelColumnType;
use napi_derive::napi;
use std::collections::HashSet;

use napi::{
    Env, JSON, JsFunction, JsObject, JsString, JsTypedArray, JsUnknown, NapiRaw, NapiValue,
    bindgen_prelude::*,
};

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

impl From<DevupModelColumnType> for JsDevupModelColumnType {
    fn from(value: DevupModelColumnType) -> Self {
        match value {
            DevupModelColumnType::Schema(_) => JsDevupModelColumnType::Any,
            DevupModelColumnType::Array(_) => JsDevupModelColumnType::Any,
            DevupModelColumnType::Tuple(_) => JsDevupModelColumnType::Any,
            DevupModelColumnType::Object(_) => JsDevupModelColumnType::Any,
            DevupModelColumnType::String(_) => JsDevupModelColumnType::String,
            DevupModelColumnType::Text => JsDevupModelColumnType::Text,
            DevupModelColumnType::Boolean => JsDevupModelColumnType::Boolean,
            DevupModelColumnType::Integer => JsDevupModelColumnType::Integer,
            DevupModelColumnType::SmallInteger => JsDevupModelColumnType::SmallInteger,
            DevupModelColumnType::BigInteger => JsDevupModelColumnType::BigInteger,
            DevupModelColumnType::Float => JsDevupModelColumnType::Float,
            DevupModelColumnType::Number => JsDevupModelColumnType::Number,
            DevupModelColumnType::Date => JsDevupModelColumnType::Date,
            DevupModelColumnType::Time { timezone: _ } => JsDevupModelColumnType::Time,
            DevupModelColumnType::DateTime { timezone: _ } => JsDevupModelColumnType::DateTime,
            DevupModelColumnType::Binary => JsDevupModelColumnType::Binary,
            DevupModelColumnType::Enum(_) => JsDevupModelColumnType::Enum,
            DevupModelColumnType::Any => JsDevupModelColumnType::Any,
        }
    }
}
