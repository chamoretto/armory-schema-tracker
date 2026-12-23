use std::collections::BTreeSet;
#[cfg(not(target_family = "wasm"))]
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::Item;
use super::unlock::{is_multi_tier, unlock_key};
use crate::i18n::Locale;

pub const STATE_EXPORT_FILE_NAME: &str = "armory-schema-tracker-state.json";
pub const STATE_IMPORT_MAX_BYTES: u64 = 2 * 1024 * 1024;

pub fn state_import_size_error(size: u64) -> Option<String> {
    (size > STATE_IMPORT_MAX_BYTES)
        .then(|| format!("file is too large (limit {} MB)", STATE_IMPORT_MAX_BYTES / (1024 * 1024)))
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackerState {
    #[serde(default)]
    pub unlocked: BTreeSet<String>,
    /// Items the player is currently hunting ("tracked for search"), in the
    /// order they were added.
    #[serde(default)]
    pub tracked: Vec<String>,
    #[serde(default)]
    pub language: Locale,
    #[serde(default)]
    pub no_update: bool,
}

#[derive(Serialize)]
struct PortableState<'a> {
    unlocked: &'a BTreeSet<String>,
    tracked: &'a [String],
    language: Locale,
}

/// Exports portable progress/tracked/language state (update preferences stay local).
pub fn export_state_json(state: &TrackerState) -> Result<String, String> {
    serde_json::to_string_pretty(&PortableState {
        unlocked: &state.unlocked,
        tracked: &state.tracked,
        language: state.language,
    })
    .map_err(|error| format!("could not encode state: {error}"))
}

/// Parses an exported/state-file JSON blob and keeps only entries known to the catalogue.
pub fn decode_state_json(json: &str, items: &[Item]) -> Result<TrackerState, String> {
    let value: serde_json::Value = serde_json::from_str(json).map_err(|error| format!("not valid JSON: {error}"))?;
    let Some(object) = value.as_object() else {
        return Err("state file must be a JSON object".to_owned());
    };
    let Some(unlocked_value) = object.get("unlocked") else {
        return Err("file does not contain unlocked tracker state".to_owned());
    };
    if !unlocked_value.is_array() {
        return Err("state unlocked field must be an array".to_owned());
    }
    let mut state: TrackerState =
        serde_json::from_value(value).map_err(|error| format!("invalid state data: {error}"))?;
    let mut unlocked = BTreeSet::new();
    for item in items {
        if item.default || item.unique_weapon {
            continue;
        }
        let id = item.id.as_str();
        if is_multi_tier(item) {
            let all_tiers = state.unlocked.contains(id);
            for tier in &item.schema_tiers {
                let tier = tier.as_str();
                let key = unlock_key(id, tier);
                if all_tiers || state.unlocked.contains(&key) {
                    unlocked.insert(key);
                }
            }
        } else if state.unlocked.contains(id) {
            unlocked.insert(id.to_owned());
        }
    }
    state.unlocked = unlocked;
    let mut seen = BTreeSet::new();
    state
        .tracked
        .retain(|id| items.iter().any(|item| item.id.as_str() == id && !item.unique_weapon) && seen.insert(id.clone()));
    state.no_update = false;
    Ok(state)
}

/// Adds an item to the tracked-for-search list, or removes it if already there.
/// Returns true when the item is tracked after the call.
pub fn toggle_tracked(tracked: &mut Vec<String>, id: &str) -> bool {
    if let Some(position) = tracked.iter().position(|tracked_id| tracked_id == id) {
        tracked.remove(position);
        false
    } else {
        tracked.push(id.to_string());
        true
    }
}

#[cfg(not(target_family = "wasm"))]
fn backup_path(path: &Path) -> PathBuf {
    let mut backup = path.as_os_str().to_owned();
    backup.push(".bak");
    PathBuf::from(backup)
}

#[cfg(not(target_family = "wasm"))]
pub fn load_state(path: &Path) -> TrackerState {
    let Ok(bytes) = fs::read(path) else {
        return TrackerState::default();
    };
    match serde_json::from_slice(&bytes) {
        Ok(state) => state,
        Err(_) => {
            let _ = fs::rename(path, backup_path(path));
            TrackerState::default()
        },
    }
}

#[cfg(target_family = "wasm")]
pub fn load_state(_path: &Path) -> TrackerState {
    let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten()) else {
        return TrackerState::default();
    };
    let Ok(Some(text)) = storage.get_item(STATE_STORAGE_KEY) else {
        return TrackerState::default();
    };
    match serde_json::from_str(&text) {
        Ok(state) => state,
        Err(_) => {
            let _ = storage.set_item(STATE_STORAGE_BACKUP_KEY, &text);
            TrackerState::default()
        },
    }
}

#[cfg(target_family = "wasm")]
const STATE_STORAGE_KEY: &str = "armory-schema-tracker-state";
#[cfg(target_family = "wasm")]
const STATE_STORAGE_BACKUP_KEY: &str = "armory-schema-tracker-state.bak";

#[cfg(not(target_family = "wasm"))]
pub fn write_file_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;

    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let mut file = fs::File::create(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    if let Err(error) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(error);
    }
    Ok(())
}

#[cfg(not(target_family = "wasm"))]
pub fn save_state(path: &Path, state: &TrackerState) -> io::Result<()> {
    let bytes = serde_json::to_vec_pretty(state).map_err(io::Error::other)?;
    write_file_atomic(path, &bytes)
}

#[cfg(target_family = "wasm")]
pub fn save_state(_path: &Path, state: &TrackerState) -> io::Result<()> {
    let text = serde_json::to_string(state).map_err(io::Error::other)?;
    let storage = web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .ok_or_else(|| io::Error::other("localStorage unavailable"))?;
    storage
        .set_item(STATE_STORAGE_KEY, &text)
        .map_err(|_| io::Error::other("failed to save state to localStorage"))
}

/// State location can be overridden for tests and screenshot runs.
pub fn state_path() -> PathBuf {
    if let Ok(path) = std::env::var("ARMORY_TRACKER_STATE") {
        return PathBuf::from(path);
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("armory-schema-tracker").join("state.json");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("armory-schema-tracker")
            .join("state.json");
    }
    PathBuf::from("armory-schema-state.json")
}

/// Images are loaded from disk so the binary stays small; locate them next to
/// the repo, the executable, or an explicit override.
#[cfg(target_family = "wasm")]
pub fn asset_root() -> PathBuf {
    PathBuf::from("assets")
}

#[cfg(not(target_family = "wasm"))]
pub fn asset_root() -> PathBuf {
    if let Ok(path) = std::env::var("ARMORY_TRACKER_ASSETS") {
        return PathBuf::from(path);
    }
    if let Ok(cwd) = std::env::current_dir()
        && cwd.join("assets").join("items").is_dir()
    {
        return cwd.join("assets");
    }
    let manifest_assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if manifest_assets.join("items").is_dir() {
        return manifest_assets;
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
        && dir.join("assets").join("items").is_dir()
    {
        return dir.join("assets");
    }
    PathBuf::from("assets")
}
