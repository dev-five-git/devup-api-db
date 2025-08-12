pub mod field;
pub mod model;
pub mod utils;

pub use field::column::DevupModelColumn;
pub use field::relation::DevupModelRelation;

use shared_memory::*;
use std::process;

#[derive(Debug, Copy, Clone)]
pub enum ObjectFieldNameType {
    SnakeCase,
    CamelCase,
}

// current timestamp

fn get_shmem_ptr() -> Result<Shmem, ShmemError> {
    let pid = process::id();

    let mut shmem = match ShmemConf::new()
        .size(4096)
        .os_id(format!("devup_model_{pid}"))
        .create()
    {
        Ok(m) => m,
        Err(ShmemError::MappingIdExists | ShmemError::LinkExists) => ShmemConf::new()
            .os_id(format!("devup_model_{pid}"))
            .open()?,
        Err(e) => {
            eprintln!("Unable to create or open shmem file devup_model: {e}");
            return Err(e);
        }
    };
    shmem.set_owner(false);
    Ok(shmem)
}
