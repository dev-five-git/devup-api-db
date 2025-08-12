use model::{field::DevupModelFieldType, field::column::DevupModelColumnIndex, model::DevupModel};

use crate::revision::{DevupSqlRevision, DevupSqlRevisionAction};

/// generate models from revisions
pub fn generate_models_from_revisions(revisions: &Vec<DevupSqlRevision>) -> Vec<DevupModel> {
    let mut models = Vec::new();
    for revision in revisions {
        for action in &revision.up {
            match action {
                DevupSqlRevisionAction::CreateTable { table, columns } => {
                    models.push(DevupModel {
                        name: table.clone(),
                        fields: columns
                            .iter()
                            .map(|c| DevupModelFieldType::Column(c.clone()))
                            .collect(),
                    });
                }
                DevupSqlRevisionAction::DropTable { table } => {
                    models.remove(models.iter().position(|m| &m.name == table).unwrap());
                }
                DevupSqlRevisionAction::AddColumn { column, table } => {
                    let model = models.iter_mut().find(|m| &m.name == table).unwrap();
                    model
                        .fields
                        .push(DevupModelFieldType::Column(column.clone()));
                }
                DevupSqlRevisionAction::RenameColumn {
                    name,
                    table,
                    new_name,
                } => {
                    let model = models.iter_mut().find(|m| &m.name == table).unwrap();
                    let column = model
                        .fields
                        .iter_mut()
                        .find_map(|f| {
                            if let DevupModelFieldType::Column(c) = f {
                                if &c.name == name { Some(c) } else { None }
                            } else {
                                None
                            }
                        })
                        .unwrap();
                    column.name = new_name.clone();
                }
                DevupSqlRevisionAction::ChangeColumnType {
                    name,
                    table,
                    new_type,
                } => {
                    let model = models.iter_mut().find(|m| &m.name == table).unwrap();
                    let column = model
                        .fields
                        .iter_mut()
                        .find_map(|f| {
                            if let DevupModelFieldType::Column(c) = f {
                                if &c.name == name { Some(c) } else { None }
                            } else {
                                None
                            }
                        })
                        .unwrap();
                    column.r#type = new_type.clone();
                }
                DevupSqlRevisionAction::ChangeColumnDefault {
                    name,
                    table,
                    new_default,
                } => {
                    let model = models.iter_mut().find(|m| &m.name == table).unwrap();
                    let column = model
                        .fields
                        .iter_mut()
                        .find_map(|f| {
                            if let DevupModelFieldType::Column(c) = f {
                                if &c.name == name { Some(c) } else { None }
                            } else {
                                None
                            }
                        })
                        .unwrap();
                    column.default = new_default.clone();
                }
                DevupSqlRevisionAction::ChangeColumnNullability {
                    name,
                    table,
                    new_nullability,
                } => {
                    let model = models.iter_mut().find(|m| &m.name == table).unwrap();
                    let column = model
                        .fields
                        .iter_mut()
                        .find_map(|f| {
                            if let DevupModelFieldType::Column(c) = f {
                                if &c.name == name { Some(c) } else { None }
                            } else {
                                None
                            }
                        })
                        .unwrap();
                    column.nullable = *new_nullability;
                }
                DevupSqlRevisionAction::ChangeColumnComment {
                    name,
                    table,
                    new_comment,
                } => {
                    let model = models.iter_mut().find(|m| &m.name == table).unwrap();
                    let column = model
                        .fields
                        .iter_mut()
                        .find_map(|f| {
                            if let DevupModelFieldType::Column(c) = f {
                                if &c.name == name { Some(c) } else { None }
                            } else {
                                None
                            }
                        })
                        .unwrap();
                    column.comment = new_comment.clone();
                }
                DevupSqlRevisionAction::ChangeColumnAutoIncrement {
                    name,
                    table,
                    new_auto_increment,
                } => {
                    let model = models.iter_mut().find(|m| &m.name == table).unwrap();
                    let column = model
                        .fields
                        .iter_mut()
                        .find_map(|f| {
                            if let DevupModelFieldType::Column(c) = f {
                                if &c.name == name { Some(c) } else { None }
                            } else {
                                None
                            }
                        })
                        .unwrap();
                    column.auto_increment = *new_auto_increment;
                }
                DevupSqlRevisionAction::DropColumn { name, table } => {
                    let model = models.iter_mut().find(|m| &m.name == table).unwrap();
                    model.fields.remove(
                        model
                            .fields
                            .iter()
                            .position(|f| {
                                if let DevupModelFieldType::Column(c) = f {
                                    &c.name == name
                                } else {
                                    false
                                }
                            })
                            .unwrap(),
                    );
                }
                DevupSqlRevisionAction::AddIndex {
                    name,
                    column,
                    table,
                } => {
                    let model = models.iter_mut().find(|m| &m.name == table).unwrap();
                    let column = model
                        .fields
                        .iter_mut()
                        .find_map(|f| {
                            if let DevupModelFieldType::Column(c) = f {
                                if &c.name == column { Some(c) } else { None }
                            } else {
                                None
                            }
                        })
                        .unwrap();
                    match &mut column.index {
                        Some(index) => {
                            index.push(match name {
                                Some(name) => DevupModelColumnIndex::Key(name.clone()),
                                None => DevupModelColumnIndex::True,
                            });
                        }
                        None => {
                            column.index = Some(vec![match name {
                                Some(name) => DevupModelColumnIndex::Key(name.clone()),
                                None => DevupModelColumnIndex::True,
                            }]);
                        }
                    }
                }
                DevupSqlRevisionAction::DropIndex {
                    name,
                    column,
                    table,
                } => {
                    let model = models.iter_mut().find(|m| &m.name == table).unwrap();
                    let column = model
                        .fields
                        .iter_mut()
                        .find_map(|f| {
                            if let DevupModelFieldType::Column(c) = f {
                                if &c.name == column { Some(c) } else { None }
                            } else {
                                None
                            }
                        })
                        .unwrap();
                    if let Some(index) = &mut column.index {
                        index.remove(
                            index
                                .iter()
                                .position(|i| match i {
                                    DevupModelColumnIndex::Key(k) => match &name {
                                        Some(name) => k == name,
                                        None => false,
                                    },
                                    DevupModelColumnIndex::True => name.is_none(),
                                })
                                .unwrap(),
                        );
                        if index.is_empty() {
                            column.index = None;
                        }
                    }
                }
                DevupSqlRevisionAction::AddForeignKey {
                    column,
                    table,
                    foreign_key,
                } => {
                    let model = models.iter_mut().find(|m| &m.name == table).unwrap();
                    let column = model
                        .fields
                        .iter_mut()
                        .find_map(|f| {
                            if let DevupModelFieldType::Column(c) = f {
                                if &c.name == column { Some(c) } else { None }
                            } else {
                                None
                            }
                        })
                        .unwrap();
                    match &mut column.foreign_key {
                        Some(foreign_keys) => {
                            foreign_keys.push(foreign_key.clone());
                        }
                        None => {
                            column.foreign_key = Some(vec![foreign_key.clone()]);
                        }
                    }
                }
                DevupSqlRevisionAction::DropForeignKey {
                    column,
                    table,
                    foreign_key,
                } => {
                    let model = models.iter_mut().find(|m| &m.name == table).unwrap();
                    let column = model
                        .fields
                        .iter_mut()
                        .find_map(|f| {
                            if let DevupModelFieldType::Column(c) = f {
                                if &c.name == column { Some(c) } else { None }
                            } else {
                                None
                            }
                        })
                        .unwrap();
                    if let Some(foreign_keys) = &mut column.foreign_key {
                        foreign_keys.remove(
                            foreign_keys
                                .iter()
                                .position(|fk| fk == foreign_key)
                                .unwrap(),
                        );
                        if foreign_keys.is_empty() {
                            column.foreign_key = None;
                        }
                    }
                }
            }
        }
    }
    models
}
