//! Updates from axross-amp's GitHub releases, checked before anything runs.
//!
//! How the updates are looked for is a setting ([`UpdateMode`]): not at all,
//! said when one is out, or put in place by themselves - at the start, then
//! once a day. A new installation says when one is out; a player updated
//! from 0.15 keeps 0.15's choice - off (nothing goes to the network) unless
//! *Check for updates at start* was ticked, then said
//! ([`crate::state::read_amp`]). `AXROSS_AMP_NO_UPDATE_CHECK=1` keeps the
//! checks in the background off whatever the setting says. A check is one
//! request to `api.github.com/repos/c0decave/axross-amp/releases/latest`.
//!
//! A distribution's build leaves out the Cargo feature `updater` (a default
//! one), or its package installs [`DISTRIBUTION_MARKER`]: then the program
//! is [`Kind::Packaged`] - nothing is checked, fetched or replaced, the
//! Updates window says the package manager updates it.
//!
//! Which file is fetched ([`Install`], [`asset_name`]):
//!
//! | how it runs                    | the release's file                           |
//! |--------------------------------|----------------------------------------------|
//! | the Linux binary (x86-64)      | `axross-amp-X.Y.Z-linux-x86_64`              |
//! | the AppImage                   | `axross-amp-X.Y.Z-x86_64.AppImage` (replaces the AppImage file itself) |
//! | macOS (the .app or the binary) | `axross-amp-X.Y.Z-macos-universal` (the program inside the .app) |
//! | Windows x64                    | `axross-amp-X.Y.Z-windows-x64.exe`           |
//! | `cargo install`, a source tree | none: `cargo install axross-amp`, or the checkout |
//!
//! Checks, in this order, before a byte of the program is fetched or
//! anything replaced:
//!
//! * every request and every redirect goes over https to one of
//!   [`ALLOWED_HOSTS`] only, redirects are followed one by one here (at most
//!   [`MAX_REDIRECTS`]), every answer is bounded ([`MAX_API_BYTES`],
//!   [`MAX_SUMS_BYTES`], [`SIG_BYTES`], [`MAX_ASSET_BYTES`]);
//! * the release's version is strictly newer than this program's;
//! * a file's URL is the release's own download URL, its name plain;
//! * `SHA256SUMS.sig` is the raw 64-byte Ed25519 signature of the exact
//!   bytes of `SHA256SUMS`, made with a key pinned in [`TRUSTED_KEYS`] - no
//!   signature, a wrong size or a key not pinned: refused, before any line
//!   of `SHA256SUMS` is read;
//! * the program's file has an entry in the signed `SHA256SUMS`; its size is
//!   the one the release states (and below the cap), its SHA-256 the
//!   entry's (and GitHub's digest, where the API gives one).
//!
//! Replacing ([`install`]): the file is downloaded next to the program (the
//! same file system), gets its mode, the old program stays as
//! `<name>.previous` until the new one has started ([`cleanup_previous`]),
//! then one rename puts the new one in place. Windows lets a running program
//! be renamed, not overwritten: the old one is renamed to `.previous` first.
//! A folder that cannot be written keeps the program as it is; the checked
//! file is left in the cache folder, and the window says where.

use ring::digest::{Context, SHA256};
use serde_json::Value;
use std::collections::HashMap;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub const REPOSITORY: &str = "c0decave/axross-amp";
pub const LATEST_URL: &str = "https://api.github.com/repos/c0decave/axross-amp/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/c0decave/axross-amp/releases";
const DOWNLOAD_PREFIX: &str = "https://github.com/c0decave/axross-amp/releases/download/";
/// The only hosts a request or a redirect may reach (https only).
pub const ALLOWED_HOSTS: [&str; 4] = [
    "api.github.com",
    "github.com",
    "release-assets.githubusercontent.com",
    "objects.githubusercontent.com",
];
pub const SUMS_NAME: &str = "SHA256SUMS";
pub const SIG_NAME: &str = "SHA256SUMS.sig";
/// An Ed25519 signature is exactly this long; it is also its size bound.
pub const SIG_BYTES: u64 = 64;
pub const MAX_API_BYTES: u64 = 1 << 20;
pub const MAX_SUMS_BYTES: u64 = 64 << 10;
pub const MAX_ASSET_BYTES: u64 = 512 << 20;
pub const MAX_REDIRECTS: usize = 5;
const MAX_ASSETS: usize = 200;
const MAX_SUMS_LINES: usize = 500;
const MAX_NOTES: usize = 20_000;
const CHUNK: usize = 64 * 1024;
/// Set to 1 / true / yes / on: no check at the start, whatever the setting.
pub const NO_CHECK_ENV: &str = "AXROSS_AMP_NO_UPDATE_CHECK";
#[cfg(not(target_os = "android"))]
const USER_AGENT: &str = concat!("axross-amp/", env!("CARGO_PKG_VERSION"));

/// The public halves (raw 32 bytes) of the keys a `SHA256SUMS` may be
/// signed with; one verifying is enough. More than one only while a key is
/// rotated: the new key is pinned here a release before releases are signed
/// with it. (The private key never leaves the maintainer's machine:
/// RELEASING.md.)
pub const TRUSTED_KEYS: &[[u8; 32]] = &[
    // amp-update-signing, from 0.15.0 on
    // (base64 SImWOeZobpCvcq4W+VnqKmiYMCa3aDzR0Amk5MAMZt4=)
    [
        0x48, 0x89, 0x96, 0x39, 0xe6, 0x68, 0x6e, 0x90, 0xaf, 0x72, 0xae, 0x16, 0xf9, 0x59, 0xea,
        0x2a, 0x68, 0x98, 0x30, 0x26, 0xb7, 0x68, 0x3c, 0xd1, 0xd0, 0x09, 0xa4, 0xe4, 0xc0, 0x0c,
        0x66, 0xde,
    ],
];

// --------------------------------------------------------------------------
// Versions
// --------------------------------------------------------------------------

/// X.Y.Z, each at most six digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version(pub u32, pub u32, pub u32);

impl Version {
    /// `X.Y.Z` or `vX.Y.Z`, nothing else (no pre-release, no build part).
    pub fn parse(text: &str) -> Option<Version> {
        let text = text.strip_prefix('v').unwrap_or(text);
        let mut parts = text.split('.');
        let mut next = || -> Option<u32> {
            let p = parts.next()?;
            (!p.is_empty() && p.len() <= 6 && p.bytes().all(|b| b.is_ascii_digit()))
                .then(|| p.parse().ok())
                .flatten()
        };
        let v = Version(next()?, next()?, next()?);
        parts.next().is_none().then_some(v)
    }

