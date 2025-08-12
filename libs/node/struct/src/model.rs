use model::{field::DevupModelFieldType, model::DevupModel};
use napi::Either;
use napi_derive::napi;

use crate::field::{column::JsDevupModelColumn, relation::JsDevupModelRelation};

#[napi(object, js_name = "DevupModel")]
pub struct JsDevupModel {
    pub name: String,
    pub fields: Vec<Either<JsDevupModelColumn, JsDevupModelRelation>>,
}

impl From<JsDevupModel> for DevupModel {
    fn from(value: JsDevupModel) -> Self {
        DevupModel {
            name: value.name,
            fields: value
                .fields
                .into_iter()
                .map(|e| match e {
                    Either::A(column) => DevupModelFieldType::Column(column.into()),
                    Either::B(relation) => DevupModelFieldType::Relation(relation.into()),
                })
                .collect(),
        }
    }
}
