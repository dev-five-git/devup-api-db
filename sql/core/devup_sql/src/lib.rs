mod utils;
use std::{collections::HashMap, sync::Arc};

use inflections::case::{to_camel_case, to_snake_case};
use model::{
    ObjectFieldNameType, field::DevupModelFieldType, model::DevupModel,
    utils::find_foreign_key_target,
};
use utils::split_to_sort;

pub struct DevupSqlJoin {
    target: String,
    on: String,
}
pub struct DevupSqlResult {
    fields: Vec<String>,
    from: String,
    joins: Vec<DevupSqlJoin>,
    sort: Vec<(String, Option<String>)>,
}

impl DevupSqlResult {
    pub fn to_sql(&self, field_name_type: ObjectFieldNameType) -> String {
        let mut sql = format!(
            "SELECT {} FROM {}",
            self.fields
                .iter()
                .map(|f| match field_name_type {
                    ObjectFieldNameType::SnakeCase => to_snake_case(f),
                    ObjectFieldNameType::CamelCase =>
                        format!("{} AS {}", to_snake_case(f), to_camel_case(f)),
                })
                .collect::<Vec<String>>()
                .join(","),
            to_snake_case(&self.from)
        );
        for join in &self.joins {
            sql.push_str(&format!(
                " LEFT JOIN {} ON {}",
                to_snake_case(&join.target),
                to_snake_case(&join.on)
            ));
        }
        if !self.sort.is_empty() {
            sql.push_str(&format!(
                " ORDER BY {}",
                self.sort
                    .iter()
                    .map(|(field, order)| {
                        match order {
                            Some(order) => format!("{} {}", field, order),
                            None => field.clone(),
                        }
                    })
                    .collect::<Vec<String>>()
                    .join(",")
            ));
        }
        sql
    }
}

#[derive(Debug, Default)]
pub struct DevupSqlFindOption {
    pub pick: Vec<String>,
    pub omit: Vec<String>,
    pub scope: Vec<String>,
    pub sort: Vec<String>,
}

pub fn generate_find_sql_result(
    model: &DevupModel,
    option: Option<DevupSqlFindOption>,
    model_storage: &HashMap<String, Arc<DevupModel>>,
) -> DevupSqlResult {
    _generate_find_sql_result(model, &option, model_storage, "")
}

fn _generate_find_sql_result(
    model: &DevupModel,
    option: &Option<DevupSqlFindOption>,
    model_storage: &HashMap<String, Arc<DevupModel>>,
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

    let DevupSqlFindOption {
        pick,
        omit,
        scope,
        sort,
    } = match option {
        Some(option) => option,
        None => &DevupSqlFindOption::default(),
    };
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

        match field {
            DevupModelFieldType::Column(_) => {
                if prefix.is_empty() {
                    fields.push(name.clone());
                } else {
                    fields.push(format!("{prefix}.{name}"));
                }
            }
            DevupModelFieldType::Relation(relation) => {
                let relation_info = find_foreign_key_target(model, relation).unwrap();

                let target_model =
                    relation_info.foreign_key.split(".").collect::<Vec<&str>>()[0].to_string();
                let prefix = if prefix.is_empty() {
                    &target_model
                } else {
                    &format!("{prefix}.{target_model}")
                };
                let relation_fields = _generate_find_sql_result(
                    model_storage.get(&target_model).unwrap(),
                    option,
                    model_storage,
                    prefix,
                );

                fields.extend(relation_fields.fields);
                joins.push(DevupSqlJoin {
                    target: target_model,
                    on: format!(
                        "{}.{}={}",
                        model.name, relation_info.field, relation_info.foreign_key
                    ),
                });
            }
        }
    }
    DevupSqlResult {
        fields,
        from: to_snake_case(&model.name),
        joins,
        sort: sort.iter().map(|s| split_to_sort(s)).collect(),
    }
}

#[cfg(test)]
mod test {

    use super::*;
    use model::field::column::{DevupModelColumn, DevupModelColumnType};
    use model::field::relation::DevupModelRelation;

