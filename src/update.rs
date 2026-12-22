//! Desktop self-update: release checks, in-place replacement, and the `update` CLI.
//!
//! Releases publish a raw `armory-schema-tracker-<tag>-<target>.exe` asset for
//! `self_update` plus the user-facing zip. The asset matcher picks the raw exe,
//! never the zip, and `self_update` replaces the running executable in place.

use std::fmt::Display;
use std::path::Path;
use std::path::PathBuf;
use std::str::FromStr;
use std::time::Duration;

/// The release asset name pattern used by `.github/workflows/release.yml`.
pub fn update_asset_name_matches(name: &str, triple: &str) -> bool {
    name.contains(triple) && name.ends_with(".exe")
}

fn release_has_update_asset(release: &self_update::Release, triple: &str) -> bool {
    release
        .assets()
        .iter()
        .any(|asset| update_asset_name_matches(asset.name(), triple))
}

/// A github repository addressed by owner and name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepoRef {
    pub author: String,
    pub repo: String,
    pub api_base: Option<String>,
}

impl RepoRef {
    pub fn default_repo() -> Self {
        let url = env!("CARGO_PKG_REPOSITORY");
        Self::from_str(url).unwrap_or_else(|_| Self {
            author: "chamoretto".to_owned(),
            repo: "armory-schema-tracker".to_owned(),
            api_base: None,
        })
    }

    pub fn api_base(&self) -> String {
        self.api_base
            .clone()
            .unwrap_or_else(|| "https://api.github.com".to_owned())
    }

    pub fn url(&self) -> String {
        match &self.api_base {
            None => format!("https://github.com/{}/{}", self.author, self.repo),
            Some(base) => format!("{base}/{}/{}", self.author, self.repo),
        }
    }

    pub fn clone_url(&self) -> String {
        match &self.api_base {
            None => format!("https://github.com/{}/{}.git", self.author, self.repo),
            Some(base) => format!("{}/{}/{}.git", origin_of(base), self.author, self.repo),
        }
    }
}

fn origin_of(api_base: &str) -> String {
    match api_base.split_once("://") {
        Some((scheme, rest)) => format!("{scheme}://{}", rest.split('/').next().unwrap_or_default()),
        None => api_base.split('/').next().unwrap_or_default().to_owned(),
    }
}

impl Display for RepoRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.url())
    }
}

impl FromStr for RepoRef {
    type Err = String;

    fn from_str(input: &str) -> std::result::Result<Self, Self::Err> {
        let token = input.trim().trim_end_matches('/');
        let invalid = || Err(format!("`{input}` is not a repository url: expected https://github.com/owner/repo"));
        let (origin, path) = if let Some(rest) = token.strip_prefix("ssh://") {
            (None, rest.split_once('/').map(|x| x.1).unwrap_or_default().to_owned())
        } else if let Some(rest) = token.strip_prefix("git@") {
            (None, rest.split_once(':').map(|x| x.1).unwrap_or_default().to_owned())
        } else if let Some(rest) = token.strip_prefix("https://").or_else(|| token.strip_prefix("http://")) {
            let scheme = if token.starts_with("http://") { "http" } else { "https" };
            let mut segments = rest.splitn(3, '/');
            let host = segments.next().unwrap_or_default();
            if host.is_empty() {
                return invalid();
            }
            let path = segments.collect::<Vec<_>>().join("/");
            if host.eq_ignore_ascii_case("github.com") {
                (None, path)
            } else {
                (Some(format!("{scheme}://{host}")), path)
            }
        } else {
            (None, token.to_owned())
        };
        let path = path.strip_suffix(".git").map(str::to_owned).unwrap_or(path);
        let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
        if parts.len() < 2 || (origin.is_none() && parts.len() != 2) {
            return invalid();
        }
        let author = parts[parts.len() - 2];
        let repo = parts[parts.len() - 1];
        let valid = |s: &str| {
            s != "."
                && s != ".."
                && !s.is_empty()
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        };
        if !valid(author) || !valid(repo) {
            return invalid();
        }
        let api_base = origin.map(|base| {
            let prefix = parts[..parts.len() - 2]
                .iter()
                .map(|part| format!("/{part}"))
                .collect::<String>();
            format!("{base}{prefix}")
        });
        Ok(Self {
            author: author.to_owned(),
            repo: repo.to_owned(),
            api_base,
        })
    }
}

