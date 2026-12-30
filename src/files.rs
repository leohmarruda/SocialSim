//! Reading the JSON files the program takes in.

use serde::de::DeserializeOwned;
use std::path::Path;

/// The file's contents, or what was wrong with it, naming the file.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}
