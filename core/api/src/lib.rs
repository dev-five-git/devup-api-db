pub mod api;
pub mod auth;
pub mod router;

use crate::router::{AuthRouter, CrudRouter, CustomRouter, ProxyRouter, SingletonRouter};
use once_cell::sync::Lazy;
use schema::DevupSchema;
use std::{
    collections::HashMap,
    error::Error,
    sync::{Arc, Mutex},
};

// Router
static CRUD_ROUTER_MAP: Lazy<Mutex<HashMap<String, Arc<CrudRouter>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

static SINGLETON_ROUTER_MAP: Lazy<Mutex<HashMap<String, Arc<SingletonRouter>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

static AUTH_ROUTER_MAP: Lazy<Mutex<HashMap<String, Arc<AuthRouter>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

static CUSTOM_ROUTER_MAP: Lazy<Mutex<HashMap<String, Arc<CustomRouter>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

static PROXY_ROUTER_MAP: Lazy<Mutex<HashMap<String, Arc<ProxyRouter>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

pub fn add_crud_router(router: CrudRouter) -> Result<Arc<CrudRouter>, Box<dyn Error>> {
    let mut crud_router_map = CRUD_ROUTER_MAP.lock().unwrap();
    let cloned = Arc::new(router);
    if crud_router_map.contains_key(&cloned.name) {
        return Err("Crud router already exists".into());
    }
    crud_router_map.insert(cloned.name.clone(), Arc::clone(&cloned));
    Ok(cloned)
}

pub fn add_singleton_router(
    router: SingletonRouter,
) -> Result<Arc<SingletonRouter>, Box<dyn Error>> {
    let mut singleton_router_map = SINGLETON_ROUTER_MAP.lock().unwrap();
    let cloned = Arc::new(router);
    if singleton_router_map.contains_key(&cloned.name) {
        return Err("Singleton router already exists".into());
    }
    singleton_router_map.insert(cloned.name.clone(), Arc::clone(&cloned));
    Ok(cloned)
}

pub fn add_auth_router(router: AuthRouter) -> Result<Arc<AuthRouter>, Box<dyn Error>> {
    let mut auth_router_map = AUTH_ROUTER_MAP.lock().unwrap();
    let cloned = Arc::new(router);
    if auth_router_map.contains_key(&cloned.name) {
        return Err("Auth router already exists".into());
    }
    auth_router_map.insert(cloned.name.clone(), Arc::clone(&cloned));
    Ok(cloned)
}

pub fn add_custom_router(router: CustomRouter) -> Result<Arc<CustomRouter>, Box<dyn Error>> {
    let mut custom_router_map = CUSTOM_ROUTER_MAP.lock().unwrap();
    let cloned = Arc::new(router);
    if custom_router_map.contains_key(&cloned.name) {
        return Err("Custom router already exists".into());
    }
    custom_router_map.insert(cloned.name.clone(), Arc::clone(&cloned));
    Ok(cloned)
}

pub fn add_proxy_router(router: ProxyRouter) -> Result<Arc<ProxyRouter>, Box<dyn Error>> {
    let mut proxy_router_map = PROXY_ROUTER_MAP.lock().unwrap();
    let cloned = Arc::new(router);
    if proxy_router_map.contains_key(&cloned.name) {
        return Err("Proxy router already exists".into());
    }
    proxy_router_map.insert(cloned.name.clone(), Arc::clone(&cloned));
    Ok(cloned)
}

pub fn get_all_crud_routers() -> Vec<Arc<CrudRouter>> {
    let crud_router_map = CRUD_ROUTER_MAP.lock().unwrap();
    crud_router_map.values().map(Arc::clone).collect()
}

pub fn get_all_singleton_routers() -> Vec<Arc<SingletonRouter>> {
    let singleton_router_map = SINGLETON_ROUTER_MAP.lock().unwrap();
    singleton_router_map.values().map(Arc::clone).collect()
}

pub fn get_all_auth_routers() -> Vec<Arc<AuthRouter>> {
    let auth_router_map = AUTH_ROUTER_MAP.lock().unwrap();
    auth_router_map.values().map(Arc::clone).collect()
}

pub fn get_all_custom_routers() -> Vec<Arc<CustomRouter>> {
    let custom_router_map = CUSTOM_ROUTER_MAP.lock().unwrap();
    custom_router_map.values().map(Arc::clone).collect()
}

pub fn get_all_proxy_routers() -> Vec<Arc<ProxyRouter>> {
    let proxy_router_map = PROXY_ROUTER_MAP.lock().unwrap();
    proxy_router_map.values().map(Arc::clone).collect()
}

// Schema

static SCHEMA_MAP: Lazy<Mutex<HashMap<String, Arc<DevupSchema>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

pub fn add_schema(schema: DevupSchema) {
    let mut schema_map = SCHEMA_MAP.lock().unwrap();
    schema_map.insert(schema.name.clone(), Arc::new(schema));
}

pub fn get_schema(name: &str) -> Option<Arc<DevupSchema>> {
    let schema_map = SCHEMA_MAP.lock().unwrap();
    schema_map.get(name).map(Arc::clone)
}

pub fn get_all_schemas() -> Vec<Arc<DevupSchema>> {
    let schema_map = SCHEMA_MAP.lock().unwrap();
    schema_map.values().cloned().collect()
}

// Model

static MODEL_MAP: Lazy<Mutex<HashMap<String, Arc<model::DevupModel>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

pub fn add_model(model: model::DevupModel) {
    let mut model_map = MODEL_MAP.lock().unwrap();
    model_map.insert(model.name.clone(), Arc::new(model));
}

pub fn get_model(name: &str) -> Option<Arc<model::DevupModel>> {
    let model_map = MODEL_MAP.lock().unwrap();
    model_map.get(name).cloned()
}

pub fn get_all_models() -> Vec<Arc<model::DevupModel>> {
    let model_map = MODEL_MAP.lock().unwrap();
    model_map.values().cloned().collect()
}

pub fn get_model_storage() -> HashMap<String, Arc<model::DevupModel>> {
    let model_map = MODEL_MAP.lock().unwrap();
    model_map
        .iter()
        .map(|(name, model)| (name.clone(), Arc::clone(model)))
        .collect()
}
