use api::{add_singleton_router, router::SingletonRouter};
use pyo3::prelude::*;
use std::sync::Arc;

use crate::py_utils::get_route_path;

// routes
#[pyclass(name = "SingletonRouter")]
pub struct PySingletonRouter(Arc<SingletonRouter>);
#[pymethods]
impl PySingletonRouter {
    #[new]
    fn new() -> PyResult<Self> {
        Ok(Self(
            add_singleton_router(SingletonRouter {
                path: get_route_path()?,
                name: "test".to_string(),
                model: "test".to_string(),
                default: Default::default(),
                route: Default::default(),
                auth: Default::default(),
            })
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?,
        ))
    }
}

#[pyfunction]
pub fn get_all_singleton_routers() -> PyResult<Vec<PySingletonRouter>> {
    Ok(api::get_all_singleton_routers()
        .iter()
        .map(|router| PySingletonRouter(router.clone()))
        .collect())
}
