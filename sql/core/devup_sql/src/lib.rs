pub mod where_query;
use std::collections::HashMap;

use api_option::{DevupApiOption, DtoType};
use model::{
    DevupModel,
    column::{DevupModelColumnDtoOptionType, DevupModelFieldType},
    utils::find_foreign_key_target,
};

pub struct DevupSqlJoin {
    target: String,
    on: String,
}
pub struct DevupSqlResult {
    fields: Vec<String>,
    from: String,
    joins: Vec<DevupSqlJoin>,
}

impl DevupSqlResult {
    pub fn to_sql(&self) -> String {
        let mut sql = format!("SELECT {} FROM {}", self.fields.join(", "), self.from);
        for join in &self.joins {
            sql.push_str(&format!(" LEFT JOIN {} ON {}", join.target, join.on));
        }
        sql
    }
}

pub fn generate_sql_result(
    dto_type: &DtoType,
    model: &DevupModel,
    option: &DevupApiOption,
    model_storage: &HashMap<String, DevupModel>,
    prefix: &str,
) -> DevupSqlResult {
    let mut fields = Vec::new();
    let mut joins = Vec::new();
    let level = {
        if prefix.is_empty() {
            0
        } else {
            prefix.split(".").count()
        }
    };

    let DevupApiOption { pick, omit, scope } = &option;
    for field in &model.fields {
        let name = field.get_name();
        if !pick.is_empty() && !pick.contains(&name) {
            continue;
        }
        if !omit.is_empty() && omit.contains(&name) {
            continue;
        }
        if !scope.is_empty() && (scope[level] != name) {
            continue;
        }
        if let Some(dto) = field.get_dto() {
            if let Some(omit) = &dto.omit {
                match omit {
                    DevupModelColumnDtoOptionType::All => continue,
                    DevupModelColumnDtoOptionType::Each(dto) => {
                        if dto.contains(dto_type) {
                            continue;
                        }
                    }
                }
                fields.push(name.clone());
                continue;
            }
            if let Some(pick) = &dto.pick {
                match pick {
                    DevupModelColumnDtoOptionType::All => fields.push(name.clone()),
                    DevupModelColumnDtoOptionType::Each(dto) => {
                        if dto.contains(dto_type) {
                            fields.push(name.clone());
                            continue;
                        }
                    }
                }
                continue;
            }
        }
        match field {
            DevupModelFieldType::Column(_) => {
                if prefix.is_empty() {
                    fields.push(name.clone());
                } else {
                    fields.push(format!("{}.{}", prefix, name));
                }
            }
            DevupModelFieldType::Relation(relation) => {
                let relation_info = find_foreign_key_target(model, relation).unwrap();

                let target_model =
                    relation_info.foreign_key.split(".").collect::<Vec<&str>>()[0].to_string();
                let prefix = if prefix.is_empty() {
                    &target_model
                } else {
                    &format!("{}.{}", prefix, target_model)
                };
                let relation_fields = generate_sql_result(
                    dto_type,
                    model_storage.get(target_model.clone().as_str()).unwrap(),
                    option,
                    model_storage,
                    prefix,
                );

                fields.extend(relation_fields.fields);
                joins.push(DevupSqlJoin {
                    target: target_model,
                    on: format!(
                        "{}.{} = {}",
                        model.name, relation_info.field, relation_info.foreign_key
                    ),
                });
            }
        }
    }
    DevupSqlResult {
        fields,
        from: model.name.clone(),
        joins,
    }
}

pub fn generate_sql(
    dto_type: &DtoType,
    model: &DevupModel,
    option: &DevupApiOption,
    model_storage: &HashMap<String, DevupModel>,
) -> String {
    let fields = generate_sql_result(dto_type, model, option, model_storage, "");

    fields.to_sql()
}

#[cfg(test)]
mod test {

    use super::*;
    use model::column::{DevupModelColumn, DevupModelColumnType, DevupModelRelation};

