use bincode::{Decode, Encode};
use serde::{Deserialize, Serialize};

use crate::{DevupModelColumn, DevupModelRelation, field::options::DevupModelColumnDtoOption};

pub mod column;
pub mod options;
pub mod relation;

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
