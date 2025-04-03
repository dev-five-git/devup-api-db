use crate::py_utils::{convert_to_route_path, get_route_path};
use crate::Model;
use api::add_crud_router;
use api::router::CrudRouter;
use pyo3::prelude::*;
use pyo3::types::PyType;
use std::sync::Arc;

#[pyclass(name = "CrudRouter")]
pub struct PyCrudRouter(Arc<CrudRouter>);

#[pymethods]
impl PyCrudRouter {
    #[new]
    fn new(model: &Bound<'_, PyType>) -> PyResult<Self> {
        let model_name = model.getattr("name")?.extract::<String>()?;
        let path = convert_to_route_path(get_route_path()?.as_str());
        Ok(Self(
            add_crud_router(CrudRouter {
                path,
                name: model_name.clone(),
                model: model_name,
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

    #[getter]
    fn detail_path_param(&self) -> &str {
        // TODO: get from model
        "id"
    }
}

#[pyfunction]
pub fn get_all_crud_routers() -> PyResult<Vec<PyCrudRouter>> {
    Ok(api::get_all_crud_routers()
        .iter()
        .map(|router| PyCrudRouter(router.clone()))
        .collect())
}
