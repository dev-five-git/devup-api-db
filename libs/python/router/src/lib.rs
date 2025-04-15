mod py_utils;
mod router;
use std::sync::Mutex;

use crate::router::auth_router::{PyAuthRouter, get_all_auth_routers};

use crate::router::crud_router::{PyCrudRouter, get_all_crud_routers};

use crate::router::custom_router::{PyCustomRouter, get_all_custom_routers};
use crate::router::proxy_router::{PyProxyRouter, get_all_proxy_routers};
use crate::router::singleton_router::{PySingletonRouter, get_all_singleton_routers};
use api::add_model;
use model::DevupModel;
use once_cell::sync::Lazy;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyType};
use pyo3_stub_gen::define_stub_info_gatherer;
use pyo3_stub_gen::derive::gen_stub_pyfunction;
use schema::DevupSchema;
use schema::field::DevupSchemaField;
use utils::collect_files;

// utils
#[pyfunction]
#[gen_stub_pyfunction]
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

define_stub_info_gatherer!(stub_info);

/// A Python module implemented in Rust.
#[pymodule]
fn devup_api_router(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // router
    m.add_class::<PyCrudRouter>()?;
    m.add_class::<PySingletonRouter>()?;
    m.add_class::<PyCustomRouter>()?;
    m.add_class::<PyProxyRouter>()?;
    m.add_class::<PyAuthRouter>()?;

    // utils
    m.add_function(wrap_pyfunction!(import_routes, m)?)?;

    // routes
    m.add_function(wrap_pyfunction!(get_all_crud_routers, m)?)?;
    m.add_function(wrap_pyfunction!(get_all_singleton_routers, m)?)?;
    m.add_function(wrap_pyfunction!(get_all_auth_routers, m)?)?;
    m.add_function(wrap_pyfunction!(get_all_custom_routers, m)?)?;
    m.add_function(wrap_pyfunction!(get_all_proxy_routers, m)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use super::*;

    #[test]
    fn generate_stub() {
        let stub = stub_info();
        if let Ok(stub) = stub {
            stub.generate().unwrap();

            let path = Path::new("devup-api-router.pyi");
            let new_path = Path::new("devup_api_router.pyi");
            fs::rename(path, new_path).unwrap();
        }
    }
}