    #[test]
    fn test_generate_sql() {
        let fields: Vec<DevupModelFieldType> = vec![
            DevupModelFieldType::Column(DevupModelColumn {
                name: "id".to_string(),
                r#type: DevupModelColumnType::Integer,
                default: None,
                nullable: false,
                primary_key: true,
                ..Default::default()
            }),
            (DevupModelFieldType::Column(DevupModelColumn {
                name: "name".to_string(),
                r#type: DevupModelColumnType::String(100),
                ..Default::default()
            })),
        ];
        assert_eq!(
            generate_sql(
                &DtoType::One,
                &DevupModel {
                    name: "user".to_string(),
                    fields: fields.clone(),
                },
                &DevupApiOption {
                    pick: vec![],
                    omit: vec![],
                    scope: vec![],
                },
                &HashMap::new(),
            ),
            "SELECT id, name FROM user"
        );
        assert_eq!(
            generate_sql(
                &DtoType::One,
                &DevupModel {
                    name: "user".to_string(),
                    fields: fields.clone(),
                },
                &DevupApiOption {
                    pick: vec![],
                    omit: vec!["name".to_string()],
                    scope: vec![],
                },
                &HashMap::new(),
            ),
            "SELECT id FROM user"
        );

        assert_eq!(
            generate_sql(
                &DtoType::One,
                &DevupModel {
                    name: "user".to_string(),
                    fields: fields.clone(),
                },
                &DevupApiOption {
                    pick: vec!["name".to_string()],
                    omit: vec![],
                    scope: vec![],
                },
                &HashMap::new(),
            ),
            "SELECT name FROM user"
        );
    }

    #[test]
    fn test_generate_sql_with_relation() {
        let fields: Vec<DevupModelFieldType> = vec![
            DevupModelFieldType::Column(DevupModelColumn {
                name: "id".to_string(),
                r#type: DevupModelColumnType::Integer,
                default: None,
                nullable: false,
                primary_key: true,
                ..Default::default()
            }),
            DevupModelFieldType::Column(DevupModelColumn {
                name: "name".to_string(),
                r#type: DevupModelColumnType::String(100),
                ..Default::default()
            }),
            DevupModelFieldType::Column(DevupModelColumn {
                name: "user_id".to_string(),
                r#type: DevupModelColumnType::Integer,
                foreign_key: Some(vec!["user.id".to_string()]),
                ..Default::default()
            }),
            DevupModelFieldType::Relation(DevupModelRelation {
                name: "user".to_string(),
                // field: Some("user_id".to_string()),
                ..Default::default()
            }),
        ];

        let board = DevupModel {
            name: "board".to_string(),
            fields: fields.clone(),
        };
        let mut model_storage = HashMap::new();
        model_storage.insert("board".to_string(), board);

        model_storage.insert(
            "user".to_string(),
            DevupModel {
                name: "user".to_string(),
                fields: vec![
                    DevupModelFieldType::Column(DevupModelColumn {
                        name: "id".to_string(),
                        r#type: DevupModelColumnType::Integer,
                        ..Default::default()
                    }),
                    DevupModelFieldType::Column(DevupModelColumn {
                        name: "name".to_string(),
                        r#type: DevupModelColumnType::String(100),
                        ..Default::default()
                    }),
                ],
            },
        );

        assert_eq!(
            generate_sql(
                &DtoType::One,
                model_storage.get("board").unwrap(),
                &DevupApiOption {
                    pick: vec![],
                    omit: vec![],
                    scope: vec![],
                },
                &model_storage,
            ),
            "SELECT id, name, user_id, user.id, user.name FROM board LEFT JOIN user ON board.user_id = user.id"
        );

        assert_eq!(
            generate_sql(
                &DtoType::One,
                model_storage.get("board").unwrap(),
                &DevupApiOption {
                    pick: vec![],
                    omit: vec![],
                    scope: vec!["user".to_string(), "id".to_string()],
                },
                &model_storage,
            ),
            "SELECT user.id FROM board LEFT JOIN user ON board.user_id = user.id"
        );
    }
}
