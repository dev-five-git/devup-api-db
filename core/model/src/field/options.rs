use api_option::DtoType;
use bincode::{Decode, Encode};
use serde::{Deserialize, Serialize};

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
