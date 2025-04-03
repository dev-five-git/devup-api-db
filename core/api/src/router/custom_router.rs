use crate::auth::Auth;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CustomRoute {
    path: String,
    name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CustomRouter {
    pub name: String,
    pub path: String,

    pub auth: Option<Auth>,

    pub routes: Vec<CustomRoute>,
}
