pub mod column;
pub mod utils;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use bincode::{Decode, Encode, config};
pub use column::DevupModelFieldType;

use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use shared_memory::*;
#[derive(Debug, Serialize, Deserialize, Clone, Encode, Decode)]
pub struct DevupModel {
    pub name: String,
    pub fields: Vec<DevupModelFieldType>,
}
// current timestamp
static INIT: Lazy<Mutex<bool>> = Lazy::new(|| Mutex::new(false));

fn get_shmem_ptr() -> Result<Shmem, ShmemError> {
    let shmem = match ShmemConf::new()
        .size(4096)
        .os_id("devup_model_map")
        .create()
    {
        Ok(m) => m,
        Err(ShmemError::MappingIdExists | ShmemError::LinkExists) => {
            ShmemConf::new().os_id("devup_model_map").open().unwrap()
        }
        Err(e) => {
            eprintln!("Unable to create or open shmem file devup_model_map : {e}");
            return Err(e);
        }
    };
    Ok(shmem)
}
pub fn add_model(model: DevupModel) -> Result<(), Box<dyn std::error::Error>> {
    let mut shmem = get_shmem_ptr()?;

    let mut init = INIT.lock().unwrap();

    if !*init {
        *init = true;
        unsafe {
            shmem.as_slice_mut()[0..4096].fill(0);
        }
    }

    let mut data: (HashMap<String, Arc<DevupModel>>, usize) =
        bincode::decode_from_slice(unsafe { shmem.as_slice() }, config::standard())?;
    data.0.insert(model.name.clone(), Arc::new(model));
    let serialized = bincode::encode_to_vec(&data, config::standard())?;
    unsafe {
        shmem.as_slice_mut()[0..serialized.len()].copy_from_slice(&serialized);
    };

    Ok(())
}

pub fn get_model(name: &str) -> Result<Arc<DevupModel>, Box<dyn std::error::Error>> {
    let shmem = get_shmem_ptr()?;
    let data: (HashMap<String, Arc<DevupModel>>, usize) =
        bincode::decode_from_slice(unsafe { shmem.as_slice() }, config::standard())?;

    let model = data.0.get(name).cloned().unwrap();

    Ok(model)
}

pub fn get_all_models() -> Result<Vec<Arc<DevupModel>>, Box<dyn std::error::Error>> {
    let shmem = get_shmem_ptr()?;
    let data: (HashMap<String, Arc<DevupModel>>, usize) =
        bincode::decode_from_slice(unsafe { shmem.as_slice() }, config::standard())?;
    Ok(data.0.values().cloned().collect())
}
