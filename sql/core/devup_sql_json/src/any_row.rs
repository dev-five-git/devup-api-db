use serde_json::{Map, Value};
use sqlx::{
    Column, Row, ValueRef,
    any::{AnyQueryResult, AnyRow, AnyTypeInfoKind},
};

pub struct AnyRowJson(pub Map<String, Value>);

impl From<AnyRow> for AnyRowJson {
    fn from(row: AnyRow) -> Self {
        let mut res = Map::new();
        for col in row.columns() {
            let ty = col.type_info().kind();
            let value = get_value_from_type_info(ty, &row, col.ordinal(), true);
            res.insert(col.name().to_string(), value);
        }
        AnyRowJson(res)
    }
}

fn get_value_from_type_info(
    ty: AnyTypeInfoKind,
    row: &AnyRow,
    col_ordinal: usize,
    first: bool,
) -> Value {
    match ty {
        AnyTypeInfoKind::Integer => row.get::<i64, usize>(col_ordinal).into(),
        AnyTypeInfoKind::Text => row.get::<String, usize>(col_ordinal).into(),
        AnyTypeInfoKind::Null => {
            if !first {
                Value::Null
            } else {
                get_value_from_type_info(
                    row.try_get_raw(col_ordinal).unwrap().type_info().kind(),
                    row,
                    col_ordinal,
                    false,
                )
            }
        }
        AnyTypeInfoKind::Bool => row.get::<bool, usize>(col_ordinal).into(),
        AnyTypeInfoKind::SmallInt => row.get::<i32, usize>(col_ordinal).into(),
        AnyTypeInfoKind::BigInt => row.get::<i64, usize>(col_ordinal).into(),
        AnyTypeInfoKind::Real => row.get::<f64, usize>(col_ordinal).into(),
        AnyTypeInfoKind::Double => row.get::<f64, usize>(col_ordinal).into(),
        AnyTypeInfoKind::Blob => row.get::<Vec<u8>, usize>(col_ordinal).into(),
    }
}

impl From<AnyQueryResult> for AnyRowJson {
    fn from(row: AnyQueryResult) -> Self {
        let mut res = Map::new();
        // for col in row.
        //     let ty = col.type_info().kind();
        //     let value = get_value_from_type_info(ty, &row, col.ordinal(), true);
        //     res.insert(col.name().to_string(), value);
        // }
        AnyRowJson(res)
    }
}
