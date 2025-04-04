use chrono::{DateTime, Utc};
use model::column::DevupModelColumn;

pub enum DevupSqlRevisionAction {
    CreateTable {
        name: String,
        columns: Vec<DevupModelColumn>,
    },
    DropTable,
    AddColumn,
    DropColumn,
    AddIndex,
    DropIndex,
    AddForeignKey,
    DropForeignKey,
}

pub struct DevupSqlRevision {
    id: String,
    name: String,
    version: i32,
    description: String,
    created_at: DateTime<Utc>,
    up: Vec<DevupSqlRevisionAction>,
    down: Vec<DevupSqlRevisionAction>,
}
