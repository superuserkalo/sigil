//! CompLock: jcStani and HoppCX's performance and competitive pack for Deadlock
//! (<https://deadlockconfig.com>), set up natively.
//!
//! # Source
//!
//! CompLock publishes one signed list of its parts, `pack-data.json`, with an Ed25519
//! signature beside it (`fetch`). The list names every part, its variants, the
//! `gameinfo.gi` lines each one sets, CompLock's own measured FPS numbers, and each mod file
//! with its size, CRC-32 and SHA-256. The files are served from `deadlockconfig.com/dl/pack/`
//! as raw DEFLATE. Sigil downloads the list when the player opens CompLock and the files only
//! when the player applies or updates; nothing of CompLock's is bundled or hosted by Sigil.
//!
//! # What is written
//!
//! - Each chosen mod file is checked (size, CRC-32, SHA-256, VPK header) and installed through
//!   the ordinary install pipeline (`install::plan_install`, `apply_install_with`) into a free
//!   addon slot, CompLock's own slot number first. It is then an ordinary installed mod: load
//!   order, overlaps, profiles and the trash all apply. The library marks it `complock`.
//! - CompLock's `gameinfo.gi` lines are built from its template the way its own Pack Builder
//!   builds them (`gameinfo_text`), then diffed against the stock file and written by the
//!   Performance writer as the catalog config `complock` (`performance::apply_config`). So the
//!   lines are tagged, removed exactly, and put back after a game update resets the file.
//! - `state.json` under the app data directory records what was installed, so Update and
//!   Turn off know which slots are CompLock's.
//!
//! Every function here that changes the game install is called only from a player's press in
//! the app. No agent tool calls this module.

pub mod fetch;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::error::{Error, Result};
use crate::performance::{self, Applied, Options, catalog};
use crate::util::write_atomic;

pub use fetch::{Http, Remote};

/// The catalog id CompLock's `gameinfo.gi` lines are written under.
pub const ID: &str = catalog::COMPLOCK_ID;
pub const NAME: &str = "CompLock";
pub const AUTHORS: &str = "jcStani and HoppCX";
pub const SITE: &str = "https://deadlockconfig.com";
pub const KOFI: &str = "https://ko-fi.com/deadlockconfig";
pub const CHANGELOG: &str = "https://deadlockconfig.com/docs/changelog/";
pub const BENCHMARKS: &str = "https://deadlockconfig.com/docs/benchmarks/";
/// `ModMeta::source` for the slots Sigil installed from CompLock.
pub const LIBRARY_SOURCE: &str = "complock";
/// The base part that carries CompLock's engine settings and the field of view.
pub const ENGINE_PART: &str = "gameinfo";
/// The newest `app_min` this module understands. A list that asks for more changed shape.
pub const KNOWN_APP_MIN: u64 = 4;
/// The largest mod file accepted (CompLock's largest, Cloth off, is 128 MB).
pub const MAX_PAK_BYTES: u64 = 512 * 1024 * 1024;

const STATE_DIR: &str = "complock";
const STATE_FILE: &str = "state.json";
/// The comment CompLock's own builder puts above lines it adds.
const ADDED_HEADER: &str = "// CompLock Pack Builder";

// --- the list ------------------------------------------------------------------

/// CompLock's own measured numbers for a part, as published. Never computed by Sigil.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fps {
    /// Average FPS change, such as `+7.7%`.
    pub avg: Option<String>,
    /// 1% low FPS change.
    pub low: Option<String>,
    /// What it was measured against, such as `over the stock HUD`.
    pub vs: Option<String>,
}

impl Fps {
    fn read(value: &Value) -> Fps {
        let field = |key: &str| {
            value
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty() && *s != "\u{2014}" && *s != "-")
                .map(str::to_string)
        };
        Fps {
            avg: field("avg"),
            low: field("low"),
            vs: field("vs"),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.avg.is_none() && self.low.is_none()
    }

    /// `+7.7% average, +5.1% 1% low`, or empty when CompLock published no number.
    pub fn line(&self) -> String {
        let mut parts = Vec::new();
        if let Some(avg) = &self.avg {
            parts.push(format!("{avg} average"));
        }
        if let Some(low) = &self.low {
            parts.push(format!("{low} 1% low"));
        }
        parts.join(", ")
    }
}

/// One variant of a part (HUD++ damage numbers, Particle Pruning tracers).
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    pub id: String,
    pub title: String,
    pub text: String,
    pub fps: Fps,
    pub default: bool,
    /// The mod file this variant uses, when it names one.
    pub pak: Option<String>,
    /// The key into the part's `variants`, when the variant swaps the part's file that way.
    pub flag: Option<String>,
    pub gameinfo: Vec<(String, String)>,
    /// Lines this variant comments out.
    pub gameinfo_off: Vec<String>,
}

/// One part of the pack: a base part (HUD++, the engine settings) or an option.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub id: String,
    pub title: String,
    pub text: String,
    /// `By HoppCX and jcStani`, as CompLock credits the part.
    pub by: Option<String>,
    pub group: Option<String>,
    /// A base part (listed first on CompLock's site).
    pub base: bool,
    /// On in CompLock's own default pack.
    pub on: bool,
    pub fps: Fps,
    pub warn: Option<String>,
    /// When CompLock last changed this part, yyyy-mm-dd.
    pub updated: Option<String>,
    /// The part's changelog entry on deadlockconfig.com.
    pub changelog: Option<String>,
    pub choice_label: Option<String>,
    pub choices: Vec<Choice>,
    pub paks: Vec<String>,
    pub variants: BTreeMap<String, String>,
    pub gameinfo: Vec<(String, String)>,
    pub gameinfo_off: Vec<String>,
    /// Lines set while the part is off.
    pub gameinfo_else: Vec<(String, String)>,
    pub fov: Option<Fov>,
}

