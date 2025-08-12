use bincode::{Decode, Encode};
use serde::{Deserialize, Serialize};

use crate::field::options::DevupModelColumnDtoOption;

#[derive(Debug, Serialize, Deserialize, Clone, Encode, Decode)]
pub struct DevupModelRelation {
    pub name: String,
    pub field: Option<String>,
    pub dto: Option<DevupModelColumnDtoOption>,
}
