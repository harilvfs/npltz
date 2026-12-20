use std::cmp::Ordering;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Write as IoWrite};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use crate::error::{NpltzError, Result};

const REPO: &str = "harilvfs/npltz";

fn config_error(message: impl Into<String>) -> NpltzError {
    NpltzError::Config(message.into())
}

#[cfg(feature = "online")]
fn client() -> Result<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(120))
        .user_agent(concat!("npltz/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| config_error(format!("failed to create HTTP client: {e}")))
}

fn github_token() -> Option<String> {
    ["GITHUB_TOKEN", "GH_TOKEN"].iter().find_map(|name| {
        std::env::var(name)
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
    })
}

#[cfg(not(feature = "online"))]
fn github_headers() -> Vec<(&'static str, String)> {
    let mut headers = vec![
        ("Accept", "application/vnd.github+json".to_string()),
        ("X-GitHub-Api-Version", "2022-11-28".to_string()),
    ];
    if let Some(token) = github_token() {
        headers.push(("Authorization", format!("Bearer {token}")));
    }
    headers
}

#[cfg(feature = "online")]
fn http_get(url: &str, headers: &[(&str, String)]) -> Result<Vec<u8>> {
    let client = client()?;
    let mut request = client.get(url);
    for (name, value) in headers {
        request = request.header(*name, value);
    }
    let response =
        request.send().map_err(|e| config_error(format!("failed to reach {url}: {e}")))?;
    let status = response.status();
    if !status.is_success() {
        return Err(config_error(format!("HTTP {} for {url}", status.as_u16())));
    }
    let bytes = response.bytes().map_err(|e| config_error(format!("failed to read {url}: {e}")))?;
    Ok(bytes.to_vec())
}

/// Fetch a URL as bytes: bundled TLS with the `online` feature, else the system
/// curl/wget, so the default build stays small but `npltz update` keeps working.
#[cfg(not(feature = "online"))]
fn http_get(url: &str, headers: &[(&str, String)]) -> Result<Vec<u8>> {
    let attempts: [(&str, &[&str]); 2] = [("curl", &["-fsSL"]), ("wget", &["-qO-"])];

    for (cmd, args) in attempts {
        let mut command = Command::new(cmd);
        command.args(args);
        for (name, value) in headers {
            if cmd == "curl" {
                command.arg("-H").arg(format!("{name}: {value}"));
            } else {
                command.arg(format!("--header={name}: {value}"));
            }
        }
        command.arg(url);
        let Ok(output) = command.output() else {
            continue;
        };
        if output.status.success() {
            return Ok(output.stdout);
        }
        if !output.stderr.is_empty() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let lower = stderr.to_ascii_lowercase();
            if lower.contains("403") || lower.contains("429") || lower.contains("rate limit") {
                return Err(config_error(rate_limit_message(None, github_token().is_some())));
            }
            return Err(config_error(format!("{cmd} failed: {}", stderr.trim())));
        }
    }

    Err(config_error(
        "No HTTP client available. Install curl or wget, or build npltz with \
         `--features online` to bundle one.",
    ))
}

#[cfg(feature = "online")]
fn header_u64(headers: &reqwest::header::HeaderMap, name: &str) -> Option<u64> {
    headers.get(name).and_then(|value| value.to_str().ok()).and_then(|value| value.parse().ok())
}