impl Part {
    pub fn default_choice(&self) -> Option<&Choice> {
        self.choices.iter().find(|c| c.default).or_else(|| self.choices.first())
    }

    pub fn choice(&self, id: Option<&str>) -> Option<&Choice> {
        id.and_then(|id| self.choices.iter().find(|c| c.id == id))
            .or_else(|| self.default_choice())
    }

    /// Whether the part installs a mod file with `choice`.
    pub fn ships_files(&self) -> bool {
        !self.paks.is_empty() || self.choices.iter().any(|c| c.pak.is_some())
    }

    /// Whether the part writes `gameinfo.gi` lines.
    pub fn sets_gameinfo(&self) -> bool {
        !self.gameinfo.is_empty()
            || self.fov.is_some()
            || self.choices.iter().any(|c| !c.gameinfo.is_empty() || !c.gameinfo_off.is_empty())
    }
}

/// The field of view CompLock offers through `r_aspectratio`.
#[derive(Debug, Clone, PartialEq)]
pub struct Fov {
    pub cvar: String,
    pub default: String,
    pub from: f64,
    pub to: f64,
    pub by: f64,
}

/// The value for the screen's own shape: the game's stock field of view.
pub const FOV_STOCK: &str = "0";

impl Fov {
    /// Every value CompLock offers, stock first, then `from` to `to` in steps of `by`.
    pub fn values(&self) -> Vec<String> {
        let mut out = vec![FOV_STOCK.to_string()];
        if self.by > 0.0 && self.to >= self.from {
            let steps = ((self.to - self.from) / self.by).round() as i64;
            for step in 0..=steps.min(200) {
                out.push(format!("{:.2}", self.from + step as f64 * self.by));
            }
        }
        out
    }

    /// Whether `value` is one CompLock offers.
    pub fn allows(&self, value: &str) -> bool {
        self.values().iter().any(|v| v == value)
    }

    /// Degrees across for an `r_aspectratio` value, as deadlockconfig.com shows it: stock (0) is
    /// a 16:9 screen's 106.
    pub fn degrees(value: &str) -> Option<u32> {
        let ratio: f64 = value.trim().parse().ok()?;
        let ratio = if ratio <= 0.0 { 16.0 / 9.0 } else { ratio };
        Some((2.0 * (0.75 * ratio).atan()).to_degrees().round() as u32)
    }
}

/// One file of a mod: `pakNN_dir.vpk` and, for a split mod, its numbered parts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Piece {
    /// The file name inside CompLock's pack, `pak07_dir.vpk`.
    pub name: String,
    pub size: u64,
    pub crc: u32,
    pub sha256: String,
    /// The compressed size, all URLs together.
    pub csize: u64,
    /// One DEFLATE stream, split over these URLs in order.
    pub urls: Vec<String>,
}

/// One mod file CompLock ships, keyed by its pack name (`hud.vpk`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PakFile {
    pub key: String,
    /// The slot CompLock's own installer uses.
    pub num: u16,
    pub title: String,
    pub pieces: Vec<Piece>,
}

impl PakFile {
    /// The directory file, the one the game loads.
    pub fn dir(&self) -> Option<&Piece> {
        self.pieces
            .iter()
            .find(|p| p.name.ends_with("_dir.vpk"))
            .or_else(|| self.pieces.first())
    }

    /// A stable fingerprint of the whole file set.
    pub fn sha(&self) -> String {
        if self.pieces.len() == 1 {
            return self.pieces[0].sha256.clone();
        }
        let mut hasher = Sha256::new();
        for piece in &self.pieces {
            hasher.update(piece.sha256.as_bytes());
        }
        hex(&hasher.finalize())
    }

    pub fn size(&self) -> u64 {
        self.pieces.iter().map(|p| p.size).sum()
    }

