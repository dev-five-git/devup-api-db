use model::column::{
    DevupModelColumn, DevupModelColumnDefault, DevupModelColumnIndex, DevupModelColumnUnique,
};
use napi::{
    JsString, JsUnknown, ValueType,
    bindgen_prelude::{Array, FromNapiValue},
};
use napi_derive::napi;

use super::devup_model_column_type::JsDevupModelColumnType;

/// DevupModelColumn
#[napi(object, js_name = "DevupModelColumn")]
pub struct JsDevupModelColumn {
    pub name: String,

    #[napi(ts_type = "DevupModelColumnType")]
    pub r#type: JsDevupModelColumnType,

    #[napi(
        ts_type = "Func | string | boolean | number | null | (() => string | number | boolean | null)"
    )]
    pub default: JsUnknown,
    pub nullable: bool,
    pub primary_key: bool,
    pub auto_increment: bool,
    pub foreign_key: Option<JsUnknown>,
    #[napi(ts_type = "string | boolean | string[]")]
    pub unique: Option<JsUnknown>,
    #[napi(ts_type = "string | boolean | string[]")]
    pub index: Option<JsUnknown>,
    pub comment: Option<String>,
}

impl TryFrom<JsDevupModelColumn> for DevupModelColumn {
    type Error = napi::Error;

    fn try_from(value: JsDevupModelColumn) -> Result<Self, Self::Error> {
        Ok(DevupModelColumn {
            name: value.name,
            r#type: value.r#type.into(),
            default: get_default(value.default)?,
            nullable: value.nullable,
            primary_key: value.primary_key,
            auto_increment: value.auto_increment,
            foreign_key: match value.foreign_key {
                Some(foreign_key) => get_foreign_key(foreign_key)?,
                None => None,
            },
            unique: match value.unique {
                Some(unique) => get_unique(unique)?,
                None => None,
            },
            index: match value.index {
                Some(index) => get_index(index)?,
                None => None,
            },
            comment: value.comment,
            dto: None,
        })
    }
}

fn get_default(value: JsUnknown) -> Result<Option<DevupModelColumnDefault>, napi::Error> {
    let ty = value.get_type()?;

    if ty == ValueType::String || ty == ValueType::Number || ty == ValueType::Boolean {
        let default: String = value.coerce_to_string()?.into_utf8()?.as_str()?.to_string();
        Ok(Some(DevupModelColumnDefault::ServerDefault(default)))
    } else if ty == ValueType::Function {
        let default: String = value.coerce_to_string()?.into_utf8()?.as_str()?.to_string();
        Ok(Some(DevupModelColumnDefault::Default(default)))
    } else if ty == ValueType::Object {
        let value: JsString = value.coerce_to_object()?.get_named_property("value")?;
        Ok(Some(DevupModelColumnDefault::Func(
            value.into_utf8()?.as_str()?.to_string(),
        )))
    } else {
        Ok(None)
    }
}
fn get_unique(value: JsUnknown) -> Result<Option<Vec<DevupModelColumnUnique>>, napi::Error> {
    let ty = value.get_type()?;

    if ty == ValueType::Boolean {
        if value.coerce_to_bool()?.get_value()? {
            Ok(Some(vec![DevupModelColumnUnique::True]))
        } else {
            Ok(None)
        }
    } else if ty == ValueType::String {
        Ok(Some(vec![DevupModelColumnUnique::Key(
            value.coerce_to_string()?.into_utf8()?.as_str()?.to_string(),
        )]))
    } else if ty == ValueType::Object {
        if value.is_array()? {
            let value: Array = Array::from_unknown(value)?;
            let mut unique = Vec::new();
            for i in 0..value.len() {
                let item: Option<JsUnknown> = value.get(i)?;
                if let Some(u) = item {
                    unique.extend(get_unique(u)?.unwrap_or_default());
                }
            }
            Ok(Some(unique))
        } else {
            Ok(None)
        }
    } else {
        Ok(None)
    }
}

fn get_index(value: JsUnknown) -> Result<Option<Vec<DevupModelColumnIndex>>, napi::Error> {
    let ty = value.get_type()?;

    if ty == ValueType::Boolean {
        if value.coerce_to_bool()?.get_value()? {
            Ok(Some(vec![DevupModelColumnIndex::True]))
        } else {
            Ok(None)
        }
    } else if ty == ValueType::String {
        Ok(Some(vec![DevupModelColumnIndex::Key(
            value.coerce_to_string()?.into_utf8()?.as_str()?.to_string(),
        )]))
    } else if ty == ValueType::Object {
        if value.is_array()? {
            let value: Array = Array::from_unknown(value)?;
            let mut index = Vec::new();
            for i in 0..value.len() {
                let item: Option<JsUnknown> = value.get(i)?;
                if let Some(i) = item {
                    index.extend(get_index(i)?.unwrap_or_default());
                }
            }
            Ok(Some(index))
        } else {
            Ok(None)
        }
    } else {
        Ok(None)
    }
}

fn get_foreign_key(value: JsUnknown) -> Result<Option<Vec<String>>, napi::Error> {
    let ty = value.get_type()?;

    if ty == ValueType::String {
        Ok(Some(vec![
            value.coerce_to_string()?.into_utf8()?.as_str()?.to_string(),
        ]))
    } else if ty == ValueType::Object {
        if value.is_array()? {
            let value: Array = Array::from_unknown(value)?;
            let mut foreign_key = Vec::new();
            for i in 0..value.len() {
                let item: Option<JsUnknown> = value.get(i)?;
                if let Some(f) = item {
                    foreign_key.extend(get_foreign_key(f)?.unwrap_or_default());
                }
            }
            Ok(Some(foreign_key))
        } else {
            Ok(None)
        }
    } else {
        Ok(None)
    }
}
