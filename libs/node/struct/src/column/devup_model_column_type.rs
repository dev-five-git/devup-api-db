use model::column::DevupModelColumnType;
use napi_derive::napi;
use std::collections::HashSet;

/// DevupModelColumnType
#[derive(Debug)]
#[napi(js_name = "DevupModelColumnType", string_enum)]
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
            JsDevupModelColumnType::String => DevupModelColumnType::String(255),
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