    pub fn download_size(&self) -> u64 {
        self.pieces.iter().map(|p| p.csize).sum()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupInfo {
    pub id: String,
    pub title: String,
    pub text: String,
}

/// CompLock's list, parsed and checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Manifest {
    /// Goes up with every list CompLock publishes.
    pub revision: u64,
    /// The game build the list was made for.
    pub game: String,
    /// CompLock's whole `gameinfo.gi`, the template its lines are set in.
    pub gameinfo: String,
    pub groups: Vec<GroupInfo>,
    /// Base parts first, then options, in CompLock's order.
    pub parts: Vec<Part>,
    pub files: BTreeMap<String, PakFile>,
}

fn string(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or_default().trim().to_string()
}

fn opt_string(value: &Value, key: &str) -> Option<String> {
    Some(string(value, key)).filter(|s| !s.is_empty())
}

/// A convar name CompLock may set: plain identifier characters only.
fn safe_key(key: &str) -> bool {
    let mut chars = key.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && key.len() <= 96
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
}

/// A value CompLock may set: one short token, no quotes, comments or braces.
fn safe_value(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+' | '_'))
}

fn lines(value: &Value, key: &str) -> Result<Vec<(String, String)>> {
    let Some(map) = value.get(key).and_then(Value::as_object) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for (k, v) in map {
        let v = match v {
            Value::String(s) => s.trim().to_string(),
            Value::Number(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            _ => String::new(),
        };
        if !safe_key(k) || !safe_value(&v) {
            return Err(Error::msg(format!(
                "CompLock's list sets {k:?} to {v:?}, which Sigil does not write into gameinfo.gi."
            )));
        }
        out.push((k.clone(), v));
    }
    Ok(out)
}

fn keys(value: &Value, key: &str) -> Result<Vec<String>> {
    Ok(lines(value, key)?.into_iter().map(|(k, _)| k).collect())
}

fn choice(value: &Value) -> Result<Choice> {
    Ok(Choice {
        id: string(value, "id"),
        title: string(value, "title"),
        text: string(value, "text"),
        fps: Fps::read(value),
        default: value.get("default").and_then(Value::as_bool).unwrap_or(false),
        pak: opt_string(value, "pak"),
        flag: opt_string(value, "flag"),
        gameinfo: lines(value, "gameinfo")?,
        gameinfo_off: keys(value, "gameinfo_off")?,
    })
}

fn part(value: &Value, base: bool) -> Result<Part> {
    let updated = value.get("updated").cloned().unwrap_or(Value::Null);
    let mut paks: Vec<String> = Vec::new();
    if let Some(pak) = opt_string(value, "pak") {
        paks.push(pak);
    }
    if let Some(list) = value.get("paks").and_then(Value::as_array) {
        paks.extend(list.iter().filter_map(Value::as_str).map(str::to_string));
    }
    let variants = value
        .get("variants")
        .and_then(Value::as_object)
        .map(|map| {
            map.iter()
                .filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_string())))
                .collect()
        })
        .unwrap_or_default();
    let fov = match value.get("fov") {
        Some(fov) if fov.is_object() => {
            let cvar = string(fov, "cvar");
            let default = match fov.get("default") {
                Some(Value::Number(n)) => format!("{:.2}", n.as_f64().unwrap_or(0.0)),
                _ => string(fov, "default"),
            };
            let num = |key: &str| fov.get(key).and_then(Value::as_f64).unwrap_or(0.0);
            if !safe_key(&cvar) || !safe_value(&default) {
                return Err(Error::msg("CompLock's list has a field of view setting Sigil does not understand."));
            }
            Some(Fov { cvar, default, from: num("from"), to: num("to"), by: num("by") })
        }
        _ => None,
    };
    let choices = value
        .get("choice")
        .and_then(Value::as_array)
        .map(|list| list.iter().map(choice).collect::<Result<Vec<_>>>())
        .transpose()?
        .unwrap_or_default();
    Ok(Part {
        id: string(value, "id"),
        title: string(value, "title"),
        text: string(value, "text"),
        by: opt_string(value, "by"),
        group: opt_string(value, "group"),
        base,
        on: base || value.get("on").and_then(Value::as_bool).unwrap_or(false),
        fps: Fps::read(value),
        warn: opt_string(value, "warn"),
        updated: opt_string(&updated, "date"),
        changelog: opt_string(&updated, "href").map(|href| absolute_link(&href)),
        choice_label: opt_string(value, "choice_label"),
        choices,
        paks,
        variants,
        gameinfo: lines(value, "gameinfo")?,
        gameinfo_off: keys(value, "gameinfo_off")?,
        gameinfo_else: lines(value, "gameinfo_else")?,
        fov,
    })
}

/// A site path as a full link on deadlockconfig.com; anything else is dropped to the site.
fn absolute_link(href: &str) -> String {
    if href.starts_with('/') && !href.starts_with("//") {
        format!("{SITE}{href}")
    } else if href.starts_with(SITE) {
        href.to_string()
    } else {
        SITE.to_string()
    }
}

/// A `pakNN_dir.vpk` or `pakNN_NNN.vpk` name, nothing else.
fn safe_piece_name(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("pak") else { return false };
    let Some(stem) = rest.strip_suffix(".vpk") else { return false };
    let (num, tail) = stem.split_at(stem.find('_').unwrap_or(stem.len()));
    num.len() == 2
        && num.chars().all(|c| c.is_ascii_digit())
        && (tail == "_dir" || (tail.len() == 4 && tail[1..].chars().all(|c| c.is_ascii_digit())))
}

/// A download path on CompLock's own server under `/dl/pack/`.
pub(crate) fn safe_url(url: &str) -> bool {
    let path = url.strip_prefix(SITE).unwrap_or(url);
    path.starts_with("/dl/pack/")
        && !path.contains("..")
        && !path.contains("//")
        && path[9..]
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn is_sha256(s: &str) -> bool {
    s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit())
}

fn piece(key: &str, value: &Value) -> Result<Piece> {
    let urls: Vec<String> = match value.get("url") {
        Some(Value::String(s)) => vec![s.clone()],
        Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        _ => Vec::new(),
    };
    let piece = Piece {
        name: string(value, "name"),
        size: value.get("size").and_then(Value::as_u64).unwrap_or(0),
        crc: value.get("crc").and_then(Value::as_u64).unwrap_or(0) as u32,
        sha256: string(value, "sha256").to_ascii_lowercase(),
        csize: value.get("csize").and_then(Value::as_u64).unwrap_or(0),
        urls,
    };
    let bad = |why: &str| Err(Error::msg(format!("CompLock's list has a file for {key} that {why}.")));
    if !safe_piece_name(&piece.name) {
        return bad("has an unexpected name");
    }
    if piece.size == 0 || piece.size > MAX_PAK_BYTES || piece.csize == 0 || piece.csize > MAX_PAK_BYTES {
        return bad("has an unexpected size");
    }
    if !is_sha256(&piece.sha256) {
        return bad("has no SHA-256");
    }
    if piece.urls.is_empty() || !piece.urls.iter().all(|u| safe_url(u)) {
        return bad("is not on deadlockconfig.com");
    }
    // The address carries the first 10 characters of the file's SHA-256.
    let prefix = &piece.sha256[..10];
    if !piece.urls.iter().all(|u| u.contains(prefix)) {
        return bad("has an address that does not match its SHA-256");
    }
    Ok(piece)
}

