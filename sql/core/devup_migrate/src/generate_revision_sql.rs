use database_strategy::{DatabaseStrategy, QueryParams};
use model::column::DevupModelColumnDefault;

use crate::revision::DevupSqlRevisionAction;

#[derive(Debug)]
pub struct GenerateRevisionActionSqlWithParams {
    pub sql: String,
    pub params: Vec<String>,
}

#[derive(Debug)]
pub struct GenerateRevisionActionSqlResult {
    pub result: Vec<GenerateRevisionActionSqlWithParams>,
}

pub fn generate_revision_action_sql(
    revision_action: &DevupSqlRevisionAction,
    strategy: &Box<dyn DatabaseStrategy>,
) -> GenerateRevisionActionSqlResult {
    let mut result = Vec::new();

    match revision_action {
        DevupSqlRevisionAction::CreateTable { table, columns } => {
            let mut sql = format!("CREATE TABLE {} (", to_snake_case(table));

            let mut primary_keys = vec![];
            for column in columns {
                let column_name = to_snake_case(&column.name);

                sql += &format!(
                    "{} {} {}",
                    column_name,
                    strategy.convert_sql_column_type(column),
                    match column.nullable {
                        true => "NULL",
                        false => "NOT NULL",
                    },
                );
                if column.auto_increment {
                    if let Some(auto_increment_sql) = strategy.get_auto_increment_sql() {
                        sql += &format!(" {}", auto_increment_sql);
                    }
                }
                if column.primary_key {
                    primary_keys.push(column_name);
                }

                if let Some(default) = &column.default {
                    match default {
                        DevupModelColumnDefault::ServerDefault(value) => {
                            sql += &format!(" DEFAULT `{}`", value);
                        }
                        DevupModelColumnDefault::Func(value) => {
                            sql +=
                                &format!(" DEFAULT {}", strategy.get_default_function_sql(value));
                        }
                        _ => {}
                    }
                }

                sql += ", ";
            }
            if !primary_keys.is_empty() {
                sql += &format!("PRIMARY KEY ({})", primary_keys.join(","));
            }
            sql += ")";
            result.push(GenerateRevisionActionSqlWithParams {
                sql,
                params: vec![],
            });
        }
        DevupSqlRevisionAction::DropTable { table } => {
            let sql = "DROP TABLE ?".to_string();
            let mut params = Vec::new();
            params.push(table.clone());
            result.push(GenerateRevisionActionSqlWithParams { sql, params });
        }

        DevupSqlRevisionAction::AddColumn { table, column } => {
            let mut sql = "ALTER TABLE ? ADD COLUMN ?".to_string();
            let mut params = Vec::new();
            params.push(table.clone());
            params.push(column.name.clone());
            result.push(GenerateRevisionActionSqlWithParams { sql, params });
        }
        DevupSqlRevisionAction::RenameColumn {
            table,
            name,
            new_name,
        } => {
            let mut sql = String::new();
            let mut params = Vec::new();
            sql = "ALTER TABLE ? RENAME COLUMN ? TO ?".to_string();
            params.push(table.clone());
            params.push(name.clone());
            params.push(new_name.clone());
            result.push(GenerateRevisionActionSqlWithParams { sql, params });
        }
        DevupSqlRevisionAction::ChangeColumnType {
            table,
            name,
            new_type,
        } => {
            let mut sql = String::new();
            let mut params = Vec::new();
            sql = "ALTER TABLE ? ALTER COLUMN ? TYPE ?".to_string();
            params.push(table.clone());
            params.push(name.clone());
            // params.push(new_type);
            result.push(GenerateRevisionActionSqlWithParams { sql, params });
        }
        DevupSqlRevisionAction::ChangeColumnDefault {
            table,
            name,
            new_default,
        } => {
            let mut sql = String::new();
            let mut params = Vec::new();
            sql = "ALTER TABLE ? ALTER COLUMN ? SET DEFAULT ?".to_string();
            params.push(table.clone());
            params.push(name.clone());
            // params.push(new_default);
            result.push(GenerateRevisionActionSqlWithParams { sql, params });
        }
        DevupSqlRevisionAction::ChangeColumnNullability {
            table,
            name,
            new_nullability,
        } => {
            let mut sql = String::new();
            let mut params = Vec::new();
            sql = "ALTER TABLE ? ALTER COLUMN ? SET NULLABLE ?".to_string();
            params.push(table.clone());
            params.push(name.clone());
            // params.push(new_nullability);
            result.push(GenerateRevisionActionSqlWithParams { sql, params });
        }
        DevupSqlRevisionAction::ChangeColumnComment {
            table,
            name,
            new_comment,
        } => {
            let mut sql = String::new();
            let mut params = Vec::new();
            sql = "ALTER TABLE ? ALTER COLUMN ? SET COMMENT ?".to_string();
            params.push(table.clone());
            params.push(name.clone());
            // params.push(new_comment);
            result.push(GenerateRevisionActionSqlWithParams { sql, params });
        }
        DevupSqlRevisionAction::ChangeColumnAutoIncrement {
            table,
            name,
            new_auto_increment,
        } => {
            let mut sql = String::new();
            let mut params = Vec::new();
            sql = "ALTER TABLE ? ALTER COLUMN ? SET AUTO_INCREMENT ?".to_string();
            params.push(table.clone());
            params.push(name.clone());
            // params.push(new_auto_increment);
            result.push(GenerateRevisionActionSqlWithParams { sql, params });
        }
        DevupSqlRevisionAction::AddIndex {
            table,
            name,
            column,
        } => {
            let mut sql = String::new();
            let mut params = Vec::new();
            sql = "CREATE INDEX ? ON ? (?".to_string();
            // params.push(name);
            params.push(table.clone());
            params.push(column.clone());
            result.push(GenerateRevisionActionSqlWithParams { sql, params });
        }
        DevupSqlRevisionAction::DropIndex {
            table,
            name,
            column,
        } => {
            let mut sql = String::new();
            let mut params = Vec::new();
            sql = "DROP INDEX ? ON ?".to_string();
            // params.push(name);
            params.push(table.clone());
            params.push(column.clone());
            result.push(GenerateRevisionActionSqlWithParams { sql, params });
        }
        DevupSqlRevisionAction::AddForeignKey {
            table,
            column,
            foreign_key,
        } => {
            let mut sql = String::new();
            let mut params = Vec::new();
            sql = "ALTER TABLE ? ADD FOREIGN KEY (?".to_string();
            params.push(table.clone());
            params.push(column.clone());
            params.push(foreign_key.clone());
            result.push(GenerateRevisionActionSqlWithParams { sql, params });
        }
        DevupSqlRevisionAction::DropForeignKey {
            table,
            column,
            foreign_key,
        } => {
            let mut sql = String::new();
            let mut params = Vec::new();
            sql = "ALTER TABLE ? DROP FOREIGN KEY ?".to_string();
            params.push(table.clone());
            params.push(column.clone());
            result.push(GenerateRevisionActionSqlWithParams { sql, params });
        }
        DevupSqlRevisionAction::DropColumn { table, name } => {
            let mut sql = String::new();
            let mut params = Vec::new();
            sql = "ALTER TABLE ? DROP COLUMN ?".to_string();
            params.push(table.clone());
            params.push(name.clone());
            result.push(GenerateRevisionActionSqlWithParams { sql, params });
        }
    }
    GenerateRevisionActionSqlResult { result }
}

