pub mod column;
pub mod utils;

pub use column::DevupModelFieldType;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DevupModel {
    pub name: String,
    pub fields: Vec<DevupModelFieldType>,
}
