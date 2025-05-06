mod auth_router;
mod crud_router;
mod custom_router;
mod proxy_router;
mod singleton_router;

pub use crate::router::{
    auth_router::AuthRouter, crud_router::CrudRouter, custom_router::CustomRouter,
    proxy_router::ProxyRouter, singleton_router::SingletonRouter,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub enum DevupRouter {
    Crud(CrudRouter),
    Auth(AuthRouter),
    Singleton(SingletonRouter),
    Custom(CustomRouter),
    Proxy(ProxyRouter),
}
