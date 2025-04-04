use api::{add_proxy_router, router::ProxyRouter};
use pyo3::prelude::*;
use std::sync::Arc;

use crate::py_utils::{convert_to_route_path, get_route_path};

#[pyclass(name = "ProxyRouter")]
pub struct PyProxyRouter(Arc<ProxyRouter>);
#[pymethods]
impl PyProxyRouter {
    #[new]
    fn new(name: &str) -> PyResult<Self> {
        let path = convert_to_route_path(get_route_path()?.as_str());
        Ok(Self(
            add_proxy_router(ProxyRouter {
                path,
                name: name.to_string(),
            })
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?,
        ))
    }
}

#[pyfunction]
pub fn get_all_proxy_routers() -> PyResult<Vec<PyProxyRouter>> {
    Ok(api::get_all_proxy_routers()
        .iter()
        .map(|router| PyProxyRouter(router.clone()))
        .collect())
}