    #[test]
    fn test_generate_sql() {
        let fields: Vec<DevupModelFieldType> = vec![
            DevupModelFieldType::Column(DevupModelColumn {
                name: "id".to_string(),
                r#type: DevupModelColumnType::Integer,
                default: None,
                nullable: false,
                primary_key: true,
                auto_increment: false,
                comment: None,
                dto: None,
                foreign_key: None,
                index: None,
                unique: None,
            }),
            DevupModelFieldType::Column(DevupModelColumn {
                name: "name".to_string(),
                r#type: DevupModelColumnType::String { length: 100 },
                default: None,
                nullable: false,
                primary_key: false,
                auto_increment: false,
                comment: None,
                dto: None,
                foreign_key: None,
                index: None,
                unique: None,
            }),
        ];
        assert_eq!(
            generate_find_sql_result(
                &DevupModel {
                    name: "user".to_string(),
                    fields: fields.clone(),
                },
                Some(DevupSqlFindOption::default()),
                &HashMap::new(),
            )
            .to_sql(ObjectFieldNameType::SnakeCase),
            "SELECT id,name FROM user"
        );
        assert_eq!(
            generate_find_sql_result(
                &DevupModel {
                    name: "user".to_string(),
                    fields: fields.clone(),
                },
                Some(DevupSqlFindOption {
                    omit: vec!["name".to_string()],
                    ..Default::default()
                }),
                &HashMap::new(),
            )
            .to_sql(ObjectFieldNameType::SnakeCase),
            "SELECT id FROM user"
        );

        assert_eq!(
            generate_find_sql_result(
                &DevupModel {
                    name: "user".to_string(),
                    fields: fields.clone(),
                },
                Some(DevupSqlFindOption {
                    pick: vec!["name".to_string()],
                    ..Default::default()
                }),
                &HashMap::new(),
            )
            .to_sql(ObjectFieldNameType::SnakeCase),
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
                auto_increment: false,
                comment: None,
                dto: None,
                foreign_key: None,
                index: None,
                unique: None,
            }),
            DevupModelFieldType::Column(DevupModelColumn {
                name: "name".to_string(),
                r#type: DevupModelColumnType::String { length: 100 },
                default: None,
                nullable: false,
                primary_key: false,
                auto_increment: false,
                comment: None,
                dto: None,
                foreign_key: None,
                index: None,
                unique: None,
            }),
            DevupModelFieldType::Column(DevupModelColumn {
                name: "user_id".to_string(),
                r#type: DevupModelColumnType::Integer,
                foreign_key: Some(vec!["user.id".to_string()]),
                default: None,
                nullable: false,
                primary_key: false,
                auto_increment: false,
                comment: None,
                dto: None,
                index: None,
                unique: None,
            }),
            DevupModelFieldType::Relation(DevupModelRelation {
                name: "user".to_string(),
                field: Some("user_id".to_string()),
                dto: None,
            }),
        ];

        let board = DevupModel {
            name: "board".to_string(),
            fields: fields.clone(),
        };
        let mut model_storage = HashMap::new();
        model_storage.insert("board".to_string(), Arc::new(board));

        model_storage.insert(
            "user".to_string(),
            Arc::new(DevupModel {
                name: "user".to_string(),
                fields: vec![
                    DevupModelFieldType::Column(DevupModelColumn {
                        name: "id".to_string(),
                        r#type: DevupModelColumnType::Integer,
                        default: None,
                        nullable: false,
                        primary_key: false,
                        auto_increment: false,
                        comment: None,
                        dto: None,
                        foreign_key: None,
                        index: None,
                        unique: None,
                    }),
                    DevupModelFieldType::Column(DevupModelColumn {
                        name: "name".to_string(),
                        r#type: DevupModelColumnType::String { length: 100 },
                        default: None,
                        nullable: false,
                        primary_key: false,
                        auto_increment: false,
                        comment: None,
                        dto: None,
                        foreign_key: None,
                        index: None,
                        unique: None,
                    }),
                ],
            }),
        );

        assert_eq!(
            generate_find_sql_result(model_storage.get("board").unwrap(), None, &model_storage,)
                .to_sql(ObjectFieldNameType::SnakeCase),
            "SELECT id,name,user_id,user.id,user.name FROM board LEFT JOIN user ON board.user_id=user.id"
        );

        assert_eq!(
            generate_find_sql_result(
                model_storage.get("board").unwrap(),
                Some(DevupSqlFindOption {
                    pick: vec![],
                    omit: vec![],
                    scope: vec!["user".to_string(), "id".to_string()],
                    sort: vec![],
                }),
                &model_storage,
            )
            .to_sql(ObjectFieldNameType::SnakeCase),
            "SELECT user.id FROM board LEFT JOIN user ON board.user_id=user.id"
        );
    }
}
