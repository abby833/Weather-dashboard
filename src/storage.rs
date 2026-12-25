use std::fs;
use std::io::ErrorKind;
use anyhow::Result;

use crate::models::Location;

pub fn load_favorites(path: &str) -> Result<Vec<Location>> {
    let content = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err.into()),
    };

    if content.trim().is_empty() {
        return Ok(Vec::new());
    }

    let favorites: Vec<Location> = serde_json::from_str(&content)?;
    Ok(favorites)
}

pub fn save_favorites(path: &str, favorites: &[Location]) -> Result<()> {
    let json_text = serde_json::to_string_pretty(favorites)?;
    fs::write(path, json_text)?;
    Ok(())
}