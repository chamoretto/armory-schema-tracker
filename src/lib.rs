pub mod app;
pub mod assets;
pub mod i18n;
pub mod model;
pub mod ui;
#[cfg(not(target_family = "wasm"))]
pub mod update;
#[cfg(target_family = "wasm")]
pub mod web;

pub const REPO_URL: &str = "https://github.com/chamoretto/armory-schema-tracker";
