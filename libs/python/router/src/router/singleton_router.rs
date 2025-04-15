use api::{add_singleton_router, router::SingletonRouter};
use pyo3::{prelude::*, types::PyType};
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pyfunction};
use std::sync::Arc;

use crate::py_utils::{convert_to_route_path, get_route_path};

#[gen_stub_pyclass]
#[pyclass(name = "SingletonRouter")]
pub struct PySingletonRouter(Arc<SingletonRouter>);
#[pymethods]
impl PySingletonRouter {
    #[new]
    fn new(model: &Bound<'_, PyType>) -> PyResult<Self> {
        let model_name = model.getattr("name")?.extract::<String>()?;
        let path = convert_to_route_path(get_route_path()?.as_str());
        Ok(Self(
            add_singleton_router(SingletonRouter {
                path,
                name: model_name.clone(),
                model: model_name.clone(),
                default: Default::default(),
                route: Default::default(),
                auth: Default::default(),
            })
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?,
        ))
    }

    #[getter]
    fn path(&self) -> &str {
        &self.0.path
    }

    #[getter]
    fn name(&self) -> &str {
        &self.0.name
    }

    #[getter]
    fn model(&self) -> &str {
        &self.0.model
    }
}

#[pyfunction]
#[gen_stub_pyfunction]
pub fn get_all_singleton_routers() -> PyResult<Vec<PySingletonRouter>> {
    Ok(api::get_all_singleton_routers()
        .iter()
        .map(|router| PySingletonRouter(router.clone()))
        .collect())
}
