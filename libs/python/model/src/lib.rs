mod py_utils;
use pyo3_stub_gen::{
    define_stub_info_gatherer, derive::gen_stub_pyclass, derive::gen_stub_pyclass_enum,
    derive::gen_stub_pyfunction,
};
use std::sync::Mutex;

use api::add_model;
use model::DevupModel;
use model::column::{DevupModelColumn, DevupModelColumnType, DevupModelFieldType};
use once_cell::sync::Lazy;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyType};
use schema::DevupSchema;
use schema::field::DevupSchemaField;
use utils::collect_files;

#[gen_stub_pyclass]
#[pyclass(subclass)]
#[derive(Debug, Clone)]
struct Model(DevupModel);

static MODELS: Lazy<Mutex<Vec<Py<PyType>>>> = Lazy::new(|| Mutex::new(Vec::new()));

#[pymethods]
impl Model {
    #[classmethod]
    fn __init_subclass__(cls: &Bound<'_, PyType>) -> PyResult<()> {
        // get annotations
        let name = cls.getattr("__name__")?.extract::<String>()?;

        // add name to class
        cls.setattr("name", name.clone())?;

        let annotations = cls.getattr("__annotations__")?;
        let annotations = annotations.downcast::<PyDict>()?;

        // 모델을 정적 Vec에 추가
        MODELS.lock().unwrap().push(cls.clone().unbind());

        add_model(DevupModel {
            name,
            fields: {
                let mut fields = Vec::new();
                for (name, value) in annotations {
                    let column = DevupModelColumn {
                        name: name.extract::<String>()?,
                        foreign_key: None,
                        dto: None,
                        r#type: DevupModelColumnType::Any,
                        default: None,
                        nullable: false,
                        index: None,
                        primary_key: false,
                        comment: None,
                        unique: None,
                        auto_increment: false,
                    };
                    fields.push(DevupModelFieldType::Column(column));
                }
                fields
            },
        });
        Ok(())
    }

    #[getter]
    fn name(&self) -> &str {
        &self.0.name
    }
}

#[gen_stub_pyclass]
#[pyclass]
struct Column(DevupModelColumn);

#[pymethods]
impl Column {
    #[new]
    fn new() -> PyResult<Self> {
        Ok(Self(DevupModelColumn {
            name: "".to_string(),
            foreign_key: None,
            dto: None,
            r#type: DevupModelColumnType::Any,
            default: None,
            nullable: false,
            index: None,
            primary_key: false,
            comment: None,
            unique: None,
            auto_increment: false,
        }))
    }
}

// schema

#[gen_stub_pyclass]
#[pyclass(subclass)]
struct Schema(DevupSchema);

#[pymethods]
impl Schema {
    fn __init_subclass__(&self, cls: &Bound<'_, PyType>) -> PyResult<()> {
        println!("Schema created");
        Ok(())
    }
}

#[gen_stub_pyclass]
#[pyclass]
struct Field(DevupSchemaField);

// utils

#[gen_stub_pyfunction]
#[pyfunction]
fn import_models() -> PyResult<()> {
    Python::with_gil(|py| {
        for path in collect_files("models", "py")
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyImportError, _>(e.to_string()))?
        {
            py.import(&path.replace("/", ".").replace("\\", ".")[..path.len() - 3])?;
        }
        Ok(())
    })
}

#[gen_stub_pyfunction]
#[pyfunction]
fn get_all_models(py: Python<'_>) -> PyResult<Vec<Py<PyType>>> {
    let models = MODELS.lock().unwrap();
    let mut result = Vec::with_capacity(models.len());
    for model in models.iter() {
        result.push(model.clone_ref(py));
    }
    Ok(result)
}

/// A Python module implemented in Rust.
#[pymodule]
fn devup_api_model(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // model
    m.add_class::<Model>()?;
    m.add_class::<Column>()?;

    // schema
    m.add_class::<Schema>()?;
    m.add_class::<Field>()?;

    // models
    m.add_function(wrap_pyfunction!(get_all_models, m)?)?;
    m.add_function(wrap_pyfunction!(import_models, m)?)?;
    Ok(())
}
define_stub_info_gatherer!(stub_info);

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use super::*;

    #[test]
    fn generate_stub() {
        let stub = stub_info();
        if let Ok(stub) = stub {
            stub.generate().unwrap();
            // 파일 이름 변경
            let path = Path::new("devup-api-model.pyi");
            let new_path = Path::new("devup_api_model.pyi");
            fs::rename(path, new_path).unwrap();
        }
    }
}
