use glob::glob;
use std::error::Error;

/// Collect all files
pub fn collect_files(dir: &str, extension: &str) -> Result<Vec<String>, Box<dyn Error>> {
    Ok(glob(&format!("{}/**/*.{}", dir, extension))?
        .map(|path| path.unwrap().to_str().unwrap().to_string())
        .collect())
}
