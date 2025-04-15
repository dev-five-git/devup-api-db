use chrono::{DateTime, Utc};
use model::column::{DevupModelColumn, DevupModelColumnDefault, DevupModelColumnType};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "action")]
pub enum DevupSqlRevisionAction {
    CreateTable {
        name: String,
        columns: Vec<DevupModelColumn>,
    },
    DropTable {
        name: String,
    },
    AddColumn {
        name: String,
        column: DevupModelColumn,
        table: String,
    },
    RenameColumn {
        name: String,
        table: String,
        new_name: String,
    },
    ChangeColumnType {
        name: String,
        table: String,
        new_type: DevupModelColumnType,
    },
    ChangeColumnDefault {
        name: String,
        table: String,
        new_default: Option<DevupModelColumnDefault>,
    },
    ChangeColumnNullability {
        name: String,
        table: String,
        new_nullability: bool,
    },
    ChangeColumnComment {
        name: String,
        table: String,
        new_comment: Option<String>,
    },
    ChangeColumnAutoIncrement {
        name: String,
        table: String,
        new_auto_increment: bool,
    },
    DropColumn {
        name: String,
        table: String,
    },
    AddIndex {
        name: String,
        column: String,
        table: String,
    },
    DropIndex {
        name: String,
        column: String,
        table: String,
    },
    AddForeignKey {
        name: String,
        column: String,
        table: String,
        foreign_key: String,
    },
    DropForeignKey {
        name: String,
        column: String,
        table: String,
    },
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DevupSqlRevision {
    name: String,
    version: i32,
    description: String,
    created_at: DateTime<Utc>,
    up: Vec<DevupSqlRevisionAction>,
    down: Vec<DevupSqlRevisionAction>,
}