    /// This program's version.
    pub fn current() -> Version {
        Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or(Version(0, 0, 0))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

// --------------------------------------------------------------------------
// The release
// --------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
    /// GitHub's `digest` (`sha256:<hex>`), where the API gives one.
    pub digest: Option<[u8; 32]>,
}

#[derive(Clone, Debug)]
pub struct Release {
    pub tag: String,
    pub version: Version,
    pub assets: Vec<Asset>,
    /// The release notes (plain text, bounded).
    pub notes: String,
}

impl Release {
    pub fn asset(&self, name: &str) -> Option<&Asset> {
        self.assets.iter().find(|a| a.name == name)
    }

    /// The release's page on GitHub.
    pub fn page(&self) -> String {
        format!("{RELEASES_PAGE}/tag/{}", self.tag)
    }
}

/// A plain file name: letters, digits, `. _ -`, not starting with a dot.
pub fn plain_name(name: &str) -> bool {
    let b = name.as_bytes();
    !b.is_empty()
        && b.len() <= 200
        && b[0].is_ascii_alphanumeric()
        && b.iter()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(c))
}

fn hex32(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Text from the release for the window: control and bidi characters out,
/// bounded.
pub fn clean_text(text: &str, max: usize) -> String {
    text.chars()
        .filter(|c| *c == '\n' || *c == '\t' || !invisible(*c))
        .take(max)
        .collect()
}

/// Whether `c` is not seen, or turns what follows it round: the control
/// characters, the format characters (Unicode's Cf: the bidi marks,
/// embeddings, overrides and isolates - the Arabic letter mark too - the
/// zero-width ones, the word joiner, the invisible operators, the
/// Mongolian vowel separator, tags...), the line and paragraph separators,
/// the variation selectors and the Hangul fillers (blank letters). The
/// same set as axross-files-matrix's `wire::invisible`: amp's list had
/// only some of the bidi controls.
fn invisible(c: char) -> bool {
    c.is_control()
        || matches!(
            c as u32,
            // Cf (Unicode 16)
            0xad | 0x600..=0x605 | 0x61c | 0x6dd | 0x70f | 0x890..=0x891 | 0x8e2
                | 0x180e | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x2064
                | 0x2066..=0x206f | 0xfeff | 0xfff9..=0xfffb | 0x110bd | 0x110cd
                | 0x13430..=0x1343f | 0x1bca0..=0x1bca3 | 0x1d173..=0x1d17a | 0xe0001
                | 0xe0020..=0xe007f
                // line and paragraph separators, variation selectors
                | 0x2028..=0x2029 | 0xfe00..=0xfe0f | 0xe0100..=0xe01ef
                // blank letters: the Hangul fillers
                | 0x115f..=0x1160 | 0x3164 | 0xffa0
        )
}

/// The release from the API's answer (`releases/latest`). A file whose name
/// is not plain or whose URL is not the release's own download URL is left
/// out; a draft, a pre-release or a tag that is no `vX.Y.Z` is refused.
pub fn parse_release(body: &[u8]) -> Result<Release, String> {
    let data: Value = serde_json::from_slice(body).map_err(|_| t!("update.err.not_json"))?;
    let tag = data
        .get("tag_name")
        .and_then(Value::as_str)
        .ok_or_else(|| t!("update.err.no_tag"))?;
    let version = Version::parse(tag)
        .filter(|v| tag == format!("v{v}"))
        .ok_or_else(|| {
            t!(
                "update.err.bad_tag",
                tag = format!("{:?}", clean_text(tag, 40))
            )
        })?;
    if data.get("draft").and_then(Value::as_bool) == Some(true)
        || data.get("prerelease").and_then(Value::as_bool) == Some(true)
    {
        return Err(t!("update.err.draft"));
    }
    let mut assets = Vec::new();
    for raw in data
        .get("assets")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
        .iter()
        .take(MAX_ASSETS)
    {
        let (Some(name), Some(url), Some(size)) = (
            raw.get("name").and_then(Value::as_str),
            raw.get("browser_download_url").and_then(Value::as_str),
            raw.get("size").and_then(Value::as_u64),
        ) else {
            continue;
        };
        if !plain_name(name) || url != format!("{DOWNLOAD_PREFIX}{tag}/{name}") {
            continue;
        }
        let digest = raw
            .get("digest")
            .and_then(Value::as_str)
            .and_then(|d| d.strip_prefix("sha256:"))
            .and_then(hex32);
        assets.push(Asset {
            name: name.into(),
            url: url.into(),
            size,
            digest,
        });
    }
    let notes = clean_text(
        data.get("body").and_then(Value::as_str).unwrap_or(""),
        MAX_NOTES,
    );
    Ok(Release {
        tag: tag.into(),
        version,
        assets,
        notes,
    })
}

// --------------------------------------------------------------------------
// How this program runs
// --------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A release binary (Linux, macOS, Windows), the macOS .app's program.
    Binary,
    MacApp,
    AppImage,
    /// `cargo install`: updated with cargo.
    Cargo,
    /// A build in a source tree (`target/debug`, `target/release`).
    Source,
    /// No release file for this system.
    Unsupported,
    /// Built without the feature `updater`, or installed by a
    /// distribution's package ([`DISTRIBUTION_MARKER`] there): the package
    /// manager updates it, the program never asks GitHub.
    Packaged,
}

/// A distribution's package may install this file (Unix): its existence
/// switches the update checks off as a build without the feature `updater`
/// has them off.
pub const DISTRIBUTION_MARKER: &str = "/etc/axross-amp/no-update-check";

