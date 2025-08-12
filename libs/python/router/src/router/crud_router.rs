use crate::py_utils::{convert_to_route_path, get_route_path};
use api::{add_crud_router, get_model, router::CrudRouter};
use pyo3::{prelude::*, types::PyType};
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pyfunction};
use std::sync::Arc;

#[gen_stub_pyclass]
#[pyclass(name = "CrudRouter")]
pub struct PyCrudRouter(Arc<CrudRouter>);

#[pymethods]
impl PyCrudRouter {
    #[new]
    fn new(model: &Bound<'_, PyType>) -> PyResult<Self> {
        let model_name = model.getattr("name")?.extract::<String>()?;
        let path = convert_to_route_path(get_route_path()?.as_str());
        let model =
            get_model(&model_name).ok_or(PyErr::new::<pyo3::exceptions::PyValueError, _>(
                format!("Model {} not found", model_name),
            ))?;
        Ok(Self(
            add_crud_router(CrudRouter {
                path,
                name: model_name.clone(),
                model,
                default_query: todo!(),
                get_default_query: todo!(),
                list_default_query: todo!(),
                one_default_query: todo!(),
                create_default_query: todo!(),
                update_default_query: todo!(),
                put_default_query: todo!(),
                patch_default_query: todo!(),
                delete_default_query: todo!(),
                tags: todo!(),
                response_scope: todo!(),
                get_response_scope: todo!(),
                list_response_scope: todo!(),
                one_response_scope: todo!(),
                create_response_scope: todo!(),
                update_response_scope: todo!(),
                put_response_scope: todo!(),
                patch_response_scope: todo!(),
                delete_response_scope: todo!(),
                auth: todo!(),
                get_auth: todo!(),
                list_auth: todo!(),
                one_auth: todo!(),
                create_auth: todo!(),
                update_auth: todo!(),
                put_auth: todo!(),
                patch_auth: todo!(),
                delete_auth: todo!(),
                get_route: todo!(),
                list_route: todo!(),
                one_route: todo!(),
                create_route: todo!(),
                update_route: todo!(),
                put_route: todo!(),
                patch_route: todo!(),
                delete_route: todo!(),
                response_omit: todo!(),
                get_response_omit: todo!(),
                list_response_omit: todo!(),
                one_response_omit: todo!(),
                create_response_omit: todo!(),
                update_response_omit: todo!(),
                put_response_omit: todo!(),
                patch_response_omit: todo!(),
                delete_response_omit: todo!(),
                response_pick: todo!(),
                get_response_pick: todo!(),
                list_response_pick: todo!(),
                one_response_pick: todo!(),
                create_response_pick: todo!(),
                update_response_pick: todo!(),
                put_response_pick: todo!(),
                patch_response_pick: todo!(),
                delete_response_pick: todo!(),
                update_omit: todo!(),
                put_omit: todo!(),
                patch_omit: todo!(),
                update_pick: todo!(),
                put_pick: todo!(),
                patch_pick: todo!(),
                size: todo!(),
                list_comment: todo!(),
                one_comment: todo!(),
                create_comment: todo!(),
                put_comment: todo!(),
                patch_comment: todo!(),
                delete_comment: todo!(),
                list_sort: todo!(),
                deny_sort_fields: todo!(),
                deny_query_fields: todo!(),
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
        &self.0.model.name
    }

    #[getter]
    fn detail_path_param(&self) -> &str {
        // TODO: get from model
        "id"
    }
}

#[pyfunction]
#[gen_stub_pyfunction]
pub fn get_all_crud_routers() -> PyResult<Vec<PyCrudRouter>> {
    Ok(api::get_all_crud_routers()
        .iter()
        .map(|router| PyCrudRouter(router.clone()))
        .collect())
}
