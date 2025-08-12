use devup_node_struct::model::JsDevupModel;
use model::model::add_model;
use napi_derive::napi;

#[napi(ts_args_type = "model: DevupModel")]
pub fn create_model(model: JsDevupModel) -> napi::Result<()> {
  add_model(model.into()).map_err(|e| napi::Error::new(napi::Status::GenericFailure, e))?;
  Ok(())
}