/// Whether the package manager updates this program: built without the
/// feature `updater`, or [`DISTRIBUTION_MARKER`] there.
pub fn packaged() -> bool {
    !cfg!(feature = "updater") || (cfg!(unix) && Path::new(DISTRIBUTION_MARKER).exists())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Install {
    pub kind: Kind,
    /// The file replaced: the program, or the AppImage.
    pub target: PathBuf,
    /// "linux", "macos", "windows".
    pub os: &'static str,
    pub arch: &'static str,
    /// The file as it was when this program looked at it (its size and
    /// time): another player that put a new program there meanwhile is
    /// not followed by a second update, which kept the new program as
    /// `.previous` and lost the old one (review 16, L2).
    pub seen: Option<(u64, Option<std::time::SystemTime>)>,
}

/// A file's size and time (None: not there).
fn seen(path: &Path) -> Option<(u64, Option<std::time::SystemTime>)> {
    fs::metadata(path)
        .ok()
        .map(|m| (m.len(), m.modified().ok()))
}

impl Install {
    /// This program.
    pub fn current() -> Install {
        let exe = std::env::current_exe().unwrap_or_default();
        let exe = fs::canonicalize(&exe).unwrap_or(exe);
        let mut install = detect(
            std::env::consts::OS,
            std::env::consts::ARCH,
            &exe,
            std::env::var_os("APPIMAGE").map(PathBuf::from),
            std::env::var_os("APPDIR").map(PathBuf::from),
        );
        if packaged() {
            install.kind = Kind::Packaged;
        }
        install
    }

    pub fn can_update(&self) -> bool {
        matches!(self.kind, Kind::Binary | Kind::MacApp | Kind::AppImage)
    }

    /// Whether the program's folder can be written - a new program put in
    /// place there - (a file made and removed again); None when it can.
    /// The program in place is no longer the one this program found at
    /// its start: another player (or a hand) put another there.
    pub fn replaced(&self) -> bool {
        self.seen.is_some() && seen(&self.target) != self.seen
    }

    pub fn unwritable(&self) -> Option<String> {
        let folder = self.target.parent()?;
        let probe = folder.join(format!(".axross-amp-update-{}", unique()));
        match create_new(&probe) {
            Ok(_) => {
                let _ = fs::remove_file(&probe);
                None
            }
            Err(e) => Some(t!(
                "update.unwritable",
                folder = folder.display().to_string(),
                error = e.to_string()
            )),
        }
    }

    /// Why this program is not updated here (None: it is).
    pub fn why_not(&self) -> Option<String> {
        match self.kind {
            Kind::Cargo => Some(t!("update.why_cargo")),
            Kind::Source => Some(t!("update.why_source")),
            Kind::Unsupported => Some(t!(
                "update.why_unsupported",
                os = self.os.to_string(),
                arch = self.arch.to_string()
            )),
            Kind::Packaged => Some(t!("update.why_packaged")),
            _ => None,
        }
    }
}

/// Whether *exe* lies in a cargo build folder of any name (a shared or
/// custom `CARGO_TARGET_DIR`): the profile's folder - where cargo keeps its
/// `.cargo-lock` - holds it, or its `deps` or `build` folder (the tests'
/// binaries) - review 13: only a folder named `target` was known, a
/// developer's build elsewhere was offered to be replaced by a release.
fn built_by_cargo(exe: &Path) -> bool {
    let profile = |dir: &Path| dir.join(".cargo-lock").is_file();
    if exe.parent().is_some_and(profile) {
        return true;
    }
    exe.ancestors().skip(1).take(5).any(|dir| {
        dir.file_name().is_some_and(|n| n == "deps" || n == "build")
            && dir.parent().is_some_and(profile)
    })
}

/// How the program at *exe* runs. *appimage* / *appdir*: the AppImage
/// runtime's `APPIMAGE` and `APPDIR` - an AppImage only when the program
/// runs from inside `APPDIR` and `APPIMAGE` names an absolute
/// `….AppImage` (a variable set by hand changes nothing).
pub fn detect(
    os: &'static str,
    arch: &'static str,
    exe: &Path,
    appimage: Option<PathBuf>,
    appdir: Option<PathBuf>,
) -> Install {
    let install = |kind, target: &Path| Install {
        kind,
        target: target.to_path_buf(),
        os,
        arch,
        seen: seen(target),
    };
    let parts: Vec<String> = exe
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let n = parts.len();
    // (a build in a source tree: target/debug, target/release, also
    // target/<triple>/release and the tests' target/debug/deps)
    let in_tree = (0..n.saturating_sub(1)).any(|i| {
        parts[i] == "target"
            && parts[i + 1..n - 1]
                .iter()
                .take(2)
                .any(|p| p == "debug" || p == "release")
    });
    if in_tree || built_by_cargo(exe) {
        return install(Kind::Source, exe);
    }
    if n >= 3 && parts[n - 3] == ".cargo" && parts[n - 2] == "bin" {
        return install(Kind::Cargo, exe);
    }
    let supported = matches!(
        (os, arch),
        ("linux", "x86_64") | ("macos", _) | ("windows", "x86_64")
    );
    if !supported {
        return install(Kind::Unsupported, exe);
    }
    if os == "linux"
        && let (Some(image), Some(dir)) = (appimage, appdir)
        // (from / on: absolute on Linux - and so also in the tests on any system)
        && image.has_root()
        && image.to_string_lossy().ends_with(".AppImage")
        && exe.starts_with(&dir)
    {
        return install(Kind::AppImage, &image);
    }
    if os == "macos"
        && n >= 4
        && parts[n - 2] == "MacOS"
        && parts[n - 3] == "Contents"
        && parts[n - 4].ends_with(".app")
    {
        return install(Kind::MacApp, exe);
    }
    install(Kind::Binary, exe)
}

/// The release file for *install* at *version* (None: none is fetched).
pub fn asset_name(install: &Install, version: Version) -> Option<String> {
    match (install.kind, install.os) {
        (Kind::AppImage, _) => Some(format!("axross-amp-{version}-x86_64.AppImage")),
        (Kind::Binary | Kind::MacApp, "macos") => {
            Some(format!("axross-amp-{version}-macos-universal"))
        }
        (Kind::Binary, "linux") => Some(format!("axross-amp-{version}-linux-x86_64")),
        (Kind::Binary, "windows") => Some(format!("axross-amp-{version}-windows-x64.exe")),
        _ => None,
    }
}

// --------------------------------------------------------------------------
// The network: https to GitHub only, redirects one by one
// --------------------------------------------------------------------------

/// One answer, redirects not followed.
pub struct Reply {
    pub status: u16,
    pub location: Option<String>,
    pub length: Option<u64>,
    pub body: Box<dyn Read + Send>,
}

/// What makes one request (the real one: [`Web`]; tests a fake GitHub).
pub trait Fetch: Send + Sync {
    fn get(&self, url: &str) -> Result<Reply, String>;
}

/// The host of an https URL that may be asked: one of [`ALLOWED_HOSTS`],
/// no user part, no port but 443.
pub fn allowed_url(url: &str) -> Result<&str, String> {
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| t!("update.err.not_https"))?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.contains('@') {
        return Err(t!("update.err.user_name"));
    }
    let host = match authority.rsplit_once(':') {
        Some((host, "443")) => host,
        Some(_) => return Err(t!("update.err.port")),
        None => authority,
    };
    ALLOWED_HOSTS
        .iter()
        .find(|h| h.eq_ignore_ascii_case(host))
        .copied()
        .ok_or_else(|| t!("update.err.not_github", host = clean_text(host, 80)))
}

