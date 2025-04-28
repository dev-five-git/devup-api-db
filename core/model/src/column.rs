use api_option::DtoType;
use bincode::{Decode, Encode};
use schema::{DevupSchema, field::DevupSchemaField};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq, Eq, Encode, Decode)]
pub enum DevupModelColumnType {
    String(u32),
    Text,
    Boolean,
    #[default]
    Integer,
    SmallInteger,
    BigInteger,
    Float,
    Number,
    Date,
    Time {
        timezone: bool,
    },
    DateTime {
        timezone: bool,
    },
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
pub enum DevupModelColumnDtoOptionType {
    All,
    Each(Vec<DtoType>),
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Encode, Decode)]
pub struct DevupModelColumnDtoOption {
    pub pick: Option<DevupModelColumnDtoOptionType>,
    pub omit: Option<DevupModelColumnDtoOptionType>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq, Eq, Encode, Decode)]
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

#[derive(Debug, Serialize, Deserialize, Clone, Default, Encode, Decode)]
pub struct DevupModelRelation {
    pub name: String,
    pub field: Option<String>,
    pub dto: Option<DevupModelColumnDtoOption>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Encode, Decode)]
pub enum DevupModelFieldType {
    Column(DevupModelColumn),
    Relation(DevupModelRelation),
}

impl DevupModelFieldType {
    pub fn is_relation(&self) -> bool {
        matches!(self, DevupModelFieldType::Relation(_))
    }
    pub fn is_column(&self) -> bool {
        matches!(self, DevupModelFieldType::Column(_))
    }
    pub fn get_dto(&self) -> Option<&DevupModelColumnDtoOption> {
        match self {
            DevupModelFieldType::Column(column) => column.dto.as_ref(),
            DevupModelFieldType::Relation(relation) => relation.dto.as_ref(),
        }
    }
    pub fn get_name(&self) -> String {
        match self {
            DevupModelFieldType::Column(column) => column.name.clone(),
            DevupModelFieldType::Relation(relation) => relation.name.clone(),
        }
    }
}
