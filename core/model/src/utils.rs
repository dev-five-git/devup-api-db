use std::error::Error;

use crate::{
    DevupModel,
    column::{DevupModelFieldType, DevupModelRelation},
};

pub struct FindForeignKeyTargetResult {
    pub field: String,
    pub foreign_key: String,
}

pub fn find_foreign_key_target(
    model: &DevupModel,
    rel: &DevupModelRelation,
) -> Result<FindForeignKeyTargetResult, Box<dyn Error>> {
    let mut ret = None;
    for field in &model.fields {
        if let DevupModelFieldType::Column(column) = field {
            if let Some(foreign_key) = &column.foreign_key {
                for foreign_key in foreign_key {
                    if let Some(relation) = &rel.field {
                        if column.name != relation.clone() {
                            continue;
                        }
                        return Ok(FindForeignKeyTargetResult {
                            field: column.name.clone(),
                            foreign_key: foreign_key.clone(),
                        });
                    }
                    if column.name.starts_with(rel.name.as_str()) {
                        if ret.is_some() {
                            return Err("Multiple foreign keys found".into());
                        }
                        ret = Some(FindForeignKeyTargetResult {
                            field: column.name.clone(),
                            foreign_key: foreign_key.clone(),
                        });
                    }
                }
            }
        }
    }
    if let Some(foreign_key) = ret {
        Ok(foreign_key)
    } else {
        Err("Foreign key not found".into())
    }
}