/// Fetch *url* into *sink*: at most *max* bytes, redirects followed here
/// to allowed hosts only. Returns the bytes read.
pub fn fetch_into(
    fetch: &dyn Fetch,
    url: &str,
    max: u64,
    sink: &mut dyn FnMut(&[u8]) -> Result<(), String>,
    cancel: &AtomicBool,
) -> Result<u64, String> {
    let mut url = url.to_string();
    for _ in 0..=MAX_REDIRECTS {
        let host = allowed_url(&url)?.to_string();
        let reply = fetch.get(&url)?;
        if matches!(reply.status, 301 | 302 | 303 | 307 | 308) {
            url = reply
                .location
                .filter(|l| l.starts_with("https://"))
                .ok_or_else(|| t!("update.err.redirect", host = host.as_str()))?;
            continue;
        }
        match reply.status {
            200 => {}
            403 | 429 => {
                return Err(t!(
                    "update.err.refused",
                    host = host.as_str(),
                    status = reply.status
                ));
            }
            404 => return Err(t!("update.err.not_found", host = host.as_str())),
            status => {
                return Err(t!(
                    "update.err.answered",
                    host = host.as_str(),
                    status = status
                ));
            }
        }
        if reply.length.is_some_and(|n| n > max) {
            return Err(t!("update.err.larger", host = host.as_str(), max = max));
        }
        let mut body = reply.body;
        let mut buf = vec![0u8; CHUNK];
        let mut total = 0u64;
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(t!("update.err.cancelled"));
            }
            let n = body.read(&mut buf).map_err(|e| format!("{host}: {e}"))?;
            if n == 0 {
                return Ok(total);
            }
            total += n as u64;
            if total > max {
                return Err(t!("update.err.larger", host = host.as_str(), max = max));
            }
            sink(&buf[..n])?;
        }
    }
    Err(t!("update.err.redirects", max = MAX_REDIRECTS))
}

pub fn fetch_bytes(fetch: &dyn Fetch, url: &str, max: u64) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    fetch_into(
        fetch,
        url,
        max,
        &mut |chunk| {
            out.extend_from_slice(chunk);
            Ok(())
        },
        &AtomicBool::new(false),
    )?;
    Ok(out)
}

/// The network, through ureq: no redirect followed by it, https only,
/// time-outs on connect, answer and every read; the environment's proxy.
#[cfg(not(target_os = "android"))]
pub struct Web {
    agent: ureq::Agent,
}

#[cfg(not(target_os = "android"))]
impl Default for Web {
    fn default() -> Self {
        let config = crate::tls::trusted(ureq::Agent::config_builder())
            .https_only(true)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(20)))
            .timeout_per_read(Some(Duration::from_secs(30)))
            .user_agent(USER_AGENT)
            .build();
        Web {
            agent: ureq::Agent::new_with_config(config),
        }
    }
}

#[cfg(not(target_os = "android"))]
impl Fetch for Web {
    fn get(&self, url: &str) -> Result<Reply, String> {
        let mut request = self.agent.get(url);
        if url.starts_with("https://api.github.com/") {
            request = request
                .header("Accept", "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2022-11-28");
        }
        let response = request.call().map_err(|e| e.to_string())?;
        let header = |name: &str| {
            response
                .headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned)
        };
        let location = header("location");
        let length = header("content-length").and_then(|v| v.trim().parse().ok());
        let status = response.status().as_u16();
        Ok(Reply {
            status,
            location,
            length,
            body: Box::new(response.into_body().into_reader()),
        })
    }
}

/// This build has no network (Android: the app asks for no network
/// permission and updates come from its store or its releases' APK): every
/// request fails.
#[cfg(target_os = "android")]
#[derive(Default)]
pub struct Web;

#[cfg(target_os = "android")]
impl Fetch for Web {
    fn get(&self, _url: &str) -> Result<Reply, String> {
        Err(t!("update.err.no_network"))
    }
}

/// The latest release.
pub fn latest(fetch: &dyn Fetch) -> Result<Release, String> {
    parse_release(&fetch_bytes(fetch, LATEST_URL, MAX_API_BYTES)?)
}

// --------------------------------------------------------------------------
// The signature and the sums
// --------------------------------------------------------------------------

/// The points of small order (1, 2, 4 and 8) with the sign bit cleared:
/// libsodium's list, as axross-shared's release spec (R6) names them.
const SMALL_ORDER: [[u8; 32]; 5] = [
    // order 4 (the all-zero placeholder)
    [0; 32],
    // the identity (order 1)
    [
        1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    // order 8
    [
        0x26, 0xe8, 0x95, 0x8f, 0xc2, 0xb2, 0x27, 0xb0, 0x45, 0xc3, 0xf4, 0x89, 0xf2, 0xef, 0x98,
        0xf0, 0xd5, 0xdf, 0xac, 0x05, 0xd3, 0xc6, 0x33, 0x39, 0xb1, 0x38, 0x02, 0x88, 0x6d, 0x53,
        0xfc, 0x05,
    ],
    // order 8
    [
        0xc7, 0x17, 0x6a, 0x70, 0x3d, 0x4d, 0xd8, 0x4f, 0xba, 0x3c, 0x0b, 0x76, 0x0d, 0x10, 0x67,
        0x0f, 0x2a, 0x20, 0x53, 0xfa, 0x2c, 0x39, 0xcc, 0xc6, 0x4e, 0xc7, 0xfd, 0x77, 0x92, 0xac,
        0x03, 0x7a,
    ],
    // order 2
    [
        0xec, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0x7f,
    ],
];

/// Whether `key` must never verify anything (axross-shared's release spec,
/// R6): a point of small order whatever its sign bit (the all-zero
/// placeholder among them), or a non-canonical encoding (y, the low 255
/// bits, at least p = 2^255 - 19). With such a key anyone can make a
/// signature that ring accepts, without a private key.
pub fn weak_key(key: &[u8; 32]) -> bool {
    let mut y = *key;
    y[31] &= 0x7f;
    // (y >= p: the top byte 0x7f, the middle all 0xff, the first >= 0xed)
    let non_canonical = y[31] == 0x7f && y[1..31].iter().all(|b| *b == 0xff) && y[0] >= 0xed;
    non_canonical || SMALL_ORDER.contains(&y)
}

/// *signature* is a valid Ed25519 signature of *data* by one of *keys* -
/// never by a weak one ([`weak_key`]), which is skipped.
pub fn verify_signature(data: &[u8], signature: &[u8], keys: &[[u8; 32]]) -> Result<(), String> {
    if signature.len() as u64 != SIG_BYTES {
        return Err(t!(
            "update.err.sig_size",
            file = SIG_NAME,
            bytes = signature.len()
        ));
    }
    let usable: Vec<&[u8; 32]> = keys.iter().filter(|k| !weak_key(k)).collect();
    if usable.is_empty() {
        return Err(t!("update.err.no_key", file = SUMS_NAME));
    }
    let ok = usable.iter().any(|key| {
        ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, key)
            .verify(data, signature)
            .is_ok()
    });
    if ok {
        Ok(())
    } else {
        Err(t!("update.err.wrong_key", file = SUMS_NAME))
    }
}

