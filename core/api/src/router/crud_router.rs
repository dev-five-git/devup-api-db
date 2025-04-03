use crate::auth::Auth;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, PartialEq, Hash, Eq, Clone)]
pub enum CrudMethodType {
    List,
    One,
    Create,
    Update,
    Patch,
    Delete,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CrudRouter {
    pub name: String,
    pub path: String,
    pub model: String,

    pub route: HashMap<CrudMethodType, bool>,
    pub auth: HashMap<CrudMethodType, Auth>,
}
