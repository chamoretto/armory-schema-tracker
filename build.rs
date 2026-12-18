use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn collect(dir: &Path, prefix: &str, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        out.push((format!("{prefix}/{name}"), path));
    }
}

fn main() {
    println!("cargo:rerun-if-changed=assets/items");
    println!("cargo:rerun-if-changed=assets/weapons");
    println!("cargo:rerun-if-changed=assets/salvage");
    println!("cargo:rerun-if-changed=assets/patterns");
    println!("cargo:rerun-if-changed=build.rs");
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for (dir, prefix) in [
        ("items", "items"),
        ("weapons", "weapons"),
        ("salvage", "salvage"),
        ("patterns", "patterns"),
    ] {
        collect(&manifest.join("assets").join(dir), prefix, &mut files);
    }
    let mut code = String::new();
    code.push_str("pub fn get(path: &str) -> Option<&'static [u8]> {\n    match path {\n");
    for (key, path) in &files {
        let escaped = path.to_string_lossy().replace('\\', "\\\\");
        code.push_str(&format!(
            "        \"{key}\" => Some(include_bytes!(\"{escaped}\")),\n"
        ));
    }
    code.push_str("        _ => None,\n    }\n}\n\n");
    code.push_str(
        "pub fn list(prefix: &str) -> Vec<&'static str> {\n    let paths: &[&'static str] = &[\n",
    );
    for (key, _) in &files {
        code.push_str(&format!("        \"{key}\",\n"));
    }
    code.push_str(
        "    ];\n    paths.iter().copied().filter(|path| path.starts_with(prefix)).collect()\n}\n",
    );
    fs::write(out_dir.join("embedded_assets.rs"), code).expect("write embedded asset table");
}
