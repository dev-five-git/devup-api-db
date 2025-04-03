use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum DevupSchemaField {
    String,
    Int,
    Number,
    Float,
    Boolean,
    Array(Box<DevupSchemaField>),
    Object(HashMap<String, DevupSchemaField>),
    Tuple(Vec<DevupSchemaField>),
    Enum(Vec<String>),
    Schema(String),
    Any,
}
