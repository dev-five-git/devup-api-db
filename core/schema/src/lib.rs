use field::DevupSchemaField;
use serde::{Deserialize, Serialize};

pub mod field;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct DevupSchema {
    pub name: String,
    pub fields: Vec<DevupSchemaField>,
}
