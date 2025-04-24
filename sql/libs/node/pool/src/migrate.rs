use devup_node_struct::column::devup_model_column::JsDevupModelColumn;

#[napi(object)]
pub struct JsDevupSqlRevisionAction {
    pub action: String,
    pub table: String,
    pub name: Option<String>,
    pub columns: Option<Vec<JsDevupModelColumn>>,
    pub value: Option<Vec<String>>,
}

#[napi(object)]
pub struct JsDevupSqlRevision {
    pub name: String,
    pub version: i32,
    pub description: String,
    pub created_at: String,
    pub up: Vec<JsDevupSqlRevisionAction>,
    pub down: Vec<JsDevupSqlRevisionAction>,
}