/// The release asset target matching `.github/workflows/release.yml`.
/// Desktop prebuilt releases are Windows x86_64 only.
pub fn target_triple() -> Option<&'static str> {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Some("x86_64-pc-windows-msvc")
    } else {
        None
    }
}

fn no_release_reason() -> String {
    format!("no desktop release is published for this platform ({}-{})", std::env::consts::ARCH, std::env::consts::OS)
}

pub const fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub fn env_no_update() -> bool {
    std::env::var("ARMORY_TRACKER_NO_UPDATE").is_ok_and(|value| {
        let value = value.trim();
        ["1", "true", "yes", "on"]
            .iter()
            .any(|flag| value.eq_ignore_ascii_case(flag))
    })
}

fn cargo_bin_dir(
    cargo_home_env: Option<&std::ffi::OsStr>,
    home1: Option<&std::ffi::OsStr>,
    home2: Option<&std::ffi::OsStr>,
) -> Option<PathBuf> {
    let home = match non_empty_os(cargo_home_env) {
        Some(cargo_home) => PathBuf::from(cargo_home),
        None => PathBuf::from(non_empty_os(home1).or_else(|| non_empty_os(home2))?).join(".cargo"),
    };
    Some(home.join("bin"))
}

fn non_empty_os(value: Option<&std::ffi::OsStr>) -> Option<&std::ffi::OsStr> {
    value.filter(|value| !value.is_empty())
}

fn is_cargo_install_dir(exe_dir: &Path, cargo_bin: &Path) -> bool {
    exe_dir == cargo_bin
}

pub fn cargo_managed_install() -> bool {
    let exe = std::env::current_exe().ok();
    let exe_dir = exe.as_deref().and_then(|exe| exe.parent()).and_then(canonical);
    let cargo_home = std::env::var_os("CARGO_HOME");
    let (home1, home2) = if cfg!(windows) {
        (std::env::var_os("USERPROFILE"), std::env::var_os("HOME"))
    } else {
        (std::env::var_os("HOME"), std::env::var_os("USERPROFILE"))
    };
    let cargo_bin =
        cargo_bin_dir(cargo_home.as_deref(), home1.as_deref(), home2.as_deref()).and_then(|dir| canonical(&dir));
    match (exe_dir, cargo_bin) {
        (Some(exe_dir), Some(cargo_bin)) => is_cargo_install_dir(&exe_dir, &cargo_bin),
        _ => false,
    }
}

