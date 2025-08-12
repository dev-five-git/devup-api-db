use std::{collections::HashMap, sync::Arc};

use bincode::{Decode, Encode, config};
use serde::{Deserialize, Serialize};

use crate::{field::DevupModelFieldType, get_shmem_ptr};

#[derive(Debug, Serialize, Deserialize, Clone, Encode, Decode)]
pub struct DevupModel {
    pub name: String,
    pub fields: Vec<DevupModelFieldType>,
}

pub fn add_model(model: DevupModel) -> Result<Arc<DevupModel>, Box<dyn std::error::Error>> {
    let mut shmem = get_shmem_ptr()?;

    let mut data: (HashMap<String, Arc<DevupModel>>, usize) =
        bincode::decode_from_slice(unsafe { shmem.as_slice() }, config::standard())?;
    let n = Arc::new(model);
    data.0.insert(n.name.clone(), n.clone());
    let serialized = bincode::encode_to_vec(&data, config::standard())?;
    unsafe {
        shmem.as_slice_mut()[0..serialized.len()].copy_from_slice(&serialized);
    };
    Ok(n)
}

pub fn get_model(name: &str) -> Result<Arc<DevupModel>, Box<dyn std::error::Error>> {
    let shmem = get_shmem_ptr()?;
    let data: (HashMap<String, Arc<DevupModel>>, usize) =
        bincode::decode_from_slice(unsafe { shmem.as_slice() }, config::standard())?;

    Ok(data.0.get(name).cloned().ok_or("Model not found")?)
}

pub fn get_all_models() -> Result<Vec<Arc<DevupModel>>, Box<dyn std::error::Error>> {
    let shmem = get_shmem_ptr()?;
    let data: (HashMap<String, Arc<DevupModel>>, usize) =
        bincode::decode_from_slice(unsafe { shmem.as_slice() }, config::standard())?;
    Ok(data.0.values().cloned().collect())
}