/// `SHA256SUMS` (`<hex>  <name>` or `<hex> *<name>` lines).
pub fn parse_sums(text: &str) -> Result<HashMap<String, [u8; 32]>, String> {
    let mut sums = HashMap::new();
    for line in text.lines().take(MAX_SUMS_LINES + 1) {
        if sums.len() >= MAX_SUMS_LINES {
            return Err(t!("update.err.sums_long", file = SUMS_NAME));
        }
        if line.trim().is_empty() {
            continue;
        }
        let (digest, name) = line
            .split_once(' ')
            .ok_or_else(|| t!("update.err.sums_no_name", file = SUMS_NAME))?;
        let name = name
            .strip_prefix(' ')
            .or_else(|| name.strip_prefix('*'))
            .unwrap_or(name);
        let digest = hex32(digest).ok_or_else(|| t!("update.err.sums_no_sum", file = SUMS_NAME))?;
        if !plain_name(name) {
            return Err(t!("update.err.sums_plain", file = SUMS_NAME));
        }
        if sums.insert(name.to_string(), digest).is_some() {
            return Err(t!("update.err.sums_twice", file = SUMS_NAME));
        }
    }
    Ok(sums)
}

// --------------------------------------------------------------------------
// Download, install
// --------------------------------------------------------------------------

/// The new program, checked, beside the old one (or in the cache folder).
#[derive(Clone, Debug)]
pub struct Downloaded {
    pub path: PathBuf,
    pub sha256: [u8; 32],
    pub version: Version,
    pub target: PathBuf,
    /// Beside the program: [`install`] can put it in place.
    pub in_place: bool,
    /// The program in place as this one found it ([`Install::seen`]).
    pub seen: Option<(u64, Option<std::time::SystemTime>)>,
}

/// The new program in place.
#[derive(Clone, Debug)]
pub struct Installed {
    pub path: PathBuf,
    pub previous: PathBuf,
    pub sha256: [u8; 32],
    pub version: Version,
}

fn sha256_of(path: &Path) -> std::io::Result<[u8; 32]> {
    let mut file = File::open(path)?;
    let mut context = Context::new(&SHA256);
    let mut buf = vec![0u8; CHUNK];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        context.update(&buf[..n]);
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(context.finish().as_ref());
    Ok(out)
}

fn unique() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let mut bytes = [0u8; 6];
    if ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut bytes).is_err() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        bytes.copy_from_slice(&nanos.to_le_bytes()[..6]);
    }
    format!("{}-{}", std::process::id(), hex(&bytes))
}

/// The cache folder for a program that cannot be put in place.
pub fn cache_dir() -> PathBuf {
    // (no cache folder: the user's own under the temporary one)
    dirs::cache_dir()
        .map_or_else(
            || crate::private_dir::private_temp("axross-amp"),
            |d| d.join("axross-amp"),
        )
        .join("update")
}

/// Fetch, check and keep the program of *release* for *install*: the
/// signature first, then the entry, the size and the SHA-256 (see the
/// module's text). *progress(done, total)* for the bar; *cancel* stops it.
/// Nothing is left behind when a check fails.
#[allow(clippy::too_many_arguments)]
pub fn download(
    release: &Release,
    install: &Install,
    current: Version,
    fetch: &dyn Fetch,
    keys: &[[u8; 32]],
    cache: &Path,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<Downloaded, String> {
    if release.version <= current {
        return Err(t!(
            "update.err.not_newer",
            version = release.version.to_string(),
            current = current.to_string()
        ));
    }
    if let Some(why) = install.why_not() {
        return Err(why);
    }
    let name = asset_name(install, release.version).ok_or_else(|| t!("update.err.no_file_for"))?;
    let asset = release
        .asset(&name)
        .ok_or_else(|| t!("update.err.lacks", name = name.as_str()))?;
    let (sums_asset, sig_asset) = match (release.asset(SUMS_NAME), release.asset(SIG_NAME)) {
        (Some(s), Some(g)) => (s, g),
        _ => return Err(t!("update.err.unsigned", file = SIG_NAME)),
    };
    let signature = fetch_bytes(fetch, &sig_asset.url, SIG_BYTES)?;
    let sums = fetch_bytes(fetch, &sums_asset.url, MAX_SUMS_BYTES)?;
    verify_signature(&sums, &signature, keys)?;
    let sums = parse_sums(
        std::str::from_utf8(&sums).map_err(|_| t!("update.err.not_text", file = SUMS_NAME))?,
    )?;
    let expected = *sums.get(&name).ok_or_else(|| {
        t!(
            "update.err.no_entry",
            file = SUMS_NAME,
            name = name.as_str()
        )
    })?;
    if asset.digest.is_some_and(|d| d != expected) {
        return Err(t!("update.err.digest", name = name.as_str()));
    }
    if asset.size == 0 || asset.size > MAX_ASSET_BYTES {
        return Err(t!(
            "update.err.size",
            name = name.as_str(),
            bytes = asset.size,
            max = MAX_ASSET_BYTES
        ));
    }
    // (the cache folder and the one it is in the user's own, no link in
    // their place - made so, or refused when another user's: nothing in it
    // is used or written then)
    let private_cache = || crate::private_dir::make_private_subdir(cache);
    // (the folder cannot be written and the checked file is in the cache
    // already: kept, not fetched again at every start - review 16, M5)
    let cached = cache.join(&name);
    if install.unwritable().is_some()
        && private_cache().is_ok()
        && fs::symlink_metadata(&cached).is_ok_and(|m| m.file_type().is_file())
        && sha256_of(&cached).is_ok_and(|d| d == expected)
    {
        return Ok(Downloaded {
            path: cached,
            sha256: expected,
            version: release.version,
            target: install.target.clone(),
            in_place: false,
            seen: install.seen,
        });
    }
    // beside the program (one rename puts it in place), else the cache
    let folder = install
        .target
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let temp_name = format!(".axross-amp-update-{}", unique());
    let (path, mut file, in_place) = match create_new(&folder.join(&temp_name)) {
        Ok(file) => (folder.join(&temp_name), file, true),
        Err(_) => {
            // (the download is run after its check: no one else may change
            // it in between)
            private_cache().map_err(|e| format!("{}: {e}", cache.display()))?;
            let path = cache.join(&temp_name);
            let file = create_new(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            (path, file, false)
        }
    };
    let result = (|| -> Result<[u8; 32], String> {
        let mut context = Context::new(&SHA256);
        let mut done = 0u64;
        let total = asset.size;
        let got = fetch_into(
            fetch,
            &asset.url,
            asset.size,
            &mut |chunk| {
                context.update(chunk);
                file.write_all(chunk).map_err(|e| e.to_string())?;
                done += chunk.len() as u64;
                progress(done, total);
                Ok(())
            },
            cancel,
        )?;
        if got != asset.size {
            return Err(t!(
                "update.err.short",
                name = name.as_str(),
                got = got,
                size = asset.size
            ));
        }
        let mut digest = [0u8; 32];
        digest.copy_from_slice(context.finish().as_ref());
        if digest != expected {
            return Err(t!("update.err.sha", name = name.as_str()));
        }
        file.sync_all().map_err(|e| e.to_string())?;
        Ok(digest)
    })();
    drop(file);
    let sha256 = match result {
        Ok(d) => d,
        Err(e) => {
            let _ = fs::remove_file(&path);
            return Err(e);
        }
    };
    let (path, in_place) = if in_place {
        (path, true)
    } else {
        // (a name of its own in the cache: the user takes it from there)
        let named = cache.join(&name);
        let _ = fs::remove_file(&named);
        fs::rename(&path, &named).map_err(|e| {
            let _ = fs::remove_file(&path);
            e.to_string()
        })?;
        (named, false)
    };
    executable(&path, &install.target);
    Ok(Downloaded {
        path,
        sha256,
        version: release.version,
        target: install.target.clone(),
        in_place,
        seen: install.seen,
    })
}

fn create_new(path: &Path) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

/// The old program's mode (rwxr-xr-x when there is none).
fn executable(path: &Path, like: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // (the old one's read and run bits, never more than rwxr-xr-x; the
        // owner may always run it)
        let mode = fs::metadata(like)
            .map(|m| m.permissions().mode() & 0o755)
            .unwrap_or(0o755)
            | 0o700;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode));
    }
    #[cfg(not(unix))]
    let _ = (path, like);
}

