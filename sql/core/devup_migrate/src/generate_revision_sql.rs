use crate::revision::{DevupSqlRevision, DevupSqlRevisionAction};
use sqlx::query::Query;
use sqlx::{Any, Database, Pool, Transaction, query};

pub struct GenerateRevisionActionSqlWithParams {
    pub sql: String,
    pub params: Vec<String>,
}

pub struct GenerateRevisionActionSqlResult {
    pub result: Vec<GenerateRevisionActionSqlWithParams>,
}

pub fn generate_revision_action_sql(
    revision_action: &DevupSqlRevisionAction,
) -> GenerateRevisionActionSqlResult {
    let mut result = Vec::new();

    match revision_action {
        DevupSqlRevisionAction::CreateTable { table, columns } => {
            let mut sql = String::new();
            let mut params = Vec::new();
            sql = "CREATE TABLE ?".to_string();
            params.push(table.clone());
            for column in columns {
                params.push(column.name.clone());
            }
            result.push(GenerateRevisionActionSqlWithParams { sql, params });
        }
        DevupSqlRevisionAction::DropTable { table } => {
            let mut sql = String::new();
            let mut params = Vec::new();
            sql = "DROP TABLE ?".to_string();
            params.push(table.clone());
            result.push(GenerateRevisionActionSqlWithParams { sql, params });
        }

        DevupSqlRevisionAction::AddColumn { table, column } => {
            let mut sql = String::new();
            let mut params = Vec::new();
            sql = "ALTER TABLE ? ADD COLUMN ?".to_string();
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
