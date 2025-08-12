use model::DevupModelRelation;
use napi_derive::napi;

use crate::field::options::JsDevupModelColumnDtoOption;

#[derive(Debug)]
#[napi(object, js_name = "DevupModelRelation")]
pub struct JsDevupModelRelation {
  pub name: String,
  pub field: Option<String>,
  pub dto: Option<JsDevupModelColumnDtoOption>,
}

impl From<JsDevupModelRelation> for DevupModelRelation {
  fn from(value: JsDevupModelRelation) -> Self {
    DevupModelRelation {
      name: value.name,
      field: value.field,
      dto: value.dto.map(|e| e.into()),
    }
  }
}
