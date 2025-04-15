use api::{add_auth_router, router::AuthRouter};
use pyo3::{prelude::*, types::PyType};
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pyfunction};
use std::sync::Arc;

use crate::py_utils::{convert_to_route_path, get_route_path};

#[gen_stub_pyclass]
#[pyclass(name = "AuthRouter")]
pub struct PyAuthRouter(Arc<AuthRouter>);
#[pymethods]
impl PyAuthRouter {
    #[new]
    fn new(model: &Bound<'_, PyType>) -> PyResult<Self> {
        let model_name = model.getattr("name")?.extract::<String>()?;
        let path = convert_to_route_path(get_route_path()?.as_str());
        Ok(Self(
            add_auth_router(AuthRouter {
                path,
                model: model_name.clone(),
                name: model_name,
            })
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?,
        ))
    }
}

#[pyfunction]
#[gen_stub_pyfunction]
pub fn get_all_auth_routers() -> PyResult<Vec<PyAuthRouter>> {
    Ok(api::get_all_auth_routers()
        .iter()
        .map(|router| PyAuthRouter(router.clone()))
        .collect())
}
