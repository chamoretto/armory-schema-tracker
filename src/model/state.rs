use crate::i18n::Locale;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
#[cfg(not(target_family = "wasm"))]
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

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
pub fn save_state(path: &Path, state: &TrackerState) -> io::Result<()> {
    use std::io::Write;

    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let bytes = serde_json::to_vec_pretty(state).map_err(io::Error::other)?;
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let mut file = fs::File::create(&tmp)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    if let Err(error) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(error);
    }
    Ok(())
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
