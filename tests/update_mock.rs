//! End-to-end desktop `update` CLI against a mock GitHub releases API.
//!
//! The mock has the same shape as `scripts/mock-update-api.py`: release listing,
//! per-tag lookup, raw exe asset and a zip decoy listed first. Perform tests run
//! a copy of the built binary in a temp directory so self-replace never touches
//! cargo's artifact.

use std::collections::HashMap;
use std::io::Read;
use std::io::Write;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;
use std::process::Output;
use std::sync::Arc;
use std::sync::Mutex;

const OWNER: &str = "testowner";
const REPO: &str = "testrepo";
const EXE_PAYLOAD: &[u8] = b"MOCK-NEW-EXE-CONTENT";
const ZIP_DECOY: &[u8] = b"ZIP-DECOY-NOT-AN-EXE";
const NOT_FOUND: &[u8] = br#"{"message":"Not Found"}"#;

struct ReleaseSpec {
    version: &'static str,
    body: &'static str,
    has_exe: bool,
}

enum Tags {
    Prefixed,
    Bare,
    None,
}

struct MockApi {
    port: u16,
    requests: Arc<Mutex<Vec<String>>>,
}

impl MockApi {
    fn start(releases: &[(&'static str, &'static str)]) -> MockApi {
        Self::serve(&specs(releases), EXE_PAYLOAD, Tags::Prefixed)
    }

    fn start_with(releases: &[(&'static str, &'static str)], asset: &[u8]) -> MockApi {
        Self::serve(&specs(releases), asset, Tags::Prefixed)
    }

    fn start_without_exe(version: &'static str) -> MockApi {
        Self::serve(
            &[ReleaseSpec {
                version,
                body: "no exe asset here",
                has_exe: false,
            }],
            EXE_PAYLOAD,
            Tags::Prefixed,
        )
    }

    fn unreachable() -> MockApi {
        Self::serve(&[], EXE_PAYLOAD, Tags::None)
    }

    fn serve(releases: &[ReleaseSpec], asset: &[u8], tags: Tags) -> MockApi {
        let listener = TcpListener::bind("127.0.0.1:0").expect("binds a free port");
        let port = listener.local_addr().expect("local addr").port();
        let objects: Vec<(String, String)> = releases.iter().map(|release| release_object(port, release)).collect();
        let listing = format!(
            "[{}]",
            objects
                .iter()
                .map(|(_, json)| json.as_str())
                .collect::<Vec<_>>()
                .join(",")
        );
        let mut by_tag: HashMap<String, Vec<u8>> = objects
            .iter()
            .map(|(tag, json)| (tag.clone(), json.clone().into_bytes()))
            .collect();
        if matches!(tags, Tags::Bare) {
            by_tag = by_tag
                .into_iter()
                .map(|(tag, body)| (tag.trim_start_matches('v').to_owned(), body))
                .collect();
        } else if matches!(tags, Tags::None) {
            by_tag.clear();
        }
        let listing_body = listing.into_bytes();
        let asset = asset.to_vec();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&requests);
        let triple = armory_schema_tracker::update::target_triple().unwrap_or("x86_64-pc-windows-msvc");
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let request = read_request(&mut stream);
                recorded.lock().expect("record the request").push(request.clone());
                let target = request
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or_default()
                    .split('?')
                    .next()
                    .unwrap_or_default()
                    .to_owned();
                let tag_prefix = format!("/repos/{OWNER}/{REPO}/releases/tags/");
                let (status, body) = if target == format!("/repos/{OWNER}/{REPO}/releases") {
                    (
                        if objects.is_empty() && matches!(tags, Tags::None) {
                            404
                        } else {
                            200
                        },
                        listing_body.clone(),
                    )
                } else if let Some(tag) = target.strip_prefix(&tag_prefix) {
                    match by_tag.get(tag) {
                        Some(body) => (200, body.clone()),
                        None => (404, NOT_FOUND.to_vec()),
                    }
                } else if target.starts_with("/files/") {
                    if target.ends_with(".zip") {
                        (200, ZIP_DECOY.to_vec())
                    } else if target.ends_with(".exe") || target.contains(triple) {
                        (200, asset.clone())
                    } else {
                        (404, NOT_FOUND.to_vec())
                    }
                } else {
                    (404, NOT_FOUND.to_vec())
                };
                let header = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream
                    .write_all(header.as_bytes())
                    .and_then(|_| stream.write_all(&body));
                let _ = stream.flush();
            }
        });
        MockApi { port, requests }
    }

    fn repo_url(&self) -> String {
        format!("http://127.0.0.1:{}/{OWNER}/{REPO}", self.port)
    }

    fn requests(&self) -> String {
        self.requests.lock().expect("lock").join("\n")
    }
}

