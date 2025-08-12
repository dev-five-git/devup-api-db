use std::collections::HashMap;

use model::{field::DevupModelFieldType, model::DevupModel};
use napi::Either;
use napi_derive::napi;

use crate::field::{
    column::{JsDevupModelColumn, JsDevupModelColumnWithoutName},
    relation::{JsDevupModelRelation, JsDevupModelRelationWithoutName},
};

#[napi(object, js_name = "DevupModel")]
pub struct JsDevupModel {
    pub name: String,
    pub fields: Either<
        Vec<Either<JsDevupModelColumn, JsDevupModelRelation>>,
        HashMap<String, Either<JsDevupModelColumnWithoutName, JsDevupModelRelationWithoutName>>,
    >,
}

impl From<JsDevupModel> for DevupModel {
    fn from(value: JsDevupModel) -> Self {
        DevupModel {
            name: value.name,
            fields: match value.fields {
                Either::A(fields) => fields
                    .into_iter()
                    .map(|e| match e {
                        Either::A(column) => DevupModelFieldType::Column(column.into()),
                        Either::B(relation) => DevupModelFieldType::Relation(relation.into()),
                    })
                    .collect(),
                Either::B(fields) => fields
                    .into_iter()
                    .map(|(name, field)| match field {
                        Either::A(column) => DevupModelFieldType::Column(
                            JsDevupModelColumn {
                                name,
                                r#type: column.r#type,
                                default: column.default,
                                nullable: column.nullable,
                                primary_key: column.primary_key,
                                auto_increment: column.auto_increment,
                                foreign_key: column.foreign_key,
                                unique: column.unique,
                                index: column.index,
                                comment: column.comment,
                                dto: column.dto,
                            }
                            .into(),
                        ),
                        Either::B(relation) => DevupModelFieldType::Relation(
                            JsDevupModelRelation {
                                name,
                                field: relation.field,
                                dto: relation.dto,
                            }
                            .into(),
                        ),
                    })
                    .collect::<Vec<DevupModelFieldType>>(),
            },
        }
    }
}
