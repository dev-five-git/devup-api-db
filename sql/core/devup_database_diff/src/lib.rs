use devup_migrate::revision::DevupSqlRevisionAction;
use model::{field::DevupModelFieldType, field::column::DevupModelColumn, model::DevupModel};

pub fn diff_models(
    old_models: &[DevupModel],
    new_models: &[DevupModel],
) -> Vec<DevupSqlRevisionAction> {
    let mut revisions = Vec::new();

    for old_model in old_models {
        let new_model = new_models.iter().find(|m| m.name == old_model.name);

        if new_model.is_none() {
            revisions.push(DevupSqlRevisionAction::DropTable {
                table: old_model.name.clone(),
            });
        }
    }
    for new_model in new_models {
        let old_model = old_models.iter().find(|m| m.name == new_model.name);

        match old_model {
            Some(old_model) => {
                revisions.extend(diff_model(old_model, new_model));
            }
            None => {
                revisions.push(DevupSqlRevisionAction::CreateTable {
                    table: new_model.name.clone(),
                    columns: new_model
                        .fields
                        .iter()
                        .filter_map(|f| {
                            if let DevupModelFieldType::Column(column) = f {
                                Some(column.clone())
                            } else {
                                None
                            }
                        })
                        .collect(),
                });
            }
        }
    }

    revisions
}

fn diff_model(old_model: &DevupModel, new_model: &DevupModel) -> Vec<DevupSqlRevisionAction> {
    let mut revisions = Vec::new();

    for old_field in &old_model.fields {
        if let DevupModelFieldType::Column(old_column) = old_field {
            let new_field = new_model.fields.iter().find_map(|f| {
                if let DevupModelFieldType::Column(column) = f {
                    if column.name == old_column.name {
                        Some(column)
                    } else {
                        None
                    }
                } else {
                    None
                }
            });
            match new_field {
                Some(new_field) => {
                    revisions.extend(diff_column(old_model.name.as_str(), old_column, new_field));
                }
                None => {
                    revisions.push(DevupSqlRevisionAction::DropColumn {
                        name: old_field.get_name(),
                        table: old_model.name.clone(),
                    });
                }
            }
        }
    }
    for new_field in &new_model.fields {
        if let DevupModelFieldType::Column(new_column) = new_field {
            let old_field = old_model.fields.iter().find_map(|f| {
                if let DevupModelFieldType::Column(column) = f {
                    if column.name == new_column.name {
                        Some(column)
                    } else {
                        None
                    }
                } else {
                    None
                }
            });

            match old_field {
                Some(old_field) => {
                    revisions.extend(diff_column(old_model.name.as_str(), old_field, new_column));
                }
                None => {
                    revisions.push(DevupSqlRevisionAction::AddColumn {
                        column: new_column.clone(),
                        table: new_model.name.clone(),
                    });
                }
            }
        }
    }
    revisions
}

fn diff_column(
    table: &str,
    old_column: &DevupModelColumn,
    new_column: &DevupModelColumn,
) -> Vec<DevupSqlRevisionAction> {
    let mut revisions = Vec::new();

    if old_column.name != new_column.name {
        revisions.push(DevupSqlRevisionAction::RenameColumn {
            name: old_column.name.clone(),
            table: table.to_string(),
            new_name: new_column.name.clone(),
        });
    }

    if old_column.r#type != new_column.r#type {
        revisions.push(DevupSqlRevisionAction::ChangeColumnType {
            name: old_column.name.clone(),
            table: table.to_string(),
            new_type: new_column.r#type.clone(),
        });
    }

    if old_column.auto_increment != new_column.auto_increment {
        revisions.push(DevupSqlRevisionAction::ChangeColumnAutoIncrement {
            name: old_column.name.clone(),
            table: table.to_string(),
            new_auto_increment: new_column.auto_increment,
        });
    }

    if old_column.default != new_column.default {
        revisions.push(DevupSqlRevisionAction::ChangeColumnDefault {
            name: old_column.name.clone(),
            table: table.to_string(),
            new_default: new_column.default.clone(),
        });
    }

    if old_column.comment != new_column.comment {
        revisions.push(DevupSqlRevisionAction::ChangeColumnComment {
            name: old_column.name.clone(),
            table: table.to_string(),
            new_comment: new_column.comment.clone(),
        });
    }

    revisions
}

#[cfg(test)]
mod diff_column {
    use model::field::column::DevupModelColumnType;

    use super::*;

    #[test]
    fn test_no_changes_column() {
        let old_column = DevupModelColumn {
            name: "test".to_string(),
            r#type: DevupModelColumnType::String { length: 10 },
            default: None,
            nullable: false,
            primary_key: false,
            foreign_key: None,
            unique: None,
            index: None,
            auto_increment: false,
            comment: None,
            dto: None,
        };
        let new_column = DevupModelColumn {
            name: "test".to_string(),
            r#type: DevupModelColumnType::String { length: 10 },
            default: None,
            nullable: false,
            primary_key: false,
            foreign_key: None,
            unique: None,
            index: None,
            auto_increment: false,
            comment: None,
            dto: None,
        };
        assert_eq!(diff_column("test", &old_column, &new_column), vec![]);
    }

    #[test]
    fn test_diff_column_type() {
        let old_column = DevupModelColumn {
            name: "test".to_string(),
            r#type: DevupModelColumnType::String { length: 10 },
            default: None,
            nullable: false,
            primary_key: false,
            foreign_key: None,
            unique: None,
            index: None,
            auto_increment: false,
            comment: None,
            dto: None,
        };
        let new_column = DevupModelColumn {
            name: "test".to_string(),
            r#type: DevupModelColumnType::Number,
            default: None,
            nullable: false,
            primary_key: false,
            foreign_key: None,
            unique: None,
            index: None,
            auto_increment: false,
            comment: None,
            dto: None,
        };
        assert_eq!(
            diff_column("test", &old_column, &new_column),
            vec![DevupSqlRevisionAction::ChangeColumnType {
                name: "test".to_string(),
                table: "test".to_string(),
                new_type: DevupModelColumnType::Number,
            }]
        );
    }

    #[test]
    fn test_diff_column_type_with_default() {
        let old_column = DevupModelColumn {
            name: "test".to_string(),
            r#type: DevupModelColumnType::String { length: 10 },
            default: None,
            nullable: false,
            primary_key: false,
            foreign_key: None,
            unique: None,
            index: None,
            auto_increment: false,
            comment: None,
            dto: None,
        };
        let new_column = DevupModelColumn {
            name: "test".to_string(),
            r#type: DevupModelColumnType::Number,
            default: None,
            nullable: false,
            primary_key: false,
            foreign_key: None,
            unique: None,
            index: None,
            auto_increment: false,
            comment: None,
            dto: None,
        };
        let revisions = diff_column("test", &old_column, &new_column);
        assert_eq!(revisions.len(), 1);
    }
}
