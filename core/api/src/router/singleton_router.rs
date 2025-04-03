use crate::auth::Auth;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, PartialEq, Hash, Eq, Clone)]
pub enum SingletonMethodType {
    Get,
    Update,
    Patch,
    Delete,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SingletonRouter {
    pub name: String,
    pub path: String,
    pub model: String,

    pub route: HashMap<SingletonMethodType, bool>,
    pub auth: HashMap<SingletonMethodType, Auth>,

    pub default: Value,
}
