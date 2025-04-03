use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Auth {
    True,
    False,
    Model(Vec<String>),
}
