use napi_derive::napi;
use serde::{Deserialize, Serialize};
#[derive(Debug, Serialize, Deserialize)]
#[napi(js_name = "Func")]
pub struct JsFunc {
    pub value: String,
}

#[napi]
impl JsFunc {
    #[napi(factory)]
    pub fn new(value: String) -> Self {
        Self { value }
    }
    #[napi(factory)]
    pub fn now() -> Self {
        Self {
            value: "now()".to_string(),
        }
    }
}
