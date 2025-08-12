use chrono::{DateTime, Utc};
use model::field::column::{DevupModelColumn, DevupModelColumnDefault, DevupModelColumnType};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "action")]
pub enum DevupSqlRevisionAction {
    CreateTable {
        table: String,
        columns: Vec<DevupModelColumn>,
    },
    DropTable {
        table: String,
    },
    AddColumn {
        table: String,
        column: DevupModelColumn,
    },
    RenameColumn {
        table: String,
        name: String,
        new_name: String,
    },
    ChangeColumnType {
        table: String,
        name: String,
        new_type: DevupModelColumnType,
    },
    ChangeColumnDefault {
        table: String,
        name: String,
        new_default: Option<DevupModelColumnDefault>,
    },
    ChangeColumnNullability {
        table: String,
        name: String,
        new_nullability: bool,
    },
    ChangeColumnComment {
        table: String,
        name: String,
        new_comment: Option<String>,
    },
    ChangeColumnAutoIncrement {
        table: String,
        name: String,
        new_auto_increment: bool,
    },
    DropColumn {
        table: String,
        name: String,
    },
    AddIndex {
        table: String,
        column: String,
        name: Option<String>,
    },
    DropIndex {
        column: String,
        table: String,
        name: Option<String>,
    },
    AddForeignKey {
        table: String,
        column: String,
        foreign_key: String,
    },
    DropForeignKey {
        table: String,
        column: String,
        foreign_key: String,
    },
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DevupSqlRevision {
    pub name: String,
    pub version: i32,
    pub description: String,
    pub created_at: DateTime<Utc>,
    pub up: Vec<DevupSqlRevisionAction>,
    pub down: Vec<DevupSqlRevisionAction>,
}