fn rate_limit_wait(retry_after: Option<u64>, reset: Option<u64>) -> Option<Duration> {
    if let Some(seconds) = retry_after {
        return Some(Duration::from_secs(seconds));
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    reset.and_then(|timestamp| timestamp.checked_sub(now)).map(Duration::from_secs)
}

fn rate_limit_message(wait: Option<Duration>, has_token: bool) -> String {
    let mut message = String::from("GitHub API rate limit reached");
    match wait {
        Some(wait) if wait.as_secs() > 0 => {
            let minutes = wait.as_secs().div_ceil(60);
            if minutes == 1 {
                message.push_str("; try again in about 1 minute");
            } else {
                message.push_str(&format!("; try again in about {minutes} minutes"));
            }
        }
        _ => message.push_str("; try again later"),
    }
    if !has_token {
        message.push_str(" (set GITHUB_TOKEN or GH_TOKEN to raise the limit)");
    }
    message
}

fn api_error_message(body: &[u8]) -> Option<String> {
    let data: serde_json::Value = serde_json::from_slice(body).ok()?;
    data.get("message").and_then(|value| value.as_str()).map(str::to_string)
}

#[allow(clippy::too_many_arguments)]
fn parse_latest_tag(
    status: u16,
    body: &[u8],
    remaining: Option<u64>,
    reset: Option<u64>,
    retry_after: Option<u64>,
    has_token: bool,
    url: &str,
) -> Result<String> {
    if status == 200 {
        let data: serde_json::Value = serde_json::from_slice(body)
            .map_err(|e| config_error(format!("failed to parse {url}: {e}")))?;
        let tag = data
            .get("tag_name")
            .and_then(|value| value.as_str())
            .filter(|tag| tag.starts_with('v'))
            .ok_or_else(|| config_error("latest release did not include a version tag"))?;
        return Ok(tag.to_string());
    }
    if status == 404 {
        return Err(config_error("no published npltz release was found"));
    }
    if status == 429 || (status == 403 && (remaining == Some(0) || retry_after.is_some())) {
        return Err(config_error(rate_limit_message(
            rate_limit_wait(retry_after, reset),
            has_token,
        )));
    }
    if let Some(message) = api_error_message(body) {
        return Err(config_error(format!("GitHub API returned HTTP {status}: {message}")));
    }
    Err(config_error(format!("GitHub API returned HTTP {status} for {url}")))
}

#[cfg(feature = "online")]
fn latest_tag() -> Result<String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let client = client()?;
    let token = github_token();
    let mut request = client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28");
    if let Some(token) = &token {
        request = request.header("Authorization", format!("Bearer {token}"));
    }
    let response =
        request.send().map_err(|e| config_error(format!("failed to reach {url}: {e}")))?;
    let status = response.status().as_u16();
    let remaining = header_u64(response.headers(), "x-ratelimit-remaining");
    let reset = header_u64(response.headers(), "x-ratelimit-reset");
    let retry_after = header_u64(response.headers(), "retry-after");
    let body = response.bytes().map_err(|e| config_error(format!("failed to read {url}: {e}")))?;
    parse_latest_tag(status, &body, remaining, reset, retry_after, token.is_some(), &url)
}

#[cfg(not(feature = "online"))]
fn latest_tag() -> Result<String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let headers = github_headers();
    let body = http_get(&url, &headers)?;
    parse_latest_tag(200, &body, None, None, None, github_token().is_some(), &url)
}

fn download(url: &str) -> Result<Vec<u8>> {
    let mut last_error = None;
    for attempt in 1..=3 {
        match http_get(url, &[]) {
            Ok(bytes) if !bytes.is_empty() => return Ok(bytes),
            Ok(_) => {
                last_error = Some(config_error(format!("download from {url} was empty")));
            }
            Err(error) => last_error = Some(error),
        }
        if attempt < 3 {
            eprintln!("download failed (attempt {attempt} of 3), retrying...");
            std::thread::sleep(Duration::from_secs(attempt));
        }
    }
    Err(last_error.unwrap_or_else(|| config_error(format!("failed to download {url}"))))
}

fn download_text(url: &str) -> Result<String> {
    let bytes = download(url)?;
    String::from_utf8(bytes)
        .map_err(|e| config_error(format!("response from {url} was not valid UTF-8: {e}")))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InstallMethod {
    Cargo,
    CargoBinstall,
    InstallScript,
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").filter(|value| !value.is_empty()).map(PathBuf::from)
}

fn cargo_home() -> Option<PathBuf> {
    if let Some(value) = std::env::var_os("CARGO_HOME").filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(value));
    }
    home_dir().map(|home| home.join(".cargo"))
}

fn is_under(path: &Path, dir: &Path) -> bool {
    let normalize = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    normalize(path).starts_with(normalize(dir))
}