fn canonical(path: &Path) -> Option<PathBuf> {
    std::fs::canonicalize(path).ok()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseNote {
    pub version: String,
    pub published: String,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateOutcome {
    Available { latest: String, notes: Vec<ReleaseNote> },
    UpToDate,
    Unreachable { repo: String, reason: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PerformOutcome {
    Updated {
        version: String,
    },
    UpToDate,
    Failed {
        reason: String,
        suggest_repo_url: bool,
        suggest_sudo: bool,
    },
}

#[derive(Clone, Debug)]
pub enum UpdateEvent {
    Checked(u64, UpdateOutcome),
    Performed(PerformOutcome),
}

#[derive(Clone, Debug)]
pub struct UpdateTarget {
    pub repo: RepoRef,
    pub current: String,
}

impl UpdateTarget {
    pub fn new(repo: RepoRef) -> Self {
        Self {
            repo,
            current: current_version().to_owned(),
        }
    }

    fn builder(&self, timeout: Duration) -> self_update::backends::github::UpdateBuilder {
        let mut builder = self_update::backends::github::Update::configure();
        builder
            .repo_owner(&self.repo.author)
            .repo_name(&self.repo.repo)
            .current_version(&self.current)
            .bin_name("armory-schema-tracker")
            .timeout(timeout);
        match &self.repo.api_base {
            None => {
                builder.auth_token_from_env();
            },
            Some(base) => {
                builder.api_base_url(base.clone());
            },
        }
        builder
    }

    pub fn check(&self) -> UpdateOutcome {
        let Some(triple) = target_triple() else {
            return UpdateOutcome::Unreachable {
                repo: self.repo.url(),
                reason: no_release_reason(),
            };
        };
        let releases = match self.builder(Duration::from_secs(10)).target(triple).build() {
            Ok(update) => match update.get_newer_releases() {
                Ok(releases) => releases,
                Err(cause) => return unreachable_outcome(&self.repo, &cause),
            },
            Err(cause) => return unreachable_outcome(&self.repo, &cause),
        };
        let mut notes: Vec<ReleaseNote> = releases
            .all()
            .iter()
            .filter(|release| !is_prerelease(release.version()) && release_has_update_asset(release, triple))
            .map(|release| ReleaseNote {
                version: release.version().to_owned(),
                published: release.date().split('T').next().unwrap_or_default().to_owned(),
                body: release.body().unwrap_or_default().trim().to_owned(),
            })
            .collect();
        notes.sort_by_key(|note| std::cmp::Reverse(version_key(&note.version)));
        match notes.first() {
            None => UpdateOutcome::UpToDate,
            Some(newest) => UpdateOutcome::Available {
                latest: newest.version.clone(),
                notes,
            },
        }
    }

    pub fn perform(&self, version: Option<&str>) -> PerformOutcome {
        let Some(triple) = target_triple() else {
            return PerformOutcome::Failed {
                reason: no_release_reason(),
                suggest_repo_url: false,
                suggest_sudo: false,
            };
        };
        let pinned = version.map(|version| format!("v{version}"));
        match self.try_perform(triple, pinned.as_deref()) {
            Ok(outcome) => outcome,
            Err(cause) => {
                if pinned.is_some() && matches!(cause, self_update::Error::NotFound { .. }) {
                    self.fallback_perform(triple, &cause)
                } else {
                    perform_failure(&cause)
                }
            },
        }
    }

    fn fallback_perform(&self, triple: &str, cause: &self_update::Error) -> PerformOutcome {
        match self.check() {
            UpdateOutcome::UpToDate => PerformOutcome::UpToDate,
            UpdateOutcome::Unreachable { .. } => perform_failure(cause),
            UpdateOutcome::Available { latest, .. } => match self.try_perform(triple, Some(&latest)) {
                Ok(outcome) => outcome,
                Err(bare) => {
                    if !matches!(bare, self_update::Error::NotFound { .. }) {
                        return perform_failure(&bare);
                    }
                    if self.newest_overall(triple).as_deref() == Some(latest.as_str()) {
                        match self.try_perform(triple, None) {
                            Ok(outcome) => outcome,
                            Err(listing) => perform_failure(&listing),
                        }
                    } else {
                        perform_failure(&bare)
                    }
                },
            },
        }
    }

    fn newest_overall(&self, triple: &str) -> Option<String> {
        let update = self.builder(Duration::from_secs(10)).target(triple).build().ok()?;
        let releases = update.get_newer_releases().ok()?;
        releases
            .all()
            .iter()
            .filter(|release| release_has_update_asset(release, triple))
            .map(|release| release.version())
            .max_by_key(|version| version_key(version))
            .map(|version| version.to_owned())
    }

    fn try_perform(&self, triple: &str, tag: Option<&str>) -> Result<PerformOutcome, self_update::Error> {
        let mut builder = self.builder(Duration::from_secs(120));
        let triple_owned = triple.to_owned();
        builder
            .target(triple)
            .asset_matcher(move |assets| {
                assets
                    .iter()
                    .find(|asset| update_asset_name_matches(asset.name(), &triple_owned))
                    .cloned()
            })
            .no_confirm(true)
            .show_output(false);
        match tag {
            Some(tag) => {
                builder.release_tag(tag.to_owned());
            },
            None => {
                builder.update_strategy(self_update::update::UpdateStrategy::Latest);
            },
        }
        let status = builder.build()?.update()?;
        if status.is_up_to_date() {
            Ok(PerformOutcome::UpToDate)
        } else {
            Ok(PerformOutcome::Updated {
                version: status.version().to_owned(),
            })
        }
    }
}

fn is_prerelease(version: &str) -> bool {
    semver::Version::parse(version).map_or(true, |version| !version.pre.is_empty())
}

fn version_key(version: &str) -> semver::Version {
    semver::Version::parse(version).unwrap_or_else(|_| semver::Version::new(0, 0, 0))
}

fn is_permission_error(cause: &std::io::Error) -> bool {
    cause.kind() == std::io::ErrorKind::PermissionDenied
}

fn unreachable_outcome(repo: &RepoRef, cause: &self_update::Error) -> UpdateOutcome {
    UpdateOutcome::Unreachable {
        repo: repo.url(),
        reason: describe(cause),
    }
}

fn perform_failure(cause: &self_update::Error) -> PerformOutcome {
    let reason = describe(cause);
    let suggest_sudo = chain_permission_denied(cause);
    PerformOutcome::Failed {
        reason,
        suggest_sudo,
        suggest_repo_url: !suggest_sudo
            && !matches!(
                cause,
                self_update::Error::NoReleaseFound { target: Some(_), .. }
                    | self_update::Error::RateLimited { .. }
                    | self_update::Error::Unauthorized { .. }
            ),
    }
}

fn chain_permission_denied(cause: &(dyn std::error::Error + 'static)) -> bool {
    if let Some(io) = cause.downcast_ref::<std::io::Error>() {
        return is_permission_error(io);
    }
    match std::error::Error::source(cause) {
        Some(source) => chain_permission_denied(source),
        None => false,
    }
}

fn describe(cause: &self_update::Error) -> String {
    match cause {
        self_update::Error::NotFound { url, .. } => format!(
            "github answered 404 for {url}: the repository has no releases, was renamed, deleted, is private, or is a fork that publishes none"
        ),
        self_update::Error::Unauthorized { status, .. } => {
            format!("github api answered {status}: the credentials were rejected; check GITHUB_TOKEN")
        },
        self_update::Error::RateLimited { .. } => {
            "github api rate limit reached (unauthenticated requests are limited); set GITHUB_TOKEN to raise it"
                .to_owned()
        },
        self_update::Error::HttpStatus { status, .. } => format!("github api answered {status}"),
        self_update::Error::NoReleaseFound {
            target: Some(target), ..
        } => format!("no release asset for target `{target}`"),
        self_update::Error::NoReleaseFound { target: None, .. } => "the repository publishes no releases".to_owned(),
        _ => {
            let mut reason = cause.to_string();
            let mut source = std::error::Error::source(cause);
            while let Some(cause) = source {
                reason.push_str(": ");
                reason.push_str(&cause.to_string());
                source = std::error::Error::source(cause);
            }
            reason
        },
    }
}

pub fn cargo_install_command(repo: &RepoRef) -> String {
    format!("cargo install --git {} --force", repo.clone_url())
}

/// Runs `armory-schema-tracker update`. Exit codes follow silv:
/// 0 = up to date / installed, 1 = update found with `--check`, 2 = trouble.
pub fn run_cli(check: bool, force: bool, repo: &RepoRef) -> i32 {
    let cargo_managed = cargo_managed_install();
    let target = UpdateTarget::new(repo.clone());
    eprintln!("armory-schema-tracker: checking releases at {repo} (running v{})", target.current);
    match target.check() {
        UpdateOutcome::Unreachable { repo, reason } => {
            eprintln!("cannot read releases at {repo}: {reason}");
            eprintln!(
                "if the repository moved or you track a fork, retry with `armory-schema-tracker update --repo-url https://github.com/owner/repo`; set GITHUB_TOKEN to avoid api rate limits"
            );
            2
        },
        UpdateOutcome::UpToDate => {
            eprintln!("armory-schema-tracker v{} is up to date", target.current);
            0
        },
        UpdateOutcome::Available { latest, notes } => {
            if check {
                eprintln!("update available: armory-schema-tracker {} -> {latest}", target.current);
                eprintln!();
                eprintln!("changelog, the releases between armory-schema-tracker {} and {latest}:", target.current);
                print_notes(&notes);
                eprintln!();
                if cargo_managed {
                    eprintln!("this binary is a cargo install, update it with: `{}`", cargo_install_command(repo));
                    eprintln!("(`armory-schema-tracker update` works too, it only leaves cargo's install list behind)");
                } else {
                    eprintln!("run `armory-schema-tracker update` to install it");
                }
                return 1;
            }
            if cargo_managed && !force {
                print_notes(&notes);
                eprintln!("update failed: this binary is a cargo install, refusing to replace it");
                eprintln!("update it with `{}`: cargo tracks this binary's version", cargo_install_command(repo));
                return 2;
            }
            if cargo_managed {
                eprintln!(
                    "note: --force on a cargo install: cargo's install list keeps the old version, `{}` re-syncs it",
                    cargo_install_command(repo)
                );
            }
            eprintln!("updating armory-schema-tracker {} -> {} ...", target.current, latest);
            print_notes(&notes);
            match target.perform(Some(&latest)) {
                PerformOutcome::Updated { version } => {
                    eprintln!("armory-schema-tracker updated to {version}; restart armory-schema-tracker to use it");
                    0
                },
                PerformOutcome::UpToDate => {
                    eprintln!("armory-schema-tracker v{} is up to date", target.current);
                    0
                },
                PerformOutcome::Failed {
                    reason,
                    suggest_repo_url,
                    suggest_sudo,
                } => {
                    eprintln!("update failed: {reason}");
                    if suggest_sudo {
                        eprintln!(
                            "the directory containing this binary is not writable: system installs need elevated `armory-schema-tracker update`"
                        );
                    } else if suggest_repo_url {
                        eprintln!(
                            "if the repository moved or you track a fork, retry with `armory-schema-tracker update --repo-url https://github.com/owner/repo`"
                        );
                    } else {
                        eprintln!("check that the release publishes an asset for this platform");
                    }
                    2
                },
            }
        },
    }
}

fn print_notes(notes: &[ReleaseNote]) {
    for note in notes {
        eprintln!("  v{}{}", note.version, date_suffix(&note.published));
        for line in note.body.lines() {
            eprintln!("    {line}");
        }
    }
}

fn date_suffix(published: &str) -> String {
    if published.is_empty() {
        String::new()
    } else {
        format!(" ({published})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repo_ref_accepts_the_documented_forms() {
        let expected = RepoRef {
            author: "chamoretto".to_owned(),
            repo: "armory-schema-tracker".to_owned(),
            api_base: None,
        };
        for input in [
            "https://github.com/chamoretto/armory-schema-tracker",
            "https://github.com/chamoretto/armory-schema-tracker/",
            "https://github.com/chamoretto/armory-schema-tracker.git",
            "http://github.com/chamoretto/armory-schema-tracker",
            "git@github.com:chamoretto/armory-schema-tracker.git",
            "ssh://git@github.com/chamoretto/armory-schema-tracker.git",
            "chamoretto/armory-schema-tracker",
            "  chamoretto/armory-schema-tracker  ",
        ] {
            assert_eq!(RepoRef::from_str(input).ok().as_ref(), Some(&expected), "accepts {input}");
        }
        assert_eq!(expected.url(), "https://github.com/chamoretto/armory-schema-tracker");
        assert_eq!(expected.api_base(), "https://api.github.com");
    }

    #[test]
    fn repo_ref_keeps_a_custom_api_origin() {
        let repo = RepoRef::from_str("http://127.0.0.1:8877/you/fork").expect("parses");
        assert_eq!(repo.author, "you");
        assert_eq!(repo.repo, "fork");
        assert_eq!(repo.api_base(), "http://127.0.0.1:8877");
        assert_eq!(repo.url(), "http://127.0.0.1:8877/you/fork");
        let ghe = RepoRef::from_str("https://git.corp.example/api/v3/team/tool").expect("parses");
        assert_eq!(ghe.api_base(), "https://git.corp.example/api/v3");
        assert_eq!(ghe.author, "team");
        assert_eq!(ghe.repo, "tool");
    }

    #[test]
    fn repo_ref_rejects_non_repo_strings() {
        for input in [
            "https://github.com/chamoretto",
            "https://github.com/chamoretto/armory-schema-tracker/extra",
            "http://127.0.0.1:8877/only-one-segment",
            "http:///you/fork",
            "",
            "armory-schema-tracker",
            "https://github.com/../armory-schema-tracker",
            "chamoretto/../armory-schema-tracker",
        ] {
            assert!(RepoRef::from_str(input).is_err(), "rejects {input}");
        }
    }

    #[test]
    fn default_repo_is_the_cargo_repository() {
        let repo = RepoRef::default_repo();
        assert_eq!(repo.author, "chamoretto");
        assert_eq!(repo.repo, "armory-schema-tracker");
    }

    #[test]
    fn target_matches_the_release_matrix() {
        if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
            assert_eq!(target_triple(), Some("x86_64-pc-windows-msvc"));
        }
    }

    #[test]
    fn update_asset_matcher_prefers_the_raw_exe_over_the_zip() {
        let triple = "x86_64-pc-windows-msvc";
        assert!(update_asset_name_matches("armory-schema-tracker-v0.2.0-x86_64-pc-windows-msvc.exe", triple));
        assert!(!update_asset_name_matches("armory-schema-tracker-v0.2.0-x86_64-pc-windows-msvc.zip", triple));
        assert!(update_asset_name_matches("armory-schema-tracker-v0.2.0-x86_64-pc-windows-msvc-web.exe", triple));
    }

    #[test]
    fn current_version_is_the_crate_version() {
        assert_eq!(current_version(), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn cargo_bin_dir_follows_the_cargo_home_rules() {
        assert_eq!(
            cargo_bin_dir(Some(std::ffi::OsStr::new("/opt/cargo")), Some(std::ffi::OsStr::new("/home/x")), None),
            Some(PathBuf::from("/opt/cargo/bin"))
        );
        assert_eq!(
            cargo_bin_dir(None, Some(std::ffi::OsStr::new("/home/x")), None),
            Some(PathBuf::from("/home/x/.cargo/bin"))
        );
        assert_eq!(
            cargo_bin_dir(Some(std::ffi::OsStr::new("")), Some(std::ffi::OsStr::new("/home/x")), None),
            Some(PathBuf::from("/home/x/.cargo/bin"))
        );
        assert_eq!(
            cargo_bin_dir(None, None, Some(std::ffi::OsStr::new("/home/y"))),
            Some(PathBuf::from("/home/y/.cargo/bin"))
        );
        assert_eq!(cargo_bin_dir(None, None, None), None);
    }

    #[test]
    fn cargo_install_dir_matches_only_the_cargo_bin_dir() {
        let cargo_bin = PathBuf::from("/home/x/.cargo/bin");
        assert!(is_cargo_install_dir(Path::new("/home/x/.cargo/bin"), &cargo_bin));
        assert!(!is_cargo_install_dir(Path::new("/home/x/.local/bin"), &cargo_bin));
        assert!(!is_cargo_install_dir(Path::new("/home/x/project/target/debug"), &cargo_bin));
    }

    #[test]
    fn the_test_binary_is_not_a_cargo_install() {
        assert!(!cargo_managed_install());
    }

    #[test]
    fn describe_maps_api_errors_to_reasons() {
        let not_found = self_update::Error::http_status_error(404, "u");
        assert!(describe(&not_found).contains("404"));
        let limited = self_update::Error::http_status_error(403, "u");
        assert!(describe(&limited).contains("403"));
        let no_asset = self_update::Error::no_release_found_for_target("x86_64-pc-windows-msvc");
        assert!(describe(&no_asset).contains("x86_64-pc-windows-msvc"));
        let no_release = self_update::Error::no_release_found();
        assert!(describe(&no_release).contains("publishes no releases"));
    }

    #[test]
    fn prerelease_filter_follows_semver() {
        assert!(is_prerelease("1.2.0-rc.1"));
        assert!(is_prerelease("not-a-version"));
        assert!(!is_prerelease("1.2.0"));
        assert!(!is_prerelease("1.2.3+build"));
    }

    #[test]
    fn clone_urls_address_the_repository_for_cargo() {
        let github = RepoRef::from_str("chamoretto/armory-schema-tracker").expect("parses");
        assert_eq!(github.clone_url(), "https://github.com/chamoretto/armory-schema-tracker.git");
        let mock = RepoRef::from_str("http://127.0.0.1:8877/you/fork").expect("parses");
        assert_eq!(mock.clone_url(), "http://127.0.0.1:8877/you/fork.git");
    }

    #[test]
    fn perform_failure_does_not_suggest_a_repo_for_api_rejections() {
        for (status, label) in [(401, "unauthorized"), (403, "forbidden"), (429, "rate limited")] {
            let cause = self_update::Error::http_status_error(status, "u");
            match perform_failure(&cause) {
                PerformOutcome::Failed {
                    suggest_repo_url,
                    suggest_sudo,
                    reason,
                } => {
                    assert!(!suggest_repo_url, "a {label} api answer is not a repo problem: {reason}");
                    assert!(!suggest_sudo);
                },
                other => panic!("expected a failure, got {other:?}"),
            }
        }
    }

    #[test]
    fn perform_failure_flags_a_permission_denied_chain() {
        let denied = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "read-only dir");
        let wrapped = self_update::Error::Io(denied);
        match perform_failure(&wrapped) {
            PerformOutcome::Failed {
                suggest_sudo,
                suggest_repo_url,
                ..
            } => {
                assert!(suggest_sudo);
                assert!(!suggest_repo_url);
            },
            other => panic!("expected a failure, got {other:?}"),
        }
        let plain = std::io::Error::new(std::io::ErrorKind::TimedOut, "network");
        match perform_failure(&self_update::Error::Io(plain)) {
            PerformOutcome::Failed {
                suggest_sudo,
                suggest_repo_url,
                ..
            } => {
                assert!(!suggest_sudo);
                assert!(suggest_repo_url);
            },
            other => panic!("expected a failure, got {other:?}"),
        }
    }

    #[test]
    fn perform_failure_does_not_suggest_a_repo_for_a_missing_asset() {
        let missing = self_update::Error::no_release_found_for_target("x86_64-pc-windows-msvc");
        match perform_failure(&missing) {
            PerformOutcome::Failed {
                suggest_repo_url,
                suggest_sudo,
                ..
            } => {
                assert!(!suggest_repo_url);
                assert!(!suggest_sudo);
            },
            other => panic!("expected a failure, got {other:?}"),
        }
    }
}
