use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// What the client remembers between one use and the next.
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub name: String,
    pub server: String,
    pub language: String,
    pub volume: f64,
    /// The volume of the voice of each person, by name, because the id changes on every entry.
    pub voices: BTreeMap<String, f64>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            name: String::new(),
            // Whoever builds the client for friends can leave the address of the server in it.
            server: option_env!("SASCO_SERVER").unwrap_or_default().to_string(),
            language: String::new(),
            volume: 1.0,
            voices: BTreeMap::new(),
        }
    }
}

fn file() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("Sasco").join("client.json"))
}

pub fn load() -> Settings {
    file()
        .and_then(|file| std::fs::read_to_string(file).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save(settings: &Settings) {
    let (Some(file), Ok(text)) = (file(), serde_json::to_string_pretty(settings)) else { return };
    let _ = std::fs::create_dir_all(file.parent().unwrap());
    let _ = std::fs::write(file, text);
}
