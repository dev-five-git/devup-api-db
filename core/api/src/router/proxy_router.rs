use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProxyRouter {
    pub name: String,
    pub path: String,
}