fn cargo_tracks_npltz() -> bool {
    let Some(home) = cargo_home() else {
        return false;
    };
    [".crates.toml", ".crates2.json"].iter().any(|name| {
        fs::read_to_string(home.join(name)).is_ok_and(|content| content.contains("\"npltz "))
    })
}

fn has(bin: &str) -> bool {
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join(bin).is_file()))
        .unwrap_or(false)
}

fn choose_method(in_cargo_bin: bool, has_cargo: bool, has_binstall: bool) -> InstallMethod {
    if !in_cargo_bin {
        return InstallMethod::InstallScript;
    }
    if has_cargo && has_binstall {
        InstallMethod::CargoBinstall
    } else if has_cargo {
        InstallMethod::Cargo
    } else {
        InstallMethod::InstallScript
    }
}

fn detect_method() -> InstallMethod {
    let exe = std::env::current_exe().ok();
    let cargo_bin = cargo_home().map(|home| home.join("bin"));
    let in_cargo_bin =
        exe.as_deref().zip(cargo_bin.as_deref()).is_some_and(|(exe, dir)| is_under(exe, dir))
            || cargo_tracks_npltz();
    choose_method(in_cargo_bin, has("cargo"), has("cargo-binstall"))
}

fn parse_version(version: &str) -> Option<(u64, u64, u64)> {
    let core = version.trim_start_matches('v').split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = match parts.next() {
        Some(value) => value.parse().ok()?,
        None => 0,
    };
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

fn compare_versions(latest: &str, current: &str) -> Option<Ordering> {
    if latest == current {
        return Some(Ordering::Equal);
    }
    Some(parse_version(latest)?.cmp(&parse_version(current)?))
}

fn release_target_for(os: &str, arch: &str, termux: bool) -> Option<&'static str> {
    if termux || os == "android" {
        match arch {
            "aarch64" => Some("aarch64-linux-android"),
            "arm" => Some("armv7-linux-androideabi"),
            _ => None,
        }
    } else if os == "linux" {
        match arch {
            "x86_64" => Some("x86_64-unknown-linux-musl"),
            "aarch64" => Some("aarch64-unknown-linux-musl"),
            _ => None,
        }
    } else {
        None
    }
}

fn is_termux() -> bool {
    std::env::var_os("TERMUX_VERSION").is_some()
        || std::env::var("PREFIX").is_ok_and(|prefix| prefix.contains("com.termux"))
        || Path::new("/data/data/com.termux/files/usr").exists()
}

fn release_target() -> Result<&'static str> {
    release_target_for(std::env::consts::OS, std::env::consts::ARCH, is_termux()).ok_or_else(|| {
        config_error(format!(
            "no prebuilt npltz binary for {} {}; update with cargo instead",
            std::env::consts::OS,
            std::env::consts::ARCH
        ))
    })
}

fn verify_checksum(bytes: &[u8], expected: &str) -> Result<()> {
    let mut actual = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        let _ = write!(actual, "{byte:02x}");
    }
    let expected = expected.trim();
    if !actual.eq_ignore_ascii_case(expected) {
        return Err(config_error(format!("checksum mismatch: expected {expected}, got {actual}")));
    }
    Ok(())
}

fn is_root() -> bool {
    Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .is_some_and(|output| String::from_utf8_lossy(&output.stdout).trim() == "0")
}

fn privilege_command(program: &str) -> Option<Command> {
    if is_root() {
        let mut command = Command::new(program);
        command.env("LC_ALL", "C");
        return Some(command);
    }
    let prefix = if has("sudo") {
        "sudo"
    } else if has("doas") {
        "doas"
    } else {
        return None;
    };
    let mut command = Command::new(prefix);
    command.arg(program).env("LC_ALL", "C");
    Some(command)
}

fn privileged_install(source: &Path, target: &Path) -> Result<()> {
    let mut command = privilege_command("install")
        .ok_or_else(|| config_error("permission denied and no sudo or doas is available"))?;
    command.arg("-m755").arg(source).arg(target);
    let status =
        command.status().map_err(|e| config_error(format!("failed to run install: {e}")))?;
    if !status.success() {
        return Err(config_error(format!("failed to install {} ({status})", target.display())));
    }
    Ok(())
}

