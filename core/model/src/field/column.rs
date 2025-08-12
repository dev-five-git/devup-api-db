use bincode::{Decode, Encode};
use schema::{DevupSchema, field::DevupSchemaField};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use crate::field::options::DevupModelColumnDtoOption;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Encode, Decode)]
pub enum DevupModelColumnType {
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

    // JSON Column
    Any,
    Array(Box<DevupSchemaField>),
    Tuple(Vec<DevupSchemaField>),
    Object(HashMap<String, DevupSchemaField>),
    Schema(DevupSchema),
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Encode, Decode)]
pub enum DevupModelColumnUnique {
    True,
    Key(String),
}
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Encode, Decode)]
pub enum DevupModelColumnIndex {
    True,
    Key(String),
}
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Encode, Decode)]
pub enum DevupModelColumnDefault {
    Default(String),
    ServerDefault(String),
    Func(String),
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Encode, Decode)]
pub struct DevupModelColumn {
    pub name: String,
    pub r#type: DevupModelColumnType,
    pub default: Option<DevupModelColumnDefault>,
    pub nullable: bool,
    pub primary_key: bool,
    // multiple foreign key
    pub foreign_key: Option<Vec<String>>,
    // multiple unique
    pub unique: Option<Vec<DevupModelColumnUnique>>,
    // multiple index
    pub index: Option<Vec<DevupModelColumnIndex>>,
    pub auto_increment: bool,
    pub comment: Option<String>,
    pub dto: Option<DevupModelColumnDtoOption>,
}