impl Manifest {
    /// Parse a list. Call only on bytes whose signature `fetch` checked.
    pub fn parse(bytes: &[u8]) -> Result<Manifest> {
        let root: Value = serde_json::from_slice(bytes)
            .map_err(|e| Error::msg(format!("CompLock's list is not valid JSON: {e}")))?;
        if let Some(min) = root.get("app_min").and_then(Value::as_u64)
            && min > KNOWN_APP_MIN
        {
            return Err(Error::msg(
                "CompLock changed the shape of its list. Update Sigil to set up the newest CompLock.",
            ));
        }
        let revision = root.get("revision").and_then(Value::as_u64).unwrap_or(0);
        let mut parts = Vec::new();
        for (key, base) in [("base", true), ("option", false)] {
            for value in root.get(key).and_then(Value::as_array).into_iter().flatten() {
                parts.push(part(value, base)?);
            }
        }
        let mut seen = BTreeSet::new();
        for part in &parts {
            if part.id.is_empty() || !seen.insert(part.id.clone()) {
                return Err(Error::msg("CompLock's list has a part without a unique id."));
            }
        }
        let mut files = BTreeMap::new();
        for (key, value) in root.get("files").and_then(Value::as_object).into_iter().flatten() {
            let pieces = value
                .get("parts")
                .and_then(Value::as_array)
                .map(|list| list.iter().map(|p| piece(key, p)).collect::<Result<Vec<_>>>())
                .transpose()?
                .unwrap_or_default();
            if pieces.is_empty() {
                return Err(Error::msg(format!("CompLock's list names {key} without a file.")));
            }
            let num = value.get("num").and_then(Value::as_u64).unwrap_or(0);
            files.insert(
                key.clone(),
                PakFile {
                    key: key.clone(),
                    num: u16::try_from(num).ok().filter(|n| (1..=99).contains(n)).unwrap_or(0),
                    title: string(value, "title"),
                    pieces,
                },
            );
        }
        // Every file a part names must be in the list.
        for part in &parts {
            let named = part
                .paks
                .iter()
                .chain(part.variants.values())
                .chain(part.choices.iter().filter_map(|c| c.pak.as_ref()));
            for key in named {
                if !files.contains_key(key) {
                    return Err(Error::msg(format!(
                        "CompLock's list names {key} for {} but does not list the file.",
                        part.title
                    )));
                }
            }
        }
        let gameinfo = string(&root, "gameinfo");
        if !gameinfo.is_empty() {
            performance::generate::validate_gameinfo(&gameinfo)
                .map_err(|why| Error::msg(format!("CompLock's gameinfo.gi {why}.")))?;
        }
        let groups = root
            .get("group")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|g| GroupInfo { id: string(g, "id"), title: string(g, "title"), text: string(g, "text") })
            .collect();
        if parts.is_empty() {
            return Err(Error::msg("CompLock's list has no parts."));
        }
        Ok(Manifest {
            revision,
            game: string(&root, "game"),
            gameinfo,
            groups,
            parts,
            files,
        })
    }

    pub fn part(&self, id: &str) -> Option<&Part> {
        self.parts.iter().find(|p| p.id == id)
    }

    pub fn group(&self, id: &str) -> Option<&GroupInfo> {
        self.groups.iter().find(|g| g.id == id)
    }

    /// The newest date any part was changed: what Sigil shows as CompLock's version.
    pub fn version(&self) -> String {
        self.parts
            .iter()
            .filter_map(|p| p.updated.clone())
            .max()
            .unwrap_or_else(|| format!("r{}", self.revision))
    }

    /// The engine part's field of view, when it has one.
    pub fn fov(&self) -> Option<&Fov> {
        self.parts.iter().find_map(|p| p.fov.as_ref())
    }

    /// CompLock's own default pack: base parts on, options it marks on, each part's default
    /// variant, the default field of view.
    pub fn default_selection(&self) -> Selection {
        let mut selection = Selection {
            on: self.parts.iter().filter(|p| p.on).map(|p| p.id.clone()).collect(),
            choices: BTreeMap::new(),
            fov: self.fov().map(|f| f.default.clone()),
        };
        for part in &self.parts {
            if let Some(choice) = part.default_choice() {
                selection.choices.insert(part.id.clone(), choice.id.clone());
            }
        }
        selection
    }
}

// --- the player's pick ---------------------------------------------------------

/// What the player picked: the parts that are on, a variant per part, the field of view.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    pub on: BTreeSet<String>,
    pub choices: BTreeMap<String, String>,
    /// The `r_aspectratio` value, `0` for the game's own.
    #[serde(default)]
    pub fov: Option<String>,
}

impl Selection {
    pub fn is_on(&self, part: &str) -> bool {
        self.on.contains(part)
    }

    pub fn set(&mut self, part: &str, on: bool) {
        if on {
            self.on.insert(part.to_string());
        } else {
            self.on.remove(part);
        }
    }

    /// Fit to `manifest`: parts it no longer lists drop out, a variant it no longer offers goes
    /// back to the default, and a field of view it does not offer goes back to its default.
    pub fn fit(&self, manifest: &Manifest) -> Selection {
        let mut out = Selection {
            on: self.on.iter().filter(|id| manifest.part(id).is_some()).cloned().collect(),
            choices: BTreeMap::new(),
            fov: None,
        };
        for part in &manifest.parts {
            let wanted = self.choices.get(&part.id).map(String::as_str);
            if let Some(choice) = part.choice(wanted) {
                out.choices.insert(part.id.clone(), choice.id.clone());
            }
        }
        out.fov = manifest.fov().map(|fov| match &self.fov {
            Some(v) if fov.allows(v) => v.clone(),
            _ => fov.default.clone(),
        });
        out
    }

    /// Nothing is on.
    pub fn is_empty(&self) -> bool {
        self.on.is_empty()
    }
}

/// One mod file to have installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedPak {
    pub part: String,
    /// What the Installed page calls it: `CompLock: HUD++ (Cumulative damage)`.
    pub label: String,
    pub file: PakFile,
}

/// What a selection writes: mod files, and `gameinfo.gi` lines.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    pub paks: Vec<PlannedPak>,
    /// CompLock's engine settings (its whole template) are in.
    pub engine: bool,
    /// Lines to set, in order.
    pub set: Vec<(String, String)>,
    /// Lines to comment out.
    pub off: Vec<String>,
}

