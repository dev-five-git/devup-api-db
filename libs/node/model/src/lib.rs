#![deny(clippy::all)]

#[macro_use]
extern crate napi_derive;

mod model;

#[napi]
pub fn add_model(model: DevupModel) -> i32 {
  a + b
}
