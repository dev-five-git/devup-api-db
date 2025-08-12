use std::collections::HashSet;

use model::{
    DevupModelColumn,
    field::column::{
        DevupModelColumnDefault, DevupModelColumnIndex, DevupModelColumnType,
        DevupModelColumnUnique,
    },
};
use napi::{
    Either,
    bindgen_prelude::{Either3, Either7, Function, Null, Undefined},
};
use napi_derive::napi;

use crate::field::options::JsDevupModelColumnDtoOption;

#[derive(Debug)]
#[napi(js_name = "DevupModelColumnType", discriminant = "kind")]
pub enum JsDevupModelColumnType {
    String { length: u32 },
    Text,
    Boolean,
    Integer,
    SmallInteger,
    BigInteger,
    Float,
    Number,
    Date,
    // timezone
    Time { timezone: bool },
    // timezone
    DateTime { timezone: bool },
    Binary,
    Enum(HashSet<String>),
    // // JSON Column
    // Any,
    // Array(DevupSchemaField),
    // Tuple(Vec<DevupSchemaField>),
    // Object(HashMap<String, DevupSchemaField>),
    // Schema(DevupSchema),
}
impl From<JsDevupModelColumnType> for DevupModelColumnType {
    fn from(value: JsDevupModelColumnType) -> Self {
        match value {
            JsDevupModelColumnType::String { length } => DevupModelColumnType::String { length },
            JsDevupModelColumnType::Text => DevupModelColumnType::Text,
            JsDevupModelColumnType::Boolean => DevupModelColumnType::Boolean,
            JsDevupModelColumnType::Integer => DevupModelColumnType::Integer,
            JsDevupModelColumnType::SmallInteger => DevupModelColumnType::SmallInteger,
            JsDevupModelColumnType::BigInteger => DevupModelColumnType::BigInteger,
            JsDevupModelColumnType::Float => DevupModelColumnType::Float,
            JsDevupModelColumnType::Number => DevupModelColumnType::Number,
            JsDevupModelColumnType::Date => DevupModelColumnType::Date,
            JsDevupModelColumnType::Time { timezone } => DevupModelColumnType::Time { timezone },
            JsDevupModelColumnType::DateTime { timezone } => {
                DevupModelColumnType::DateTime { timezone }
            }
            JsDevupModelColumnType::Binary => DevupModelColumnType::Binary,
            JsDevupModelColumnType::Enum(hash_set) => DevupModelColumnType::Enum(hash_set),
        }
    }
}

#[derive(Debug)]
#[napi(js_name = "DevupModelColumnTypeLiteral", string_enum)]
pub enum JsDevupModelColumnTypeLiteral {
    String,
    Text,
    Boolean,
    Integer,
    SmallInteger,
    BigInteger,
    Float,
    Number,
    Date,
    // timezone
    Time,
    // timezone
    DateTime,
    Binary,
    // // JSON Column
    // Any,
    // Array(DevupSchemaField),
    // Tuple(Vec<DevupSchemaField>),
    // Object(HashMap<String, DevupSchemaField>),
    // Schema(DevupSchema),
}

impl From<JsDevupModelColumnTypeLiteral> for DevupModelColumnType {
    fn from(value: JsDevupModelColumnTypeLiteral) -> Self {
        match value {
            JsDevupModelColumnTypeLiteral::String => DevupModelColumnType::String { length: 255 },
            JsDevupModelColumnTypeLiteral::Text => DevupModelColumnType::Text,
            JsDevupModelColumnTypeLiteral::Boolean => DevupModelColumnType::Boolean,
            JsDevupModelColumnTypeLiteral::Integer => DevupModelColumnType::Integer,
            JsDevupModelColumnTypeLiteral::SmallInteger => DevupModelColumnType::SmallInteger,
            JsDevupModelColumnTypeLiteral::BigInteger => DevupModelColumnType::BigInteger,
            JsDevupModelColumnTypeLiteral::Float => DevupModelColumnType::Float,
            JsDevupModelColumnTypeLiteral::Number => DevupModelColumnType::Number,
            JsDevupModelColumnTypeLiteral::Date => DevupModelColumnType::Date,
            JsDevupModelColumnTypeLiteral::Time => DevupModelColumnType::Time { timezone: true },
            JsDevupModelColumnTypeLiteral::DateTime => {
                DevupModelColumnType::DateTime { timezone: true }
            }
            JsDevupModelColumnTypeLiteral::Binary => DevupModelColumnType::Binary,
        }
    }
}