/// The old program's name with `.previous`.
pub fn previous_of(target: &Path) -> PathBuf {
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(".previous");
    target.with_file_name(name)
}

/// What the new program's `--self-test` says when it can run here.
pub fn self_test_answer(version: Version) -> String {
    format!("axross-amp {version} ok")
}

/// The new program run once before it replaces this one (review 13: it
/// never was - a release that cannot start on this system, a raised glibc
/// floor or a library missing, left a broken player): `--self-test` must
/// say [`self_test_answer`] within [`SELF_TEST_SECS`].
pub fn self_test(path: &Path, version: Version) -> Result<(), String> {
    let mut command = std::process::Command::new(path);
    // (the new program as it starts by itself: none of this one's
    // offload - review of 0.17.1, L8)
    crate::offload::helper(&mut command);
    command
        .arg("--self-test")
        .env(NO_CHECK_ENV, "1")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    // (a group of its own: what it starts ends with it)
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command
        .spawn()
        .map_err(|e| t!("update.err.cannot_run", error = e.to_string()))?;
    // (its output read as it comes, on threads of their own, the first
    // 64 KB kept: unread, a program saying more than a pipe holds blocked
    // and was judged dead; read after it ended, a child of it holding the
    // pipe kept the reading - and the update - waiting past the bound for
    // good: review 16, L5)
    let reader = |pipe: Option<Box<dyn Read + Send>>| {
        let (tx, rx) = std::sync::mpsc::channel();
        if let Some(mut pipe) = pipe {
            std::thread::spawn(move || {
                let mut kept = Vec::new();
                let mut buf = [0u8; 4096];
                while let Ok(n) = pipe.read(&mut buf) {
                    if n == 0 {
                        break;
                    }
                    if kept.len() < 64 << 10 {
                        kept.extend_from_slice(&buf[..n.min((64 << 10) - kept.len())]);
                        // (the answer is a line: sent as it is complete)
                        let _ = tx.send(kept.clone());
                    }
                }
                let _ = tx.send(kept);
            });
        }
        rx
    };
    let out = reader(
        child
            .stdout
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    );
    let err = reader(
        child
            .stderr
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    );
    let end = std::time::Instant::now() + std::time::Duration::from_secs(SELF_TEST_SECS);
    let kill_group = |child: &mut std::process::Child| {
        #[cfg(unix)]
        // SAFETY: a signal to the process group the child leads (its own,
        // made at its spawn); no memory is touched.
        unsafe {
            libc::kill(-(child.id() as i32), libc::SIGKILL);
        }
        let _ = child.kill();
        let _ = child.wait();
    };
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if std::time::Instant::now() < end => {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Ok(None) => {
                kill_group(&mut child);
                return Err(t!("update.err.no_answer", secs = SELF_TEST_SECS));
            }
            Err(e) => {
                kill_group(&mut child);
                return Err(e.to_string());
            }
        }
    };
    // (what it said: the latest of each pipe, waited for a moment at most -
    // a child it left may hold the pipe open; then its group ended)
    let said = |rx: std::sync::mpsc::Receiver<Vec<u8>>| {
        let mut text = Vec::new();
        let until = std::time::Instant::now() + std::time::Duration::from_millis(500);
        while let Some(left) = until.checked_duration_since(std::time::Instant::now()) {
            match rx.recv_timeout(left) {
                Ok(t) => text = t,
                Err(_) => break,
            }
        }
        String::from_utf8_lossy(&text).into_owned()
    };
    let out = said(out);
    let err = said(err);
    #[cfg(unix)]
    // SAFETY: as above - the child's own group, a signal only.
    unsafe {
        libc::kill(-(child.id() as i32), libc::SIGKILL);
    }
    if status.success() && out.trim() == self_test_answer(version) {
        return Ok(());
    }
    let said = err
        .lines()
        .chain(out.lines())
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .chars()
        .take(200)
        .collect::<String>();
    Err(if said.is_empty() {
        t!("update.err.no_start", status = status.to_string())
    } else {
        t!(
            "update.err.no_start_said",
            status = status.to_string(),
            said = said
        )
    })
}

/// The longest the new program's self-test may take.
pub const SELF_TEST_SECS: u64 = 20;

/// Put *downloaded* in place of the program: checked once more, run once
/// (`test`: [`self_test`]), the old program kept as `<name>.previous`, one
/// rename.
pub fn install(
    downloaded: &Downloaded,
    test: impl Fn(&Path, Version) -> Result<(), String>,
) -> Result<Installed, String> {
    if !downloaded.in_place {
        return Err(t!(
            "update.err.unwritable_new",
            path = downloaded.path.display().to_string()
        ));
    }
    if sha256_of(&downloaded.path).map_err(|e| e.to_string())? != downloaded.sha256 {
        let _ = fs::remove_file(&downloaded.path);
        return Err(t!("update.err.changed_download"));
    }
    let target = &downloaded.target;
    // (one player at a time puts a program in place)
    let _lock = Lock::take(target)?;
    if downloaded.seen.is_some() && seen(target) != downloaded.seen {
        let _ = fs::remove_file(&downloaded.path);
        return Err(t!(
            "update.err.changed_target",
            path = target.display().to_string()
        ));
    }
    if let Err(why) = test(&downloaded.path, downloaded.version) {
        let _ = fs::remove_file(&downloaded.path);
        // (never put in place by itself again: review 16, M4)
        refuse(target, downloaded.version);
        return Err(t!(
            "update.err.not_installed",
            version = downloaded.version.to_string(),
            why = why
        ));
    }
    let previous = previous_of(target);
    let fail = |e: std::io::Error| {
        let _ = fs::remove_file(&downloaded.path);
        format!("{}: {e}", target.display())
    };
    // (`.previous` a file, or a link - removed itself, never followed: a
    // link's file was overwritten by the copy below - review 16, L4; a
    // folder of that name is not ours to remove)
    match fs::symlink_metadata(&previous) {
        Ok(m) if m.is_dir() => {
            let _ = fs::remove_file(&downloaded.path);
            return Err(t!(
                "update.err.folder_in_way",
                path = previous.display().to_string()
            ));
        }
        Ok(_) => {
            let _ = fs::remove_file(&previous);
        }
        Err(_) => {}
    }
    #[cfg(not(windows))]
    {
        // the old one stays under .previous (a hard link: the same file;
        // else a copy made under a name of its own, then renamed)
        if fs::hard_link(target, &previous).is_err() {
            let temp = target.with_file_name(format!(".axross-amp-update-{}", unique()));
            let copied = create_new(&temp).and_then(|mut to| {
                let mut from = File::open(target)?;
                std::io::copy(&mut from, &mut to)?;
                to.sync_all()
            });
            if let Err(e) = copied.and_then(|_| fs::rename(&temp, &previous)) {
                let _ = fs::remove_file(&temp);
                return Err(fail(e));
            }
            executable(&previous, target);
        }
        fs::rename(&downloaded.path, target).map_err(fail)?;
    }
    #[cfg(windows)]
    {
        // (a running program may be renamed, not overwritten)
        fs::rename(target, &previous).map_err(fail)?;
        if let Err(e) = fs::rename(&downloaded.path, target) {
            let _ = fs::rename(&previous, target);
            return Err(fail(e));
        }
    }
    if let Some(folder) = target.parent()
        && let Ok(dir) = File::open(folder)
    {
        let _ = dir.sync_all();
    }
    Ok(Installed {
        path: target.clone(),
        previous,
        sha256: downloaded.sha256,
        version: downloaded.version,
    })
}