fn specs(releases: &[(&'static str, &'static str)]) -> Vec<ReleaseSpec> {
    releases
        .iter()
        .map(|(version, body)| ReleaseSpec {
            version,
            body,
            has_exe: true,
        })
        .collect()
}

fn read_request(stream: &mut std::net::TcpStream) -> String {
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 1024];
    while let Ok(read) = stream.read(&mut chunk) {
        if read == 0 {
            break;
        }
        buffer.extend_from_slice(&chunk[..read]);
        if buffer.windows(4).any(|window| window == b"\r\n\r\n") || buffer.len() > 8192 {
            break;
        }
    }
    String::from_utf8_lossy(&buffer).into_owned()
}

fn release_object(port: u16, release: &ReleaseSpec) -> (String, String) {
    let version = release.version;
    let triple = armory_schema_tracker::update::target_triple().unwrap_or("x86_64-pc-windows-msvc");
    let exe_asset = format!("armory-schema-tracker-v{version}-{triple}.exe");
    let zip_asset = format!("armory-schema-tracker-v{version}-{triple}.zip");
    let tag = format!("v{version}");
    let assets = if release.has_exe {
        format!(
            r#"[{{"id":1,"name":"{zip_asset}","url":"http://127.0.0.1:{port}/files/{zip_asset}"}},{{"id":2,"name":"{exe_asset}","url":"http://127.0.0.1:{port}/files/{exe_asset}"}}]"#
        )
    } else {
        format!(r#"[{{"id":1,"name":"{zip_asset}","url":"http://127.0.0.1:{port}/files/{zip_asset}"}}]"#)
    };
    let json = format!(
        r#"{{"tag_name":"{tag}","name":"{tag}","body":"{}","created_at":"2026-11-20T10:00:00Z","html_url":"http://127.0.0.1/releases","assets":{assets}}}"#,
        release.body
    );
    (tag, json)
}

fn app(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_armory-schema-tracker"))
        .args(args)
        .output()
        .expect("runs armory-schema-tracker")
}

fn combined(output: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr))
}

fn exit_code(output: &Output) -> i32 {
    output.status.code().expect("the process exited normally")
}

fn temp_dir(prefix: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "{prefix}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0)
    ))
}

#[test]
fn check_reports_available_release_with_changelog_and_exits_one() {
    let api = MockApi::start(&[("9.9.9", "## Fixed\\n- mock changelog line")]);
    let output = app(&["update", "--check", "--repo-url", &api.repo_url()]);
    let text = combined(&output);
    assert_eq!(exit_code(&output), 1, "an available update is signalled by exit 1: {text}");
    assert!(
        text.contains(&format!(
            "update available: armory-schema-tracker {} -> 9.9.9",
            armory_schema_tracker::update::current_version()
        )),
        "{text}"
    );
    assert!(text.contains("mock changelog line"), "{text}");
    assert!(text.contains("run `armory-schema-tracker update`"), "{text}");
}

#[test]
fn check_reports_up_to_date_and_rejects_prerelease() {
    let api = MockApi::start(&[("0.0.1", "ancient")]);
    let output = app(&["update", "--check", "--repo-url", &api.repo_url()]);
    let text = combined(&output);
    assert_eq!(exit_code(&output), 0, "up to date is a plain success: {text}");
    assert!(text.contains("is up to date"), "{text}");

    let api = MockApi::start(&[
        ("9.9.9-rc.1", "rc body"),
        ("9.9.8", "stable body"),
        ("9.9.7-rc.2", "old rc"),
    ]);
    let output = app(&["update", "--check", "--repo-url", &api.repo_url()]);
    let text = combined(&output);
    assert_eq!(exit_code(&output), 1, "the stable release must be offered: {text}");
    assert!(text.contains("-> 9.9.8"), "{text}");
    assert!(!text.contains("9.9.9-rc.1"), "the rc is filtered out: {text}");
    assert!(!text.contains("rc body"), "{text}");
}