fn install_binary(bytes: &[u8]) -> Result<()> {
    let target = std::env::current_exe()
        .map_err(|e| config_error(format!("failed to locate running npltz binary: {e}")))?;
    let parent = target
        .parent()
        .ok_or_else(|| config_error("running npltz binary has no parent directory"))?;
    let staged = parent.join(format!(".npltz-update-{}", std::process::id()));

    let staged_result = fs::write(&staged, bytes)
        .and_then(|()| fs::set_permissions(&staged, fs::Permissions::from_mode(0o755)))
        .and_then(|()| fs::rename(&staged, &target));
    if staged_result.is_ok() {
        return Ok(());
    }
    let direct_error = staged_result.unwrap_err();
    let _ = fs::remove_file(&staged);
    if !matches!(
        direct_error.kind(),
        std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::ReadOnlyFilesystem
    ) {
        return Err(config_error(format!(
            "failed to replace {}: {direct_error}",
            target.display()
        )));
    }

    let temp = std::env::temp_dir().join(format!("npltz-update-{}.tmp", std::process::id()));
    fs::write(&temp, bytes)
        .map_err(|e| config_error(format!("failed to write {}: {e}", temp.display())))?;
    let result = privileged_install(&temp, &target);
    let _ = fs::remove_file(&temp);
    result
}

fn run_builtin_update() -> Result<()> {
    let target = release_target()?;
    let current = format!("v{}", env!("CARGO_PKG_VERSION"));
    let tag = latest_tag()?;
    if tag == current {
        println!("npltz is already up to date ({current})");
        return Ok(());
    }

    println!("Updating npltz {current} to {tag} ({target})");
    let base = format!("https://github.com/{REPO}/releases/download/{tag}/npltz-{target}");
    let binary = download(&base)?;
    let checksum = download_text(&format!("{base}.sha256"))?;
    let expected =
        checksum.split_whitespace().next().ok_or_else(|| config_error("checksum file is empty"))?;
    verify_checksum(&binary, expected)?;
    install_binary(&binary)?;
    Ok(())
}

fn run_command(cmd: &mut Command) -> Result<()> {
    let status = cmd.status()?;
    if !status.success() {
        return Err(config_error(format!("Command failed with exit code {status}")));
    }
    Ok(())
}

fn parse_version_output(output: &str) -> Option<String> {
    let version = output.split_whitespace().last()?.trim_start_matches('v');
    (!version.is_empty()).then(|| version.to_string())
}

fn installed_version(binary: &str) -> String {
    let running = env!("CARGO_PKG_VERSION");
    let Some(candidate) = std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths).map(|dir| dir.join(binary)).find(|path| path.is_file())
    }) else {
        return running.to_string();
    };
    let same_exe = candidate
        .canonicalize()
        .ok()
        .zip(std::env::current_exe().ok().and_then(|exe| exe.canonicalize().ok()))
        .is_some_and(|(candidate, current)| candidate == current);
    if same_exe {
        return running.to_string();
    }
    Command::new(&candidate)
        .arg("--version")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| parse_version_output(&String::from_utf8_lossy(&output.stdout)))
        .unwrap_or_else(|| running.to_string())
}

pub fn check_update() -> Result<()> {
    println!("Checking for updates...");

    let current_version = installed_version("npltz");
    let tag =
        latest_tag().map_err(|e| config_error(format!("failed to check for updates: {e}")))?;
    let latest_version = tag.trim_start_matches('v');

    println!("Current version: {current_version}");
    println!("Latest version: {latest_version}");

    match compare_versions(latest_version, &current_version) {
        Some(Ordering::Greater) | None => {
            println!("\nUpdate available!");
            println!("Run 'npltz update' to update to the latest version.");
        }
        Some(Ordering::Equal) => {
            println!("\nYou are using the latest version of npltz.");
        }
        Some(Ordering::Less) => {
            println!("\nYou are running a newer version than the latest release.");
        }
    }

    Ok(())
}