/// The new program has run [`KEEP_PREVIOUS_SECS`] (not only drawn its
/// first frame): the old one (`.previous`) goes. Not a link, not a folder -
/// a regular file of that name only.
pub fn cleanup_previous(target: &Path) {
    let previous = previous_of(target);
    if fs::symlink_metadata(&previous).is_ok_and(|m| m.file_type().is_file()) {
        let _ = fs::remove_file(&previous);
    }
}

/// How long the new program runs before the old one (`.previous`) goes.
pub const KEEP_PREVIOUS_SECS: u64 = 60;

/// Leftovers of a download that ended with its program (a closed window, a
/// crash): `.axross-amp-update-*` in `folder` an hour old (review 13: up
/// to 512 MiB each, kept for good).
pub fn cleanup_downloads(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if !name.to_string_lossy().starts_with(".axross-amp-update-") {
            continue;
        }
        let old = entry
            .metadata()
            .ok()
            .filter(|m| m.file_type().is_file())
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > std::time::Duration::from_secs(3600));
        if old {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// The arguments the new program is started with: it waits for this one's
/// name on the session bus and takes it when this one ends (with
/// `--new-instance` it took a name of its own and the next file opened
/// from the file manager started a second player - review 13).
pub const RESTART_ARGS: [&str; 1] = ["--after-update"];

/// Start the program at *path* when it is still the file checked, and
/// watch its start for up to *wait*: Ok once its window is up (or it still
/// runs after *wait*), Err when it ended before - then [`roll_back`]. The
/// caller closes this one after Ok.
pub fn restart(path: &Path, sha256: &[u8; 32], wait: std::time::Duration) -> Result<(), String> {
    if sha256_of(path).map_err(|e| e.to_string())? != *sha256 {
        return Err(t!("update.err.changed_new"));
    }
    let mut command = std::process::Command::new(path);
    // (the new program decides on the dedicated GPU by itself, and its
    // first start is watched: not "started again without it" - review of
    // 0.17.1, M3)
    crate::offload::helper(&mut command);
    command
        .args(RESTART_ARGS)
        .stdin(std::process::Stdio::null());
    let mut ready = crate::detach::ready_pipe(&mut command);
    let child = command.spawn();
    if let Some(r) = ready.as_mut() {
        r.spawned();
    }
    let mut child = child.map_err(|e| format!("{}: {e}", path.display()))?;
    // its word once its window is up; without one, a while of it running
    let watch = match ready.map(|r| r.wait(wait)) {
        Some(crate::detach::Readiness::Up | crate::detach::Readiness::Starting) => return Ok(()),
        Some(crate::detach::Readiness::Ended) => std::time::Duration::from_secs(2),
        None => wait,
    };
    let end = std::time::Instant::now() + watch;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return Err(t!("update.err.ended", status = status.to_string()));
            }
            Ok(None) if std::time::Instant::now() < end => {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            _ => return Ok(()),
        }
    }
}

/// The old program (`.previous`) put back in place of the new one, which
/// did not start.
pub fn roll_back(installed: &Installed) -> Result<(), String> {
    // (never put in place by itself again: review 16, M4)
    refuse(&installed.path, installed.version);
    if !fs::symlink_metadata(&installed.previous).is_ok_and(|m| m.file_type().is_file()) {
        return Err(t!(
            "update.err.missing",
            path = installed.previous.display().to_string()
        ));
    }
    crate::fspath::rename_over(&installed.previous, &installed.path)
        .map_err(|e| format!("{}: {e}", installed.path.display()))
}

/// `<name>` with a suffix (beside the program).
fn beside(target: &Path, suffix: &str) -> PathBuf {
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    target.with_file_name(name)
}

/// The releases that did not start here (`<name>.refused`, beside the
/// program: a version a line): never put in place by themselves again.
pub fn refused_of(target: &Path) -> PathBuf {
    beside(target, ".refused")
}

/// *version* noted as one that did not start here (its self-test failed,
/// or it ended at its start and the old program was put back).
pub fn refuse(target: &Path, version: Version) {
    if refused(target).contains(&version) {
        return;
    }
    let path = refused_of(target);
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(file, "{version}");
    }
}

/// The versions noted by [`refuse`].
pub fn refused(target: &Path) -> Vec<Version> {
    let mut text = String::new();
    if let Ok(file) = File::open(refused_of(target)) {
        let _ = file.take(64 << 10).read_to_string(&mut text);
    }
    text.lines().filter_map(Version::parse).collect()
}

/// One player at a time putting a program in place: `<name>.update-lock`,
/// made new (one left by a player that ended meanwhile, ten minutes old,
/// is taken over), removed when dropped.
struct Lock(PathBuf);

