use pathdiff::diff_paths;
use pyo3::prelude::*;

pub fn get_route_path() -> PyResult<String> {
    Python::with_gil(|py| {
        let sys = py.import("sys")?;
        let frame = sys.getattr("_getframe")?.call0()?;
        let globals = frame.getattr("f_globals")?;
        let file_path = globals.get_item("__file__")?;
        Ok(diff_paths(file_path.to_string(), &get_cwd()?)
            .unwrap()
            .to_string_lossy()
            .into_owned())
    })
}

use once_cell::sync::Lazy;
use std::sync::Mutex;

static CWD: Lazy<Mutex<Option<String>>> = Lazy::new(|| Mutex::new(None));

pub fn get_cwd() -> PyResult<String> {
    let mut cwd_lock = CWD.lock().unwrap();

    if let Some(cwd) = cwd_lock.clone() {
        return Ok(cwd);
    }

    let cwd = Python::with_gil(|py| {
        let os = py.import("os")?;
        let cwd = os.getattr("getcwd")?.call0()?;
        Ok::<String, pyo3::PyErr>(cwd.to_string())
    })?;

    *cwd_lock = Some(cwd.clone());
    Ok(cwd)
}

pub fn convert_to_route_path(path: &str) -> String {
    let mut result = path.replace("\\", "/");

    if result.starts_with("./") {
        result = result[2..].to_string();
    }
    if result.starts_with(".\\") {
        result = result[2..].to_string();
    }

    if result.starts_with("/") {
        result = result[1..].to_string();
    }

    if result.starts_with("\\") {
        result = result[1..].to_string();
    }
    if result.starts_with("routes") {
        result = result[6..].to_string();
    }

    while let Some(start) = result.find("/(") {
        if let Some(end) = result[start..].find(")") {
            result = format!("{}{}", &result[..start], &result[start + end + 1..]);
        } else {
            break;
        }
    }

    if result.ends_with(".py") {
        result = result[..result.len() - 3].to_string();
    }

    if result.ends_with("__init__") {
        result = result[..result.len() - 8].to_string();
    }

    if !result.starts_with("/") {
        result = format!("/{}", result);
    }

    if result.len() > 1 && result.ends_with("/") {
        result = result[..result.len() - 1].to_string();
    }

    result = result.replace("_", "-");

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_convert_to_route_path() {
        assert_eq!(convert_to_route_path("routes/crud.py"), "/crud");
        assert_eq!(convert_to_route_path("/routes/a/crud.py"), "/a/crud");
        assert_eq!(convert_to_route_path("\\routes/a/crud.py"), "/a/crud");
        assert_eq!(convert_to_route_path("./routes/a/crud.py"), "/a/crud");
        assert_eq!(convert_to_route_path(".\\routes/a/crud.py"), "/a/crud");
        assert_eq!(convert_to_route_path("routes\\crud.py"), "/crud");
        assert_eq!(convert_to_route_path("routes/a/b/c/crud.py"), "/a/b/c/crud");
        assert_eq!(
            convert_to_route_path("routes\\a\\b\\c\\crud.py"),
            "/a/b/c/crud"
        );
        assert_eq!(convert_to_route_path("routes/a/(b)/c/crud.py"), "/a/c/crud");
        assert_eq!(convert_to_route_path("routes/a/(b)/(c)/crud.py"), "/a/crud");

        assert_eq!(convert_to_route_path("routes/a/(b)/(c)/__init__.py"), "/a");
        assert_eq!(
            convert_to_route_path("routes/(singleton)/global_info.py"),
            "/global-info"
        );
        assert_eq!(
            convert_to_route_path("routes\\(singleton)\\global_info.py"),
            "/global-info"
        );

        assert_eq!(convert_to_route_path("routes/__init__.py"), "/");

        assert_eq!(
            convert_to_route_path("routes/a_b/(b)/(c)/c_d.py"),
            "/a-b/c-d"
        );
    }
}
