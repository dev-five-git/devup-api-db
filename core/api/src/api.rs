use crate::router::DevupRouter;
use model::DevupModel;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct DevupApi {
    routers: Vec<DevupRouter>,
    models: Vec<DevupModel>,
}