impl Plan {
    /// Whether the plan writes anything into `gameinfo.gi`.
    pub fn writes_gameinfo(&self) -> bool {
        self.engine || !self.set.is_empty() || !self.off.is_empty()
    }

    pub fn download_size(&self) -> u64 {
        self.paks.iter().map(|p| p.file.download_size()).sum()
    }
}

fn push_line(set: &mut Vec<(String, String)>, key: &str, value: &str) {
    set.retain(|(k, _)| k != key);
    set.push((key.to_string(), value.to_string()));
}

/// The files and lines `selection` comes to.
pub fn plan(manifest: &Manifest, selection: &Selection) -> Plan {
    let selection = selection.fit(manifest);
    let mut out = Plan::default();
    for part in &manifest.parts {
        let on = selection.is_on(&part.id);
        if !on {
            for (k, v) in &part.gameinfo_else {
                push_line(&mut out.set, k, v);
            }
            continue;
        }
        let choice = part.choice(selection.choices.get(&part.id).map(String::as_str));
        if part.id == ENGINE_PART {
            out.engine = true;
        }
        // The file: the variant's own, a flag into the part's variants, or the part's.
        let mut keys: Vec<String> = Vec::new();
        match choice {
            Some(c) if c.pak.is_some() => keys.extend(c.pak.clone()),
            Some(c) if c.flag.as_ref().is_some_and(|f| part.variants.contains_key(f)) => {
                keys.push(part.variants[c.flag.as_ref().unwrap()].clone())
            }
            _ => keys.extend(part.paks.iter().cloned()),
        }
        for key in keys {
            if let Some(file) = manifest.files.get(&key) {
                let label = match choice.filter(|_| part.choices.len() > 1) {
                    Some(c) if !c.title.is_empty() => format!("{NAME}: {} ({})", part.title, c.title),
                    _ => format!("{NAME}: {}", part.title),
                };
                out.paks.push(PlannedPak { part: part.id.clone(), label, file: file.clone() });
            }
        }
        for (k, v) in &part.gameinfo {
            push_line(&mut out.set, k, v);
        }
        for key in &part.gameinfo_off {
            out.off.push(key.clone());
        }
        if let Some(fov) = &part.fov {
            let value = selection.fov.clone().unwrap_or_else(|| fov.default.clone());
            push_line(&mut out.set, &fov.cvar, &value);
        }
        if let Some(c) = choice {
            for (k, v) in &c.gameinfo {
                push_line(&mut out.set, k, v);
            }
            out.off.extend(c.gameinfo_off.iter().cloned());
        }
    }
    // A line both set and turned off is off, as CompLock's builder writes it.
    out.set.retain(|(k, _)| !out.off.contains(k));
    out.off.sort();
    out.off.dedup();
    out
}

// --- gameinfo.gi ---------------------------------------------------------------

/// The quoted or bare key a KeyValues line starts with, and whether the line is commented out.
fn line_key(line: &str) -> Option<(String, bool)> {
    let trimmed = line.trim_start();
    let (body, commented) = match trimmed.strip_prefix("//") {
        Some(rest) => (rest.trim_start(), true),
        None => (trimmed, false),
    };
    let body = body.strip_prefix('"').unwrap_or(body);
    let end = body.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))?;
    if end == 0 {
        return None;
    }
    let key = &body[..end];
    let after = &body[end..];
    let after = after.strip_prefix('"').unwrap_or(after);
    // A key and then a value on the same line, as a convar line has.
    if !after.starts_with([' ', '\t']) || after.trim().is_empty() {
        return None;
    }
    Some((key.to_string(), commented))
}

/// `ConVars`, quoted or not, maybe with its opening brace on the same line.
fn names_convars(line: &str) -> bool {
    let code = line.split("//").next().unwrap_or("").trim();
    let code = code.strip_suffix('{').unwrap_or(code).trim();
    code.trim_matches('"') == "ConVars"
}

fn indent_of(line: &str) -> &str {
    &line[..line.len() - line.trim_start().len()]
}

/// Set `set` and comment out `off` in the first `ConVars` block of `template`, as CompLock's
/// Pack Builder does: an existing line gets the value, a commented-out line is uncommented, a
/// missing one is added at the top of the block under CompLock's own header.
pub fn gameinfo_text(template: &str, set: &[(String, String)], off: &[String]) -> Result<String> {
    let crlf = template.contains("\r\n");
    let text = template.replace("\r\n", "\n");
    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    // The block: the line naming ConVars, then its braces.
    let start = lines
        .iter()
        .position(|l| names_convars(l))
        .ok_or_else(|| Error::msg("CompLock's gameinfo.gi has no ConVars block."))?;
    let mut depth = 0i32;
    let mut open = None;
    let mut close = None;
    for (i, line) in lines.iter().enumerate().skip(start) {
        let code = line.split("//").next().unwrap_or("");
        for ch in code.chars() {
            match ch {
                '{' => {
                    depth += 1;
                    if open.is_none() {
                        open = Some(i);
                    }
                }
                '}' => {
                    depth -= 1;
                    if depth == 0 && open.is_some() {
                        close = Some(i);
                    }
                }
                _ => {}
            }
        }
        if close.is_some() {
            break;
        }
    }
    let (Some(open), Some(close)) = (open, close) else {
        return Err(Error::msg("CompLock's gameinfo.gi has an unclosed ConVars block."));
    };
    let inner = format!("{}\t", indent_of(&lines[open]));
    let mut missing: Vec<String> = Vec::new();
    for (key, value) in set {
        let mut done = false;
        // An active line first, then a commented-out one.
        for want_commented in [false, true] {
            for line in lines.iter_mut().take(close).skip(open + 1) {
                if let Some((k, commented)) = line_key(line)
                    && k == *key
                    && commented == want_commented
                {
                    *line = format!("{}\"{key}\"\t\"{value}\"", indent_of(line));
                    done = true;
                    break;
                }
            }
            if done {
                break;
            }
        }
        if !done {
            missing.push(format!("{inner}\"{key}\"\t\"{value}\""));
        }
    }
    for key in off {
        for line in lines.iter_mut().take(close).skip(open + 1) {
            if let Some((k, false)) = line_key(line)
                && k == *key
            {
                *line = format!("{}// {}", indent_of(line), line.trim_start());
            }
        }
    }
    if !missing.is_empty() {
        let mut added = vec![format!("{inner}{ADDED_HEADER}")];
        added.extend(missing);
        lines.splice(open + 1..open + 1, added);
    }
    let out = lines.join("\n");
    Ok(if crlf { out.replace('\n', "\r\n") } else { out })
}