pub fn update() -> Result<()> {
    println!("Updating npltz...");

    match detect_method() {
        InstallMethod::Cargo => {
            println!("Updating npltz with cargo");
            run_command(Command::new("cargo").args(["install", "npltz", "--force"]))?;
        }
        InstallMethod::CargoBinstall => {
            println!("Updating npltz with cargo-binstall");
            run_command(Command::new("cargo").args(["binstall", "npltz", "--force"]))?;
        }
        InstallMethod::InstallScript => {
            println!("Updating npltz with the built-in updater");
            run_builtin_update()?;
        }
    }

    println!("npltz updated");
    Ok(())
}

struct Removal {
    label: &'static str,
    path:  PathBuf,
}

fn termux_prefix() -> PathBuf {
    std::env::var_os("PREFIX")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/data/data/com.termux/files/usr"))
}

fn data_dir() -> PathBuf {
    if let Some(value) = std::env::var_os("XDG_DATA_HOME").filter(|value| !value.is_empty()) {
        let path = PathBuf::from(value);
        if path.is_absolute() {
            return path;
        }
    }
    home_dir().unwrap_or_else(|| PathBuf::from("/")).join(".local/share")
}

fn xdg_config_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

fn config_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = home_dir() {
        dirs.push(home.join(".config/npltz"));
    }
    if let Some(config) = xdg_config_dir() {
        let dir = config.join("npltz");
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    dirs
}

fn share_dirs() -> Vec<PathBuf> {
    if is_termux() {
        return vec![termux_prefix().join("share")];
    }
    let mut dirs = vec![PathBuf::from("/usr/share")];
    let data = data_dir();
    if !dirs.contains(&data) {
        dirs.push(data);
    }
    dirs
}

fn binary_candidates() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if is_termux() {
        paths.push(termux_prefix().join("bin/npltz"));
    } else {
        paths.push(PathBuf::from("/usr/local/bin/npltz"));
    }
    if let Some(cargo) = cargo_home() {
        paths.push(cargo.join("bin/npltz"));
    }
    if let Some(home) = home_dir() {
        paths.push(home.join(".local/bin/npltz"));
    }
    paths
}

fn add_existing(entries: &mut Vec<Removal>, label: &'static str, path: PathBuf) {
    if fs::symlink_metadata(&path).is_ok() && !entries.iter().any(|entry| entry.path == path) {
        entries.push(Removal { label, path });
    }
}

fn uninstall_entries(keep_config: bool) -> Vec<Removal> {
    let mut entries = Vec::new();

    for path in binary_candidates() {
        add_existing(&mut entries, "binary", path);
    }
    for share in share_dirs() {
        add_existing(
            &mut entries,
            "bash completions",
            share.join("bash-completion/completions/npltz"),
        );
        add_existing(&mut entries, "zsh completions", share.join("zsh/site-functions/_npltz"));
        add_existing(
            &mut entries,
            "fish completions",
            share.join("fish/vendor_completions.d/npltz.fish"),
        );
        add_existing(&mut entries, "desktop entry", share.join("applications/npltz.desktop"));
        add_existing(&mut entries, "man page", share.join("man/man1/npltz.1"));
    }
    if !keep_config {
        for dir in config_dirs() {
            add_existing(&mut entries, "config directory", dir);
        }
    }

    entries
}

fn remove_with_privilege(path: &Path, is_dir: bool) -> Result<()> {
    let mut command = privilege_command("rm")
        .ok_or_else(|| config_error("permission denied and no sudo or doas is available"))?;
    command.arg(if is_dir { "-rf" } else { "-f" }).arg(path);
    let status = command.status().map_err(|e| config_error(format!("failed to run rm: {e}")))?;
    if !status.success() {
        return Err(config_error(format!("failed to remove {} ({status})", path.display())));
    }
    Ok(())
}

fn remove_entry(path: &Path) -> Result<()> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(config_error(format!("failed to inspect {}: {error}", path.display())));
        }
    };
    let is_dir = meta.is_dir();
    let result = if is_dir { fs::remove_dir_all(path) } else { fs::remove_file(path) };
    match result {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            remove_with_privilege(path, is_dir)
        }
        Err(error) => Err(config_error(format!("failed to remove {}: {error}", path.display()))),
    }
}

