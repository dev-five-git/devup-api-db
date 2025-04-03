use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AuthRouter {
    pub name: String,
    pub path: String,
    pub model: String,
}
