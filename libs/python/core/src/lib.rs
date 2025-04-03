mod py_utils;
mod router;
use std::collections::HashSet;
use std::sync::Mutex;

use crate::py_utils::get_route_path;
use crate::router::auth_router::{get_all_auth_routers, PyAuthRouter};
use crate::router::crud_router::{get_all_crud_routers, PyCrudRouter};
use crate::router::custom_router::{get_all_custom_routers, PyCustomRouter};
use crate::router::proxy_router::{get_all_proxy_routers, PyProxyRouter};
use crate::router::singleton_router::{get_all_singleton_routers, PySingletonRouter};
use ::utils::collect_files;
use api::{
    add_auth_router, add_crud_router, add_custom_router, add_model, add_proxy_router,
    add_singleton_router,
};
use model::column::{DevupModelColumn, DevupModelColumnType, DevupModelFieldType};
use model::DevupModel;
use once_cell::sync::Lazy;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyType};
use schema::field::DevupSchemaField;
use schema::DevupSchema;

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
                        autoincrement: false,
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
            autoincrement: false,
        }))
    }
}

// schema

#[pyclass(subclass)]
struct Schema(DevupSchema);

#[pymethods]
impl Schema {
    fn __init_subclass__(&self, cls: &Bound<'_, PyType>) -> PyResult<()> {
        println!("Schema created");
        Ok(())
    }
}

#[pyclass]
struct Field(DevupSchemaField);

// utils
#[pyfunction]
fn import_routes() -> PyResult<()> {
    Python::with_gil(|py| {
        for path in collect_files("routes", "py")
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyImportError, _>(e.to_string()))?
        {
            py.import(&path.replace("/", ".").replace("\\", ".")[..path.len() - 3])?;
        }
        Ok(())
    })
}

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
fn devup_api_core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // router
    m.add_class::<PyCrudRouter>()?;
    m.add_class::<PySingletonRouter>()?;
    m.add_class::<PyCustomRouter>()?;
    m.add_class::<PyProxyRouter>()?;
    m.add_class::<PyAuthRouter>()?;

    // model
    m.add_class::<Model>()?;
    m.add_class::<Column>()?;

    // schema
    m.add_class::<Schema>()?;
    m.add_class::<Field>()?;

    // utils
    m.add_function(wrap_pyfunction!(import_routes, m)?)?;
    m.add_function(wrap_pyfunction!(import_models, m)?)?;

    // routes
    m.add_function(wrap_pyfunction!(get_all_crud_routers, m)?)?;
    m.add_function(wrap_pyfunction!(get_all_singleton_routers, m)?)?;
    m.add_function(wrap_pyfunction!(get_all_auth_routers, m)?)?;
    m.add_function(wrap_pyfunction!(get_all_custom_routers, m)?)?;
    m.add_function(wrap_pyfunction!(get_all_proxy_routers, m)?)?;

    // models
    m.add_function(wrap_pyfunction!(get_all_models, m)?)?;
    Ok(())
}