pub fn uninstall(dry_run: bool, yes: bool, keep_config: bool) -> Result<()> {
    let entries = uninstall_entries(keep_config);
    if entries.is_empty() {
        println!("no installed npltz files found in known locations");
        return Ok(());
    }

    if dry_run {
        println!("dry run: no files removed");
    }
    for entry in &entries {
        let verb = if dry_run { "would remove" } else { "will remove" };
        println!("{verb} {}: {}", entry.label, entry.path.display());
    }
    if dry_run {
        return Ok(());
    }

    if !yes {
        print!("Type 'yes' to uninstall npltz: ");
        io::stdout().flush()?;
        let mut answer = String::new();
        io::stdin().read_line(&mut answer)?;
        if answer.trim() != "yes" {
            println!("aborted");
            return Ok(());
        }
    }

    for entry in &entries {
        remove_entry(&entry.path)?;
        println!("removed {}: {}", entry.label, entry.path.display());
    }
    println!("npltz uninstalled");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_update_method() {
        assert_eq!(choose_method(true, true, true), InstallMethod::CargoBinstall);
        assert_eq!(choose_method(true, true, false), InstallMethod::Cargo);
        assert_eq!(choose_method(true, false, true), InstallMethod::InstallScript);
        assert_eq!(choose_method(false, true, true), InstallMethod::InstallScript);
    }

    #[test]
    fn maps_release_targets() {
        assert_eq!(release_target_for("linux", "x86_64", false), Some("x86_64-unknown-linux-musl"));
        assert_eq!(
            release_target_for("linux", "aarch64", false),
            Some("aarch64-unknown-linux-musl")
        );
        assert_eq!(release_target_for("android", "aarch64", true), Some("aarch64-linux-android"));
        assert_eq!(release_target_for("android", "arm", true), Some("armv7-linux-androideabi"));
        assert_eq!(release_target_for("darwin", "x86_64", false), None);
    }

    #[test]
    fn verifies_checksums() {
        let bytes = b"npltz";
        assert!(verify_checksum(bytes, "deadbeef").is_err());
        let digest = Sha256::digest(bytes);
        let expected = digest.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        verify_checksum(bytes, &expected).unwrap();
    }

    #[test]
    fn parses_installed_version_output() {
        assert_eq!(parse_version_output("npltz v2.4.0\n").as_deref(), Some("2.4.0"));
        assert_eq!(parse_version_output("v2.4.0\n").as_deref(), Some("2.4.0"));
        assert_eq!(parse_version_output(""), None);
    }

    #[test]
    fn removes_files_and_directories() {
        let base =
            std::env::temp_dir().join(format!("npltz-uninstall-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("nested")).unwrap();
        fs::write(base.join("file"), b"x").unwrap();
        fs::write(base.join("nested/file"), b"y").unwrap();

        remove_entry(&base.join("file")).unwrap();
        assert!(!base.join("file").exists());
        remove_entry(&base).unwrap();
        assert!(!base.exists());
        remove_entry(&base).unwrap();
    }

    #[test]
    fn compares_release_versions() {
        assert_eq!(compare_versions("1.0.0", "1.0.0"), Some(Ordering::Equal));
        assert_eq!(compare_versions("1.1.0", "1.0.0"), Some(Ordering::Greater));
        assert_eq!(compare_versions("v1.0.1", "1.0.0"), Some(Ordering::Greater));
        assert_eq!(compare_versions("0.9.9", "1.0.0"), Some(Ordering::Less));
        assert_eq!(compare_versions("1.0.0-rc.1", "1.0.0"), Some(Ordering::Equal));
        assert_eq!(compare_versions("not-a-version", "1.0.0"), None);
    }

    #[test]
    fn explains_rate_limits() {
        let message = rate_limit_message(Some(Duration::from_secs(125)), false);
        assert!(message.contains("about 3 minutes"));
        assert!(message.contains("GITHUB_TOKEN"));
        assert!(!rate_limit_message(Some(Duration::from_secs(30)), true).contains("GITHUB_TOKEN"));
    }
}