/// The stock file the lines are diffed against: Sigil's cached stock `gameinfo.gi`, else the
/// player's own file with Sigil's performance lines taken out.
pub fn stock_text(data_dir: &Path, game_root: &Path) -> Result<String> {
    let cached = performance::fetch::file_path(data_dir, catalog::BASELINE_ID, "gameinfo.gi");
    if let Ok(text) = std::fs::read_to_string(cached) {
        return Ok(text);
    }
    let text = std::fs::read_to_string(performance::gameinfo_path(game_root))
        .map_err(|e| Error::msg(format!("The game's gameinfo.gi could not be read: {e}")))?;
    Ok(performance::remove_text(&text))
}

/// The `gameinfo.gi` text `plan` comes to: CompLock's template with the lines set when its
/// engine settings are on, else the stock file with only the parts' own lines.
pub fn planned_gameinfo(manifest: &Manifest, plan: &Plan, stock: &str) -> Result<Option<String>> {
    if !plan.writes_gameinfo() {
        return Ok(None);
    }
    let base = if plan.engine && !manifest.gameinfo.is_empty() {
        manifest.gameinfo.as_str()
    } else {
        stock
    };
    gameinfo_text(base, &plan.set, &plan.off).map(Some)
}

/// The commit the `gameinfo.gi` marker records: `cl` and the list's revision.
fn commit_of(manifest: &Manifest) -> String {
    format!("cl{}", manifest.revision)
}

/// Cache `text` as the catalog config `complock` and build it, with every one of CompLock's
/// settings on (the player picked them on CompLock's page). Disk only.
pub fn cache_config(
    data_dir: &Path,
    manifest: &Manifest,
    text: &str,
    stock: &str,
) -> Result<(performance::Config, Options)> {
    let def = catalog::config(ID).ok_or_else(|| Error::msg("CompLock is missing from the catalog."))?;
    let meta = performance::fetch::CachedConfig {
        id: ID.to_string(),
        version: manifest.version(),
        commit: commit_of(manifest),
        date: manifest.version(),
        path: "gameinfo.gi".to_string(),
        blob: performance::fetch::git_blob_sha(text.as_bytes()),
        videos: Vec::new(),
    };
    performance::fetch::store_hosted(data_dir, &meta, text, &[], Some(stock))?;
    let baseline = performance::generate::parse(stock);
    let game = performance::game_convars(data_dir);
    let config = performance::Config::from_texts(def, &meta, &baseline, text, &[], game.as_ref());
    let options = Options {
        opt_ins: config.switchable().map(|o| o.key.clone()).collect(),
        engine: true,
        video: None,
        edits: BTreeMap::new(),
    };
    Ok((config, options))
}

// --- what is installed ---------------------------------------------------------

/// One mod file Sigil installed from CompLock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledPak {
    pub part: String,
    /// CompLock's name for the file, `hud.vpk`.
    pub key: String,
    pub label: String,
    pub sha256: String,
    /// Size of the directory file, the library's key with the slot.
    pub size: u64,
    pub slot: u16,
}

/// What Sigil set up from CompLock, kept in app data.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Installed {
    pub revision: u64,
    pub version: String,
    pub game: String,
    pub selection: Selection,
    pub paks: Vec<InstalledPak>,
    /// SHA-256 of the `gameinfo.gi` text CompLock's lines were taken from; empty when none.
    #[serde(default)]
    pub gameinfo: String,
    pub at: String,
}

pub fn state_dir(data_dir: &Path) -> PathBuf {
    data_dir.join(STATE_DIR)
}

fn state_path(data_dir: &Path) -> PathBuf {
    state_dir(data_dir).join(STATE_FILE)
}

pub fn read_state(data_dir: &Path) -> Option<Installed> {
    let text = std::fs::read_to_string(state_path(data_dir)).ok()?;
    serde_json::from_str(&text).ok()
}

fn write_state(data_dir: &Path, state: &Installed) -> Result<()> {
    write_atomic(&state_path(data_dir), &serde_json::to_vec_pretty(state)?)
}