fn to_snake_case(s: &str) -> String {
    let mut result = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                result.push('_');
            }
            result.push(c.to_ascii_lowercase());
        } else {
            result.push(c);
        }
    }
    result
}
#[cfg(test)]
mod tests {
    use database_strategy_mysql::MysqlDatabaseStrategy;
    use model::column::DevupModelColumn;
    use model::column::DevupModelColumnType;

    use super::*;
    use crate::revision::DevupSqlRevisionAction;

    #[test]
    fn test_generate_revision_action_sql() {
        let revision_action = DevupSqlRevisionAction::CreateTable {
            table: "User".to_string(),
            columns: vec![
                DevupModelColumn {
                    name: "id".to_string(),
                    r#type: DevupModelColumnType::Integer,
                    nullable: false,
                    primary_key: true,
                    auto_increment: true,
                    comment: None,
                    default: None,
                    dto: None,
                    foreign_key: None,
                    index: None,
                    unique: None,
                },
                DevupModelColumn {
                    name: "username".to_string(),
                    r#type: DevupModelColumnType::String(255),
                    nullable: false,
                    primary_key: false,
                    auto_increment: false,
                    comment: None,
                    default: None,
                    dto: None,
                    foreign_key: None,
                    index: None,
                    unique: None,
                },
            ],
        };
        insta::assert_debug_snapshot!(generate_revision_action_sql(
            &revision_action,
            &(Box::new(MysqlDatabaseStrategy) as Box<dyn DatabaseStrategy>)
        ));
    }
}