#[napi(object, js_name = "DevupModelColumnWithoutName")]
pub struct JsDevupModelColumnWithoutName {
    pub r#type: Either<JsDevupModelColumnType, JsDevupModelColumnTypeLiteral>,
    pub default: Option<
        Either7<
            Function<'static, (), (String, bool, f64, i64, Null, Undefined)>,
            String,
            bool,
            f64,
            i64,
            Null,
            Undefined,
        >,
    >,
    pub nullable: Option<bool>,
    pub primary_key: Option<bool>,
    pub auto_increment: Option<bool>,
    pub foreign_key: Option<Either<String, Vec<String>>>,
    pub unique: Option<Either3<bool, Vec<Either<bool, String>>, String>>,
    pub index: Option<Either3<bool, Vec<Either<bool, String>>, String>>,
    pub comment: Option<String>,

    pub dto: Option<JsDevupModelColumnDtoOption>,
}

#[napi(object, js_name = "DevupModelColumn")]
pub struct JsDevupModelColumn {
    pub name: String,

    pub r#type: Either<JsDevupModelColumnType, JsDevupModelColumnTypeLiteral>,
    pub default: Option<
        Either7<
            Function<'static, (), (String, bool, f64, i64, Null, Undefined)>,
            String,
            bool,
            f64,
            i64,
            Null,
            Undefined,
        >,
    >,
    pub nullable: Option<bool>,
    pub primary_key: Option<bool>,
    pub auto_increment: Option<bool>,
    pub foreign_key: Option<Either<String, Vec<String>>>,
    pub unique: Option<Either3<bool, Vec<Either<bool, String>>, String>>,
    pub index: Option<Either3<bool, Vec<Either<bool, String>>, String>>,
    pub comment: Option<String>,

    pub dto: Option<JsDevupModelColumnDtoOption>,
}

impl From<JsDevupModelColumn> for DevupModelColumn {
    fn from(value: JsDevupModelColumn) -> Self {
        DevupModelColumn {
            name: value.name,
            r#type: match value.r#type {
                Either::A(t) => t.into(),
                Either::B(t) => t.into(),
            },
            default: match value.default {
                Some(Either7::A(func)) => Some(DevupModelColumnDefault::Func(func.name().unwrap())),
                Some(Either7::B(string)) => Some(DevupModelColumnDefault::Default(string)),
                Some(Either7::C(bool)) => Some(DevupModelColumnDefault::Default(bool.to_string())),
                Some(Either7::D(f64)) => Some(DevupModelColumnDefault::Default(f64.to_string())),
                Some(Either7::E(i64)) => Some(DevupModelColumnDefault::Default(i64.to_string())),
                Some(Either7::F(_)) => None,
                Some(Either7::G(_)) => None,
                None => None,
            },
            nullable: value.nullable.unwrap_or(false),
            primary_key: value.primary_key.unwrap_or(false),
            auto_increment: value.auto_increment.unwrap_or(false),
            foreign_key: match value.foreign_key {
                Some(Either::A(string)) => Some(vec![string]),
                Some(Either::B(vec)) => Some(vec),
                None => None,
            },
            unique: match value.unique {
                Some(Either3::A(bool)) => {
                    if bool {
                        Some(vec![DevupModelColumnUnique::True])
                    } else {
                        None
                    }
                }
                Some(Either3::B(vec)) => {
                    let vec = vec
                        .into_iter()
                        .filter_map(|e| match e {
                            Either::A(bool) => {
                                if bool {
                                    Some(DevupModelColumnUnique::True)
                                } else {
                                    None
                                }
                            }
                            Either::B(string) => Some(DevupModelColumnUnique::Key(string)),
                        })
                        .collect();
                    Some(vec)
                }
                Some(Either3::C(string)) => Some(vec![DevupModelColumnUnique::Key(string)]),
                None => None,
            },
            index: match value.index {
                Some(Either3::A(bool)) => {
                    if bool {
                        Some(vec![DevupModelColumnIndex::True])
                    } else {
                        None
                    }
                }
                Some(Either3::B(vec)) => {
                    let vec = vec
                        .into_iter()
                        .filter_map(|e| match e {
                            Either::A(bool) => {
                                if bool {
                                    Some(DevupModelColumnIndex::True)
                                } else {
                                    None
                                }
                            }
                            Either::B(string) => Some(DevupModelColumnIndex::Key(string)),
                        })
                        .collect();
                    Some(vec)
                }
                Some(Either3::C(string)) => Some(vec![DevupModelColumnIndex::Key(string)]),
                None => None,
            },
            comment: value.comment,
            dto: None,
        }
    }
}