fn forget_state(data_dir: &Path) -> Result<()> {
    match std::fs::remove_file(state_path(data_dir)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}

/// Where verified mod files wait between download and install, by SHA-256.
pub fn pak_cache(workspace: &Path) -> PathBuf {
    crate::install::downloads_dir(workspace).join("complock")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha_text(text: &str) -> String {
    hex(&Sha256::digest(text.as_bytes()))
}

/// The slot that holds `pak` now: its recorded slot, or the slot the library moved it to after
/// a load order change, when a file there has the recorded size.
pub fn locate(game_root: &Path, data_dir: &Path, pak: &InstalledPak) -> Option<u16> {
    let library = crate::import::read_library(&crate::import::library_path(data_dir)).unwrap_or_default();
    let mut candidates = vec![pak.slot];
    candidates.extend(
        library
            .mods
            .iter()
            .filter(|m| m.source == LIBRARY_SOURCE && m.size_bytes == pak.size)
            .map(|m| m.slot),
    );
    let addons = crate::deploy::addons_dir(game_root);
    candidates.into_iter().find(|slot| {
        let folder = crate::addons::slot_folder(&addons, *slot);
        crate::trash::slot_files(game_root, *slot)
            .unwrap_or_default()
            .iter()
            .any(|name| std::fs::metadata(folder.join(name)).is_ok_and(|m| m.len() == pak.size))
    })
}

/// What changed in CompLock since `state` was applied, by part title: new files and new
/// engine settings. Empty means up to date.
pub fn changes(manifest: &Manifest, state: &Installed, stock: &str) -> Vec<String> {
    let plan = plan(manifest, &state.selection);
    let mut out = Vec::new();
    for planned in &plan.paks {
        let same = state
            .paks
            .iter()
            .any(|p| p.part == planned.part && p.sha256 == planned.file.sha());
        if !same {
            let title = manifest.part(&planned.part).map(|p| p.title.clone()).unwrap_or_default();
            if !out.contains(&title) {
                out.push(title);
            }
        }
    }
    let text = planned_gameinfo(manifest, &plan, stock).ok().flatten();
    let now = text.as_deref().map(sha_text).unwrap_or_default();
    if now != state.gameinfo {
        out.push("gameinfo.gi".to_string());
    }
    out
}

/// Whether CompLock published something the player's setup does not have yet.
pub fn update_available(manifest: &Manifest, state: &Installed, stock: &str) -> bool {
    manifest.revision > state.revision && !changes(manifest, state, stock).is_empty()
}

// --- apply, update, turn off ---------------------------------------------------

/// What an apply did, for the page's one line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// Files installed, by label and slot.
    pub installed: Vec<(String, u16)>,
    /// Files already in place.
    pub kept: Vec<String>,
    /// Files moved to the trash.
    pub removed: Vec<String>,
    /// `gameinfo.gi` lines written, when CompLock's lines are in.
    pub gameinfo: Option<usize>,
    /// Installed files Sigil could not find any more (moved or deleted by hand).
    pub missing: Vec<String>,
}

impl Report {
    /// One line for the page.
    pub fn line(&self) -> String {
        let mut parts = Vec::new();
        if !self.installed.is_empty() {
            parts.push(format!(
                "{} mod{} installed",
                self.installed.len(),
                if self.installed.len() == 1 { "" } else { "s" }
            ));
        }
        if !self.removed.is_empty() {
            parts.push(format!(
                "{} moved to the trash",
                self.removed.len()
            ));
        }
        if let Some(n) = self.gameinfo {
            parts.push(format!("{n} gameinfo.gi setting{} written", if n == 1 { "" } else { "s" }));
        }
        if parts.is_empty() {
            "Nothing to change.".to_string()
        } else {
            format!("{}.", parts.join(", "))
        }
    }
}

/// Where an apply runs.
pub struct Target<'a> {
    pub game_root: &'a Path,
    pub data_dir: &'a Path,
    pub workspace: &'a Path,
    pub now: &'a str,
}

/// Download (or take from the cache) and check every file `plan` needs. Network; nothing in
/// the game is touched.
pub fn fetch_files(remote: &dyn Remote, workspace: &Path, plan: &Plan) -> Result<BTreeMap<String, PathBuf>> {
    let cache = pak_cache(workspace);
    let mut out = BTreeMap::new();
    for planned in &plan.paks {
        let path = fetch::ensure_pak(remote, &cache, &planned.file)?;
        out.insert(planned.file.key.clone(), path);
    }
    Ok(out)
}

fn install_one(
    target: &Target,
    path: &Path,
    preferred: &[u16],
    planned: &PlannedPak,
) -> Result<u16> {
    use crate::install::{ApplyOptions, InstallRequest, PlanOptions, apply_install_with, occupied_slots, plan_install};
    let addons = crate::deploy::addons_dir(target.game_root);
    let occupied = occupied_slots(&addons).unwrap_or_default();
    let slot = preferred
        .iter()
        .copied()
        .find(|s| crate::addons::is_slot(*s) && !occupied.contains(s));
    let request = InstallRequest::new(path.display().to_string(), target.workspace.to_path_buf())?.with_slot(slot);
    let options = PlanOptions {
        game_root: Some(target.game_root.to_path_buf()),
        // The files are CompLock's, checked against its signed list, and the player picked them
        // on CompLock's page: Cloth off replaces hero models, which would otherwise ask first.
        allow_risky_once: true,
        ..Default::default()
    };
    let install = plan_install(&request, &options)?;
    let record = apply_install_with(&install, true, ApplyOptions { land_disabled: false })?;
    let size = std::fs::metadata(&record.target).map(|m| m.len()).unwrap_or(0);
    let author = planned_author(&planned.part);
    let _ = crate::import::record_meta(
        &crate::import::library_path(target.data_dir),
        crate::import::ModMeta {
            slot: install.slot,
            size_bytes: size,
            name: planned.label.clone(),
            author,
            thumbnail_url: None,
            gamebanana_id: None,
            source: LIBRARY_SOURCE.to_string(),
            recorded_at: String::new(),
        },
    );
    Ok(install.slot)
}

fn planned_author(_part: &str) -> Option<String> {
    Some(AUTHORS.to_string())
}

fn trash(target: &Target, pak: &InstalledPak) -> Result<bool> {
    let Some(slot) = locate(target.game_root, target.data_dir, pak) else {
        return Ok(false);
    };
    let library = crate::import::read_library(&crate::import::library_path(target.data_dir)).unwrap_or_default();
    let meta = library.mods.iter().find(|m| m.slot == slot).cloned();
    crate::trash::trash_slot(
        target.game_root,
        &crate::trash::trash_root(target.data_dir),
        slot,
        meta,
        true,
    )?;
    Ok(true)
}

