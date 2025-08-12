use api_option::DtoType;
use model::field::options::{DevupModelColumnDtoOption, DevupModelColumnDtoOptionType};
use napi::bindgen_prelude::Either3;
use napi_derive::napi;

#[derive(Debug)]
#[napi(js_name = "DtoType")]
pub enum JsDtoType {
    One,
    List,
    Create,
    Update,
    Patch,
    Delete,
}

impl From<JsDtoType> for DtoType {
    fn from(value: JsDtoType) -> Self {
        match value {
            JsDtoType::One => DtoType::One,
            JsDtoType::List => DtoType::List,
            JsDtoType::Create => DtoType::Create,
            JsDtoType::Update => DtoType::Update,
            JsDtoType::Patch => DtoType::Patch,
            JsDtoType::Delete => DtoType::Delete,
        }
    }
}

#[derive(Debug)]
#[napi(object, js_name = "DevupModelColumnDtoOption")]
pub struct JsDevupModelColumnDtoOption {
    pub pick: Option<Either3<bool, Vec<JsDtoType>, JsDtoType>>,
    pub omit: Option<Either3<bool, Vec<JsDtoType>, JsDtoType>>,
}

impl From<JsDevupModelColumnDtoOption> for DevupModelColumnDtoOption {
    fn from(value: JsDevupModelColumnDtoOption) -> Self {
        DevupModelColumnDtoOption {
            pick: value
                .pick
                .and_then(|e| match e {
                    Either3::A(bool) => {
                        if bool {
                            Some(DevupModelColumnDtoOptionType::All)
                        } else {
                            None
                        }
                    }
                    Either3::B(vec) => Some(DevupModelColumnDtoOptionType::Each(
                        vec.into_iter().map(|e| e.into()).collect(),
                    )),
                    Either3::C(dto_type) => {
                        Some(DevupModelColumnDtoOptionType::Each(vec![dto_type.into()]))
                    }
                }),
            omit: value
                .omit
                .and_then(|e| match e {
                    Either3::A(bool) => {
                        if bool {
                            Some(DevupModelColumnDtoOptionType::All)
                        } else {
                            None
                        }
                    }
                    Either3::B(vec) => Some(DevupModelColumnDtoOptionType::Each(
                        vec.into_iter().map(|e| e.into()).collect(),
                    )),
                    Either3::C(dto_type) => {
                        Some(DevupModelColumnDtoOptionType::Each(vec![dto_type.into()]))
                    }
                }),
        }
    }
}