#[test]
fn check_orders_by_semver_and_ignores_releases_without_exe_asset() {
    let api = MockApi::start(&[("9.9.7", "older"), ("9.9.9", "newest")]);
    let output = app(&["update", "--check", "--repo-url", &api.repo_url()]);
    let text = combined(&output);
    assert_eq!(exit_code(&output), 1, "{text}");
    assert!(text.contains("-> 9.9.9"), "{text}");

    let api = MockApi::serve(
        &[
            ReleaseSpec {
                version: "9.9.9",
                body: "zip only, not installable",
                has_exe: false,
            },
            ReleaseSpec {
                version: "9.9.8",
                body: "real release",
                has_exe: true,
            },
        ],
        EXE_PAYLOAD,
        Tags::Prefixed,
    );
    let output = app(&["update", "--check", "--repo-url", &api.repo_url()]);
    let text = combined(&output);
    assert_eq!(exit_code(&output), 1, "the release with an exe is offered: {text}");
    assert!(text.contains("-> 9.9.8"), "{text}");
    assert!(!text.contains("zip only"), "the asset-less release is filtered out: {text}");

    let api = MockApi::start_without_exe("9.9.9");
    let output = app(&["update", "--check", "--repo-url", &api.repo_url()]);
    let text = combined(&output);
    assert_eq!(exit_code(&output), 0, "no installable release is not an offer: {text}");
    assert!(text.contains("is up to date"), "{text}");
}

#[test]
fn unreachable_repo_reports_trouble_and_exits_two() {
    let api = MockApi::unreachable();
    let output = app(&["update", "--check", "--repo-url", &api.repo_url()]);
    let text = combined(&output);
    assert_eq!(exit_code(&output), 2, "a 404 is trouble, exit 2: {text}");
    assert!(text.contains("cannot read releases"), "{text}");
    assert!(text.contains("--repo-url"), "{text}");
}

