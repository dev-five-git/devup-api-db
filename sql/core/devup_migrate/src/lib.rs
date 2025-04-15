pub mod revision;
use std::error::Error;

use model::DevupModel;
use revision::DevupSqlRevision;
pub fn create_revision(revision: Vec<DevupModel>) -> Result<(), Box<dyn Error>> {
    Ok(())
}

/// Apply a revision
pub fn apply_revision(revision: DevupSqlRevision) -> Result<(), Box<dyn Error>> {
    Ok(())
}
