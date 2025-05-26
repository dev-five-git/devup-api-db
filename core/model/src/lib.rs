pub mod column;
pub mod utils;

use std::{collections::HashMap, sync::Arc};

use bincode::{Decode, Encode, config};
pub use column::DevupModelFieldType;

use serde::{Deserialize, Serialize};
use shared_memory::*;
use std::process;

#[derive(Debug, Copy, Clone)]
pub enum ObjectFieldNameType {
    SnakeCase,
    CamelCase,
}

#[derive(Debug, Serialize, Deserialize, Clone, Encode, Decode)]
pub struct DevupModel {
    pub name: String,
    pub fields: Vec<DevupModelFieldType>,
}
// current timestamp

fn get_shmem_ptr() -> Result<Shmem, ShmemError> {
    let pid = process::id();

    let mut shmem = match {
        ShmemConf::new()
            .size(4096)
            .os_id(format!("devup_model_{pid}"))
            .create()
    } {
        Ok(m) => m,
        Err(ShmemError::MappingIdExists | ShmemError::LinkExists) => ShmemConf::new()
            .os_id(format!("devup_model_{pid}"))
            .open()?,
        Err(e) => {
            eprintln!("Unable to create or open shmem file devup_model: {e}");
            return Err(e);
        }
    };
    shmem.set_owner(false);
    Ok(shmem)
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
