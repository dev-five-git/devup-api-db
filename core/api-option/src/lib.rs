use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub enum DtoType {
    One,
    List,
    Create,
    Update,
    Patch,
    Delete,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DevupApiOption {
    pub pick: Vec<String>,
    pub omit: Vec<String>,
    pub scope: Vec<String>,
}
