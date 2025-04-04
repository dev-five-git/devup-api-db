use api::{add_custom_router, router::CustomRouter};
use pyo3::prelude::*;
use std::sync::Arc;

use crate::py_utils::{convert_to_route_path, get_route_path};

// routes
#[pyclass(name = "CustomRouter")]
pub struct PyCustomRouter(Arc<CustomRouter>);
#[pymethods]
impl PyCustomRouter {
    #[new]
    fn new(name: &str) -> PyResult<Self> {
        let path = convert_to_route_path(get_route_path()?.as_str());
        Ok(Self(
            add_custom_router(CustomRouter {
                path,
                name: name.to_string(),
                auth: Default::default(),
                routes: Default::default(),
            })
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?,
        ))
    }
}

#[pyfunction]
pub fn get_all_custom_routers() -> PyResult<Vec<PyCustomRouter>> {
    Ok(api::get_all_custom_routers()
        .iter()
        .map(|router| PyCustomRouter(router.clone()))
        .collect())
}