#[test]
fn update_replaces_a_temp_copy_with_the_raw_exe_not_the_zip() {
    let stock = std::fs::read(env!("CARGO_BIN_EXE_armory-schema-tracker")).expect("read binary under test");
    let mut asset = stock.clone();
    asset.extend_from_slice(b"-MOCK-RELEASE-ASSET-MARKER");
    let api = MockApi::start_with(&[("9.9.9-rc.1", "rc"), ("9.9.8", "stable")], &asset);

    let dir = temp_dir("armory-update-test");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let exe = dir.join(format!("armory-schema-tracker{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(env!("CARGO_BIN_EXE_armory-schema-tracker"), &exe).expect("copy of binary under test");
    let output = Command::new(&exe)
        .args(["update", "--repo-url", &api.repo_url()])
        .output()
        .expect("runs the copied binary");
    let text = combined(&output);
    let replaced = std::fs::read(&exe).unwrap_or_default();
    let requests = api.requests();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(output.status.success(), "{text}");
    assert!(text.contains("updated to 9.9.8"), "the pinned stable release was installed: {text}");
    assert_eq!(replaced, asset, "the copy must become the served exe");
    assert_ne!(replaced, stock, "the served asset differs from the runner");
    assert_ne!(replaced, ZIP_DECOY, "the zip decoy must never be installed");
    assert!(requests.contains(".exe"), "the updater requested the exe asset:\n{requests}");
    assert!(!requests.contains(".zip"), "the updater must not request the zip asset:\n{requests}");
    assert_eq!(
        std::fs::read(env!("CARGO_BIN_EXE_armory-schema-tracker")).unwrap_or_default(),
        stock,
        "cargo's artifact stays untouched"
    );
}

#[test]
fn update_falls_back_to_bare_tags_and_refuses_prerelease_listing() {
    let api = MockApi::serve(&specs(&[("9.9.9-rc.1", "rc"), ("9.9.8", "stable")]), EXE_PAYLOAD, Tags::Bare);
    let dir = temp_dir("armory-update-bare-tags");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let exe = dir.join(format!("armory-schema-tracker{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(env!("CARGO_BIN_EXE_armory-schema-tracker"), &exe).expect("copy of binary under test");
    let output = Command::new(&exe)
        .args(["update", "--repo-url", &api.repo_url()])
        .output()
        .expect("runs the copied binary");
    let text = combined(&output);
    let replaced = std::fs::read(&exe).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(output.status.success(), "the bare tag installs the stable release: {text}");
    assert!(text.contains("updated to 9.9.8"), "{text}");
    assert_eq!(replaced, EXE_PAYLOAD, "the served asset landed in place");

    let api = MockApi::serve(&specs(&[("9.9.9-rc.1", "rc"), ("9.9.8", "stable")]), EXE_PAYLOAD, Tags::None);
    let dir = temp_dir("armory-update-refuse-rc");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let exe = dir.join(format!("armory-schema-tracker{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(env!("CARGO_BIN_EXE_armory-schema-tracker"), &exe).expect("copy of binary under test");
    let stock = std::fs::read(env!("CARGO_BIN_EXE_armory-schema-tracker")).expect("read binary under test");
    let output = Command::new(&exe)
        .args(["update", "--repo-url", &api.repo_url()])
        .output()
        .expect("runs the copied binary");
    let text = combined(&output);
    let replaced = std::fs::read(&exe).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(exit_code(&output), 2, "a prerelease-only listing is trouble, exit 2: {text}");
    assert!(text.contains("update failed"), "{text}");
    assert!(!text.contains("updated to"), "nothing was installed: {text}");
    assert_eq!(replaced, stock, "the refused install leaves the binary alone");
}

#[test]
fn github_token_never_travels_to_a_custom_repo_url() {
    let api = MockApi::start(&[("9.9.9", "fresh")]);
    let output = Command::new(env!("CARGO_BIN_EXE_armory-schema-tracker"))
        .args(["update", "--check", "--repo-url", &api.repo_url()])
        .env("GITHUB_TOKEN", "super-secret-token")
        .output()
        .expect("runs app");
    let text = combined(&output);
    assert_eq!(exit_code(&output), 1, "the check works with the token set: {text}");
    let requests = api.requests();
    assert!(!requests.contains("super-secret-token"), "the token leaked to a custom api host:\n{requests}");
}

#[test]
fn cargo_managed_binary_refuses_without_force() {
    let root = temp_dir("armory-cargo-home");
    let bin = root.join("bin");
    std::fs::create_dir_all(&bin).expect("temp cargo home/bin");
    let exe = bin.join(format!("armory-schema-tracker{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(env!("CARGO_BIN_EXE_armory-schema-tracker"), &exe).expect("copy of binary under test");
    let stock = std::fs::read(env!("CARGO_BIN_EXE_armory-schema-tracker")).expect("read binary under test");
    let api = MockApi::start_with(&[("9.9.9", "fresh")], EXE_PAYLOAD);

    let run = |args: &[&str]| {
        Command::new(&exe)
            .args(args)
            .env("CARGO_HOME", &root)
            .env("HOME", &root)
            .env("USERPROFILE", &root)
            .output()
            .expect("runs the copied binary")
    };

    let refused = run(&["update", "--repo-url", &api.repo_url()]);
    let text = combined(&refused);
    assert_eq!(exit_code(&refused), 2, "a refusal is trouble, exit 2: {text}");
    assert!(text.contains("refusing to replace"), "{text}");
    assert!(text.contains("cargo install --git"), "{text}");
    assert_eq!(std::fs::read(&exe).unwrap_or_default(), stock, "refusal leaves binary alone");

    let forced = run(&["update", "--force", "--repo-url", &api.repo_url()]);
    let text = combined(&forced);
    assert!(forced.status.success(), "--force performs the update: {text}");
    assert!(text.contains("updated to 9.9.9"), "{text}");
    assert_eq!(std::fs::read(&exe).unwrap_or_default(), EXE_PAYLOAD);
    let _ = std::fs::remove_dir_all(&root);
}