impl Lock {
    fn take(target: &Path) -> Result<Lock, String> {
        let path = beside(target, ".update-lock");
        for _ in 0..2 {
            match create_new(&path) {
                Ok(_) => return Ok(Lock(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    let stale = fs::symlink_metadata(&path)
                        .ok()
                        .filter(|m| m.is_file())
                        .and_then(|m| m.modified().ok())
                        .and_then(|t| t.elapsed().ok())
                        .is_some_and(|age| age > Duration::from_secs(600));
                    if !stale {
                        return Err(t!("update.err.busy"));
                    }
                    let _ = fs::remove_file(&path);
                }
                Err(e) => return Err(format!("{}: {e}", path.display())),
            }
        }
        Err(t!("update.err.busy"))
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// The new program's first start, watched: `<name>.first-start` says the
/// version put in place and whether its first start has begun. Written when
/// a program is put in place; at the start of a program of that version,
/// "installed" becomes "starting"; the first frame drawn removes it
/// ([`first_start_done`]). A start that finds "starting" of its own version
/// follows one that never drew its window: the old program is put back
/// (review 16, M4 - an update put in place by itself ran at the next start
/// with nothing watching).
pub fn first_start_of(target: &Path) -> PathBuf {
    beside(target, ".first-start")
}

/// The marker for *installed*'s first start.
pub fn mark_first_start(installed: &Installed) {
    let _ = fs::write(
        first_start_of(&installed.path),
        format!("{}\ninstalled\n", installed.version),
    );
}

/// What a program's start found of its first start.
#[derive(Debug, PartialEq, Eq)]
pub enum FirstStart {
    /// Nothing to watch.
    None,
    /// This is the first start of a program put in place: watched.
    Watched,
    /// The first start before this one never drew its window: the old
    /// program is back in place (and this version refused) - it is to run
    /// instead.
    RolledBack(PathBuf),
}

/// At the start of the program at *target* (version *current*): see
/// [`first_start_of`].
pub fn first_start(target: &Path, current: Version) -> FirstStart {
    let marker = first_start_of(target);
    let Ok(text) = fs::read_to_string(&marker) else {
        return FirstStart::None;
    };
    let mut lines = text.lines();
    let version = lines.next().and_then(Version::parse);
    let state = lines.next().unwrap_or("");
    if version != Some(current) {
        // (another version runs: the marker is not this one's)
        let _ = fs::remove_file(&marker);
        return FirstStart::None;
    }
    if state == "installed" {
        let _ = fs::write(&marker, format!("{current}\nstarting\n"));
        return FirstStart::Watched;
    }
    let _ = fs::remove_file(&marker);
    let previous = previous_of(target);
    if !fs::symlink_metadata(&previous).is_ok_and(|m| m.file_type().is_file()) {
        return FirstStart::None;
    }
    refuse(target, current);
    match crate::fspath::rename_over(&previous, target) {
        Ok(()) => FirstStart::RolledBack(target.to_path_buf()),
        Err(_) => FirstStart::None,
    }
}

/// The first frame drawn: the first start went well.
pub fn first_start_done(target: &Path) {
    let marker = first_start_of(target);
    if fs::read_to_string(&marker).is_ok_and(|t| t.lines().nth(1) == Some("starting")) {
        let _ = fs::remove_file(&marker);
    }
}

/// How the updates are looked for (Options): not at all, said when one is
/// out (the default), or fetched, checked and put in place by themselves -
/// never a restart: the new version runs from the next start, or at once
/// when asked (*Restart now*).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateMode {
    /// The default: nothing goes out before the user answered the question
    /// (src/update_ui.rs).
    Ask,
    Off,
    Notify,
    Install,
}

impl UpdateMode {
    pub const ALL: [UpdateMode; 4] = [
        UpdateMode::Ask,
        UpdateMode::Off,
        UpdateMode::Notify,
        UpdateMode::Install,
    ];

    pub fn key(self) -> &'static str {
        match self {
            UpdateMode::Ask => "ask",
            UpdateMode::Off => "off",
            UpdateMode::Notify => "notify",
            UpdateMode::Install => "install",
        }
    }

    pub fn from_key(key: &str) -> Option<UpdateMode> {
        UpdateMode::ALL.into_iter().find(|m| m.key() == key)
    }

    /// The entry's words in the language in use.
    pub fn text(self) -> String {
        match self {
            UpdateMode::Ask => t!("update.mode_ask"),
            UpdateMode::Off => t!("update.mode_off"),
            UpdateMode::Notify => t!("update.mode_notify"),
            UpdateMode::Install => t!("update.mode_install"),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            UpdateMode::Ask => "Ask first",
            UpdateMode::Off => "Off",
            UpdateMode::Notify => "Say when one is out",
            UpdateMode::Install => "Download and install by themselves",
        }
    }
}

/// How often the updates are looked for while the player runs (and at
/// its start).
pub const CHECK_EVERY: Duration = Duration::from_secs(24 * 3600);
/// After a check that could not be made (no network, a metered one, an
/// error): looked for again this much later.
pub const CHECK_AGAIN: Duration = Duration::from_secs(3600);

/// Whether a check is due: at the start (none made yet), then every
/// [`CHECK_EVERY`] after the last one; [`CHECK_AGAIN`] after one that
/// could not be made.
pub fn check_due(since_last: Option<Duration>, last_failed: bool) -> bool {
    match since_last {
        None => true,
        Some(d) if last_failed => d >= CHECK_AGAIN,
        Some(d) => d >= CHECK_EVERY,
    }
}

/// What the system says of the network (NetworkManager, where there is one).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Network {
    /// No connection to the internet known (None: not said).
    pub offline: Option<bool>,
    /// Paid by the amount (a phone's hotspot, a mobile line).
    pub metered: Option<bool>,
}

/// Whether the background checks and downloads may use the network: not
/// when it is said to be offline or metered (a check asked for by hand is
/// always made).
pub fn network_allows(net: Network) -> bool {
    net.offline != Some(true) && net.metered != Some(true)
}

/// What NetworkManager says (Linux; nothing elsewhere or without it):
/// `Connectivity` (1: none) and `Metered` (1 yes, 3 guessed yes).
pub fn network() -> Network {
    #[cfg(target_os = "linux")]
    {
        let ask = || -> Option<Network> {
            let conn = zbus::blocking::Connection::system().ok()?;
            let proxy = zbus::blocking::Proxy::new(
                &conn,
                "org.freedesktop.NetworkManager",
                "/org/freedesktop/NetworkManager",
                "org.freedesktop.NetworkManager",
            )
            .ok()?;
            let connectivity: Option<u32> = proxy.get_property("Connectivity").ok();
            let metered: Option<u32> = proxy.get_property("Metered").ok();
            Some(Network {
                offline: connectivity.map(|c| c == 1),
                metered: metered.map(|m| m == 1 || m == 3),
            })
        };
        ask().unwrap_or_default()
    }
    #[cfg(not(target_os = "linux"))]
    {
        Network::default()
    }
}

/// Whether the start check may run: the setting, unless
/// [`NO_CHECK_ENV`] says no.
pub fn start_check_allowed(setting: bool, env: Option<&str>) -> bool {
    let off = env.is_some_and(|v| {
        ["1", "true", "yes", "on"].contains(&v.trim().to_ascii_lowercase().as_str())
    });
    setting && !off
}

#[cfg(test)]
mod tests;
