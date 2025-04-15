pub mod column;
pub mod utils;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

pub use column::DevupModelFieldType;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DevupModel {
    pub name: String,
    pub fields: Vec<DevupModelFieldType>,
}

static MODEL_MAP: Lazy<Mutex<HashMap<String, Arc<DevupModel>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

pub fn add_model(model: DevupModel) {
    MODEL_MAP
        .lock()
        .unwrap()
        .insert(model.name.clone(), Arc::new(model));
}

pub fn get_model(name: &str) -> Option<Arc<DevupModel>> {
    MODEL_MAP.lock().unwrap().get(name).cloned()
}

pub fn get_all_models() -> Vec<Arc<DevupModel>> {
    MODEL_MAP.lock().unwrap().values().cloned().collect()
}
