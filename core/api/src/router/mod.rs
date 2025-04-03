mod auth_router;
mod crud_router;
mod custom_router;
mod proxy_router;
mod singleton_router;

pub use crate::router::auth_router::AuthRouter;
pub use crate::router::crud_router::CrudRouter;
pub use crate::router::custom_router::CustomRouter;
pub use crate::router::proxy_router::ProxyRouter;
pub use crate::router::singleton_router::SingletonRouter;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub enum DevupRouter {
    Crud(CrudRouter),
    Auth(AuthRouter),
    Singleton(SingletonRouter),
    Custom(CustomRouter),
    Proxy(ProxyRouter),
}
