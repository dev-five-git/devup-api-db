pub mod generate;
pub mod generate_revision_sql;
pub mod revision;
use std::error::Error;

use revision::DevupSqlRevision;

/// read
pub async fn get_all_revisions(
    path: Option<&str>,
) -> Result<Vec<DevupSqlRevision>, Box<dyn Error>> {
    let path = path.unwrap_or("revisions");
    if !tokio::fs::try_exists(path).await? {
        return Ok(Vec::new());
    }
    let mut files = tokio::fs::read_dir(path).await?;
    let mut revisions = Vec::new();

    while let Some(file) = files.next_entry().await? {
        let path: std::path::PathBuf = file.path();
        let content = tokio::fs::read_to_string(path).await?;
        let revision = serde_json::from_str::<DevupSqlRevision>(&content)?;
        revisions.push(revision);
    }

    Ok(revisions)
}
