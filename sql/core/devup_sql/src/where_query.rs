use std::io::{Error, ErrorKind};

use serde_json::Value;

pub fn generate_where_sql(value: &Value) -> Result<String, Error> {
    let mut where_sql = vec![];
    if value.is_object() {
        for (key, value) in value
            .as_object()
            .ok_or(Error::new(ErrorKind::InvalidData, "Value is not an object"))?
        {
            where_sql.push(format!("{} = {}", key, value));
        }
    }
    Ok(where_sql.join(" AND "))
}
