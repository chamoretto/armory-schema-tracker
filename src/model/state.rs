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
pub fn load_state(path: &Path) -> TrackerState {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

#[cfg(target_family = "wasm")]
pub fn load_state(_path: &Path) -> TrackerState {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(STATE_STORAGE_KEY).ok().flatten())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[cfg(target_family = "wasm")]
const STATE_STORAGE_KEY: &str = "marathon-schema-tracker-state";

#[cfg(not(target_family = "wasm"))]
pub fn save_state(path: &Path, state: &TrackerState) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let bytes = serde_json::to_vec_pretty(state).map_err(io::Error::other)?;
    fs::write(path, bytes)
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
    if let Ok(path) = std::env::var("MARATHON_TRACKER_STATE") {
        return PathBuf::from(path);
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata)
            .join("marathon-schema-tracker")
            .join("state.json");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("marathon-schema-tracker")
            .join("state.json");
    }
    PathBuf::from("marathon-schema-state.json")
}

/// Images are loaded from disk so the binary stays small; locate them next to
/// the repo, the executable, or an explicit override.
#[cfg(target_family = "wasm")]
pub fn asset_root() -> PathBuf {
    PathBuf::from("assets")
}

#[cfg(not(target_family = "wasm"))]
pub fn asset_root() -> PathBuf {
    if let Ok(path) = std::env::var("MARATHON_TRACKER_ASSETS") {
        return PathBuf::from(path);
    }
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("assets").join("items").is_dir() {
            return cwd.join("assets");
        }
    }
    let manifest_assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if manifest_assets.join("items").is_dir() {
        return manifest_assets;
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let next_to_exe = dir.join("assets");
            if next_to_exe.join("items").is_dir() {
                return next_to_exe;
            }
        }
    }
    PathBuf::from("assets")
}