/// GAME WRITE, from the player's Apply or Update on CompLock's page. Downloads and checks every
/// file first; then removes CompLock files the selection no longer uses (to the trash), installs
/// the new ones, and writes CompLock's `gameinfo.gi` lines through the Performance writer. A
/// failure partway records what is in place, so Turn off still finds it.
pub fn apply(remote: &dyn Remote, target: &Target, manifest: &Manifest, selection: &Selection) -> Result<Report> {
    let selection = selection.fit(manifest);
    let plan = plan(manifest, &selection);
    let stock = stock_text(target.data_dir, target.game_root)?;
    let text = planned_gameinfo(manifest, &plan, &stock)?;
    let files = fetch_files(remote, target.workspace, &plan)?;
    let old = read_state(target.data_dir).unwrap_or_default();
    let mut report = Report::default();
    let mut state = Installed {
        revision: manifest.revision,
        version: manifest.version(),
        game: manifest.game.clone(),
        selection: selection.clone(),
        paks: Vec::new(),
        gameinfo: old.gameinfo.clone(),
        at: target.now.to_string(),
    };

    // Keep what is in place and current; the rest of the old setup goes to the trash.
    let mut freed: BTreeMap<String, u16> = BTreeMap::new();
    for pak in &old.paks {
        let wanted = plan
            .paks
            .iter()
            .any(|p| p.part == pak.part && p.file.sha() == pak.sha256);
        let slot = locate(target.game_root, target.data_dir, pak);
        if wanted && let Some(slot) = slot {
            state.paks.push(InstalledPak { slot, ..pak.clone() });
            report.kept.push(pak.label.clone());
            continue;
        }
        match trash(target, pak) {
            Ok(true) => {
                if let Some(slot) = slot {
                    freed.insert(pak.part.clone(), slot);
                }
                report.removed.push(pak.label.clone());
            }
            Ok(false) => report.missing.push(pak.label.clone()),
            Err(error) => {
                state.paks.push(pak.clone());
                write_state(target.data_dir, &state)?;
                return Err(error);
            }
        }
    }

    for planned in &plan.paks {
        if state.paks.iter().any(|p| p.part == planned.part && p.sha256 == planned.file.sha()) {
            continue;
        }
        let Some(path) = files.get(&planned.file.key) else { continue };
        let mut preferred = Vec::new();
        preferred.extend(freed.get(&planned.part).copied());
        if planned.file.num > 0 {
            preferred.push(planned.file.num);
        }
        match install_one(target, path, &preferred, planned) {
            Ok(slot) => {
                state.paks.push(InstalledPak {
                    part: planned.part.clone(),
                    key: planned.file.key.clone(),
                    label: planned.label.clone(),
                    sha256: planned.file.sha(),
                    size: planned.file.dir().map(|p| p.size).unwrap_or(0),
                    slot,
                });
                report.installed.push((planned.label.clone(), slot));
            }
            Err(error) => {
                write_state(target.data_dir, &state)?;
                return Err(Error::msg(format!("{} could not be installed: {error}", planned.label)));
            }
        }
    }

    // gameinfo.gi: CompLock's lines in, or out when the selection writes none.
    match &text {
        Some(text) => {
            let (config, options) = cache_config(target.data_dir, manifest, text, &stock)?;
            match performance::apply_config(target.game_root, target.data_dir, &config, &options, None, target.now) {
                Ok((applied, _)) => {
                    state.gameinfo = sha_text(text);
                    report.gameinfo = Some(applied.written);
                }
                Err(error) => {
                    write_state(target.data_dir, &state)?;
                    return Err(error);
                }
            }
        }
        None => {
            if gameinfo_is_complock(target.game_root) {
                performance::turn_off(target.game_root, target.data_dir)?;
            }
            state.gameinfo.clear();
        }
    }
    write_state(target.data_dir, &state)?;
    prune_cache(target.workspace, &plan);
    Ok(report)
}

/// Whether the install's `gameinfo.gi` holds CompLock's lines now.
pub fn gameinfo_is_complock(game_root: &Path) -> bool {
    matches!(performance::read_status(game_root), Ok(Applied::Config { ref id, .. }) if id == ID)
}

/// Drop cached files the selection no longer uses.
fn prune_cache(workspace: &Path, plan: &Plan) {
    let keep: BTreeSet<String> = plan.paks.iter().map(|p| p.file.sha()).collect();
    let Ok(entries) = std::fs::read_dir(pak_cache(workspace)) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !keep.contains(&name) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// GAME WRITE, from the player's Turn off on CompLock's page: every CompLock file Sigil
/// installed goes to the trash, the stock `gameinfo.gi` values come back (only when CompLock's
/// lines are the ones in the file), and the record is forgotten.
pub fn turn_off(target: &Target) -> Result<Report> {
    let mut report = Report::default();
    if let Some(state) = read_state(target.data_dir) {
        for pak in &state.paks {
            if trash(target, pak)? {
                report.removed.push(pak.label.clone());
            } else {
                report.missing.push(pak.label.clone());
            }
        }
    }
    if gameinfo_is_complock(target.game_root) {
        performance::turn_off(target.game_root, target.data_dir)?;
        report.gameinfo = Some(0);
    } else if performance::read_record(target.data_dir).is_some_and(|r| r.id == ID) {
        // A game update put Valve's file back already: nothing to re-apply later.
        performance::dismiss_record(target.data_dir)?;
    }
    forget_state(target.data_dir)?;
    prune_cache(target.workspace, &Plan::default());
    Ok(report)
}

/// Where each installed part is now, for the page: label and slot, or `None` when the file is
/// gone. Disk only.
pub fn placed(game_root: &Path, data_dir: &Path, state: &Installed) -> Vec<(String, Option<u16>)> {
    state
        .paks
        .iter()
        .map(|pak| (pak.part.clone(), locate(game_root, data_dir, pak)))
        .collect()
}

#[cfg(test)]
mod tests;
