use api::{add_auth_router, router::AuthRouter};
use pyo3::prelude::*;
use std::sync::Arc;

use crate::py_utils::get_route_path;

#[pyclass(name = "AuthRouter")]
pub struct PyAuthRouter(Arc<AuthRouter>);
#[pymethods]
impl PyAuthRouter {
    #[new]
    fn new() -> PyResult<Self> {
        Ok(Self(
            add_auth_router(AuthRouter {
                path: get_route_path()?,
                model: "".to_string(),
                name: "".to_string(),
            })
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?,
        ))
    }
}

#[pyfunction]
pub fn get_all_auth_routers() -> PyResult<Vec<PyAuthRouter>> {
    Ok(api::get_all_auth_routers()
        .iter()
        .map(|router| PyAuthRouter(router.clone()))
        .collect())
}
