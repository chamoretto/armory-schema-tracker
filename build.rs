use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn collect(dir: &Path, prefix: &str, out: &mut Vec<(String, PathBuf)>) {
    let entries =
        fs::read_dir(dir).unwrap_or_else(|error| panic!("failed to read asset directory {}: {error}", dir.display()));
    let mut entries: Vec<_> = entries
        .map(|entry| entry.unwrap_or_else(|error| panic!("failed to read entry in {}: {error}", dir.display())))
        .collect();
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            println!("cargo:warning=skipping asset subdirectory {}", path.display());
            continue;
        }
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            println!("cargo:warning=skipping non-UTF-8 asset file {}", path.display());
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
    println!("cargo:rerun-if-changed=assets/arrows");
    println!("cargo:rerun-if-changed=assets/icons");
    println!("cargo:rerun-if-changed=build.rs");
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for (dir, prefix) in [
        ("items", "items"),
        ("weapons", "weapons"),
        ("salvage", "salvage"),
        ("patterns", "patterns"),
        ("arrows", "arrows"),
        ("icons", "icons"),
    ] {
        collect(&manifest.join("assets").join(dir), prefix, &mut files);
    }
    let mut code = String::new();
    code.push_str("pub fn get(path: &str) -> Option<&'static [u8]> {\n    match path {\n");
    for (key, path) in &files {
        let escaped = path.to_string_lossy().replace('\\', "\\\\");
        code.push_str(&format!("        \"{key}\" => Some(include_bytes!(\"{escaped}\")),\n"));
    }
    code.push_str("        _ => None,\n    }\n}\n\n");
    code.push_str("pub fn list(prefix: &str) -> Vec<&'static str> {\n    let paths: &[&'static str] = &[\n");
    for (key, _) in &files {
        code.push_str(&format!("        \"{key}\",\n"));
    }
    code.push_str("    ];\n    paths.iter().copied().filter(|path| path.starts_with(prefix)).collect()\n}\n");
    fs::write(out_dir.join("embedded_assets.rs"), code).expect("write embedded asset table");
    embed_windows_icon(&manifest);
}

#[cfg(target_os = "windows")]
fn find_rc() -> Option<PathBuf> {
    if let Ok(output) = std::process::Command::new("where").arg("rc.exe").output()
        && output.status.success()
        && let Ok(text) = std::str::from_utf8(&output.stdout)
        && let Some(line) = text.lines().next()
    {
        let path = PathBuf::from(line.trim());
        if path.is_file() {
            return Some(path);
        }
    }
    let kits = PathBuf::from(std::env::var("ProgramFiles(x86)").ok()?)
        .join("Windows Kits")
        .join("10")
        .join("bin");
    let mut versions: Vec<_> = fs::read_dir(kits).ok()?.filter_map(Result::ok).collect();
    versions.sort_by_key(|entry| entry.file_name());
    for version in versions.into_iter().rev() {
        for arch in ["x64", "x86", "arm64"] {
            let candidate = version.path().join(arch).join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn embed_windows_icon(manifest: &Path) {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=assets/icons/app-icon.ico");
    let Some(rc) = find_rc() else {
        println!("cargo:warning=rc.exe not found; building without embedded Windows icon");
        return;
    };
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let icon = manifest.join("assets").join("icons").join("app-icon.ico");
    let rc_file = out_dir.join("app-icon.rc");
    let res_file = out_dir.join("app-icon.res");
    let icon_arg = icon.to_string_lossy().replace('\\', "/");
    fs::write(&rc_file, format!("1 ICON \"{icon_arg}\"\n")).expect("write rc file");
    let status = std::process::Command::new(&rc)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res_file)
        .arg(&rc_file)
        .status();
    match status {
        Ok(status) if status.success() => {
            println!("cargo:rustc-link-arg={}", res_file.display());
        },
        Ok(status) => println!("cargo:warning=rc.exe failed with {status}"),
        Err(error) => println!("cargo:warning=failed to run rc.exe: {error}"),
    }
}

#[cfg(not(target_os = "windows"))]
fn embed_windows_icon(_manifest: &Path) {}
