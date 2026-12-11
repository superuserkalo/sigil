//! Library metadata and imports from other mod managers.
//!
//! Three parts, kept apart so each can be checked on its own:
//!
//! 1. The library store ([`Library`], [`record_meta`]): a small JSON file under the app data
//!    directory that remembers a name, author, thumbnail URL and GameBanana id per addon slot.
//!    The addon folder only knows `pakNN_dir.vpk`; this is where the human name lives. An entry
//!    matches a slot by slot number and directory VPK size, so a file someone else puts in the
//!    slot does not inherit the name.
//! 2. Detection and planning (read only): [`detect_sources`] finds Grimoire and Deadlock Mod
//!    Manager on this machine and lists the mods they manage, [`local_mods`] turns files the
//!    user picked into the same shape, and [`plan_import`] validates each VPK, skips what is
//!    already installed and assigns free slots. [`assign_slots`] is the pure slot rule.
//!    [`name_known_slots`] names, with no import, the slot files another manager already put in
//!    the addon folder (library store only).
//! 3. [`apply_plan`]: the one function here that writes into `game/citadel/addons`.
//!
//! Layout facts about the other managers come from reading their on-disk data, not their code.
//! Grimoire (MIT) keeps `mod-metadata.json` in its Electron userData folder (`grimoire`) and
//! parks disabled mods in `citadel/addons/.disabled/`. Deadlock Mod Manager keeps `state.json`
//! in its app data folder (`dev.stormix.deadlock-mod-manager`) and a `.dmm.json` manifest in
//! the addon folder that maps each mod id to its VPK names.

pub mod parts;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::addons::DISABLED_SUFFIX;
use crate::deploy::addons_dir;
use crate::error::{Error, Result};
use crate::install::occupied_slots;
use crate::payload::{PayloadOptions, validate_payload};
use crate::util::now_iso;
use crate::vpk::{ReadVpkOptions, VPK_DIRECTORY_ARCHIVE, read_vpk_directory_with};

pub const LIBRARY_SCHEMA: u32 = 1;
pub const LIBRARY_FILE_NAME: &str = "library.json";
pub const LIBRARY_ARCHIVE_FILE_NAME: &str = "library-archive.json";
const LIBRARY_ARCHIVE_LIMIT: usize = 2000;

/// Grimoire's Electron userData folder name.
pub const GRIMOIRE_DIR_NAME: &str = "grimoire";
/// Deadlock Mod Manager's Tauri identifier, which names its app data folders.
pub const DMM_IDENTIFIER: &str = "dev.stormix.deadlock-mod-manager";

// ---------------------------------------------------------------------------
// Library store
// ---------------------------------------------------------------------------

/// What Sigil remembers about one installed slot.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModMeta {
    pub slot: u16,
    /// Size of the directory VPK when this was recorded. Together with `slot` it is the key.
    pub size_bytes: u64,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gamebanana_id: Option<u64>,
    /// `browse`, `local`, `grimoire` or `dmm`.
    pub source: String,
    pub recorded_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Library {
    pub schema: u32,
    pub mods: Vec<ModMeta>,
}

impl Default for Library {
    fn default() -> Self {
        Library {
            schema: LIBRARY_SCHEMA,
            mods: Vec::new(),
        }
    }
}

impl Library {
    /// The entry for a slot whose directory VPK still has the recorded size.
    pub fn find(&self, slot: u16, size_bytes: u64) -> Option<&ModMeta> {
        self.mods
            .iter()
            .rev()
            .find(|meta| meta.slot == slot && meta.size_bytes == size_bytes)
    }
}

pub fn library_path(data_dir: &Path) -> PathBuf {
    data_dir.join(LIBRARY_FILE_NAME)
}

/// Read the store. A missing file is an empty library.
pub fn read_library(path: &Path) -> Result<Library> {
    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text)
            .map_err(|error| Error::msg(format!("{} is not a library file: {error}", path.display()))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Library::default()),
        Err(error) => Err(error.into()),
    }
}

/// Write the store atomically (temp file, then rename). App data, not the game install.
pub fn write_library(path: &Path, library: &Library) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(library)
        .map_err(|error| Error::msg(format!("Could not encode the library: {error}")))?;
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, text)?;
    if let Err(error) = fs::rename(&temporary, path) {
        let _ = fs::remove_file(&temporary);
        return Err(error.into());
    }
    Ok(())
}

/// Remember `meta` for its slot, replacing whatever the slot had before.
pub fn record_meta(path: &Path, mut meta: ModMeta) -> Result<()> {
    if meta.recorded_at.is_empty() {
        meta.recorded_at = now_iso();
    }
    let mut library = read_library(path).unwrap_or_default();
    library.mods.retain(|existing| existing.slot != meta.slot);
    library.mods.push(meta.clone());
    library.mods.sort_by_key(|entry| entry.slot);
    write_library(path, &library)?;
    let _ = remember_in_archive(path, &[ArchivedMeta::from_meta(meta, None)]);
    Ok(())
}

/// Persistent history of known mods beside `library.json`, keyed by file hash and size.
/// Survives vanilla stashes, manual moves and accidental prunes so a returning VPK always
/// keeps its name, author, preview image and GameBanana id.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ArchivedMeta {
    pub slot: u16,
    pub size_bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gamebanana_id: Option<u64>,
    pub source: String,
    pub recorded_at: String,
}

impl ArchivedMeta {
    pub fn from_meta(meta: ModMeta, sha256: Option<String>) -> Self {
        ArchivedMeta {
            slot: meta.slot,
            size_bytes: meta.size_bytes,
            sha256: sha256.filter(|s| !s.is_empty()),
            name: meta.name,
            author: meta.author,
            thumbnail_url: meta.thumbnail_url,
            gamebanana_id: meta.gamebanana_id,
            source: meta.source,
            recorded_at: meta.recorded_at,
        }
    }

    pub fn into_meta(self, slot: u16, size_bytes: u64) -> ModMeta {
        ModMeta {
            slot,
            size_bytes,
            name: self.name,
            author: self.author,
            thumbnail_url: self.thumbnail_url,
            gamebanana_id: self.gamebanana_id,
            source: self.source,
            recorded_at: self.recorded_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LibraryArchive {
    pub schema: u32,
    pub mods: Vec<ArchivedMeta>,
}

impl Default for LibraryArchive {
    fn default() -> Self {
        LibraryArchive {
            schema: LIBRARY_SCHEMA,
            mods: Vec::new(),
        }
    }
}

impl LibraryArchive {
    /// Look up a remembered mod by its exact bytes (`sha256` and `size_bytes`), or by
    /// `(slot, size_bytes)` when no hash was saved for that entry.
    pub fn find(&self, slot: u16, size_bytes: u64, sha256: Option<&str>) -> Option<&ArchivedMeta> {
        if let Some(sha) = sha256.filter(|s| !s.is_empty())
            && let Some(found) = self.mods.iter().rev().find(|entry| {
                entry.size_bytes == size_bytes
                    && entry.sha256.as_deref() == Some(sha)
                    && !entry.name.trim().is_empty()
            })
        {
            return Some(found);
        }
        // Without a hash match, fall back to an entry that had no hash recorded and matches
        // the exact slot and non-trivial file size.
        if size_bytes > 0 {
            if let Some(found) = self.mods.iter().rev().find(|entry| {
                entry.sha256.is_none()
                    && entry.slot == slot
                    && entry.size_bytes == size_bytes
                    && !entry.name.trim().is_empty()
            }) {
                return Some(found);
            }
        }
        None
    }

    pub fn remember(&mut self, entry: ArchivedMeta) {
        if entry.name.trim().is_empty() {
            return;
        }
        if let Some(sha) = entry.sha256.as_deref() {
            self.mods.retain(|existing| {
                !(existing.size_bytes == entry.size_bytes && existing.sha256.as_deref() == Some(sha))
            });
            // Upgrade any hashless entry for the same slot and size.
            self.mods.retain(|existing| {
                !(existing.sha256.is_none()
                    && existing.slot == entry.slot
                    && existing.size_bytes == entry.size_bytes
                    && existing.name == entry.name)
            });
        } else {
            self.mods.retain(|existing| {
                !(existing.sha256.is_none()
                    && existing.slot == entry.slot
                    && existing.size_bytes == entry.size_bytes)
            });
        }
        self.mods.push(entry);
        if self.mods.len() > LIBRARY_ARCHIVE_LIMIT {
            let drop = self.mods.len() - LIBRARY_ARCHIVE_LIMIT;
            self.mods.drain(0..drop);
        }
    }
}

pub fn archive_path_for(library_path: &Path) -> PathBuf {
    library_path.with_file_name(LIBRARY_ARCHIVE_FILE_NAME)
}

pub fn read_archive(library_path: &Path) -> LibraryArchive {
    let path = archive_path_for(library_path);
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn write_archive(library_path: &Path, archive: &LibraryArchive) -> Result<()> {
    let path = archive_path_for(library_path);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_vec_pretty(archive)
        .map_err(|error| Error::msg(format!("Could not encode the library archive: {error}")))?;
    crate::util::write_atomic(&path, &text)
}

/// Save entries into `library-archive.json` beside `library_path`.
pub fn remember_in_archive(library_path: &Path, entries: &[ArchivedMeta]) -> Result<()> {
    if entries.is_empty() {
        return Ok(());
    }
    let mut archive = read_archive(library_path);
    for entry in entries {
        archive.remember(entry.clone());
    }
    write_archive(library_path, &archive)
}

/// Snapshot every entry in `library.json` into `library-archive.json` with the current file's
/// SHA-256 when it is on disk in `addons`. Called before stashing for vanilla so every mod can
/// be recognised again even if the library file is later cleared or slots move.
pub fn snapshot_library_to_archive(library_path: &Path, addons: &Path) -> Result<usize> {
    let library = read_library(library_path).unwrap_or_default();
    if library.mods.is_empty() {
        return Ok(0);
    }
    let mut archived = Vec::with_capacity(library.mods.len());
    for meta in library.mods {
        let active = crate::addons::slot_path(addons, meta.slot, "_dir.vpk");
        let disabled = crate::addons::slot_path(addons, meta.slot, &format!("_dir.vpk{DISABLED_SUFFIX}"));
        let file = if active.is_file() {
            Some(active)
        } else if disabled.is_file() {
            Some(disabled)
        } else {
            None
        };
        let sha = file
            .as_deref()
            .filter(|path| fs::metadata(path).map(|m| m.len()).unwrap_or(0) == meta.size_bytes)
            .and_then(|path| crate::identify::sha256_file(path).ok());
        archived.push(ArchivedMeta::from_meta(meta, sha));
    }
    let count = archived.len();
    remember_in_archive(library_path, &archived)?;
    Ok(count)
}

/// What offline metadata recovery found for an unknown slot file on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecoveredSlot {
    /// Complete library metadata ready to restore into `library.json` (no network needed).
    Full {
        meta: ModMeta,
        sha256: Option<String>,
    },
    /// A known GameBanana mod id whose full title, author and preview can be fetched online.
    NeedsProfile {
        gamebanana_id: u64,
        file_id: Option<u64>,
        name: Option<String>,
        author: Option<String>,
        source: String,
        sha256: Option<String>,
    },
}

/// Try to recover metadata for a slot on disk that `library.json` does not know, using only
/// local sources: `library-archive.json`, embedded VPK metadata (`addoninfo.txt` /
/// `modinfo.json`), DMM stamps, `library-extra.json`, `mod-identity.json` and the install
/// journal (`installs.jsonl`).
pub fn recover_slot_offline(
    slot: u16,
    vpk_path: &Path,
    size_bytes: u64,
    archive: &LibraryArchive,
    extras: &crate::mod_extras::Extras,
    identities: &crate::identify::Identities,
    journal: &[crate::install::InstallJournalEntry],
) -> Option<RecoveredSlot> {
    let sha256 = crate::identify::sha256_file(vpk_path).ok();

    // 1. Sigil's own archive: exact hash + size, or hashless (slot, size).
    if let Some(hit) = archive.find(slot, size_bytes, sha256.as_deref()) {
        // When the archived entry already has a name (and either a thumbnail or no GB id),
        // restore it immediately without waiting for the network.
        if hit.gamebanana_id.is_none() || hit.thumbnail_url.is_some() {
            return Some(RecoveredSlot::Full {
                meta: hit.clone().into_meta(slot, size_bytes),
                sha256,
            });
        }
        if let Some(id) = hit.gamebanana_id {
            return Some(RecoveredSlot::NeedsProfile {
                gamebanana_id: id,
                file_id: None,
                name: Some(hit.name.clone()),
                author: hit.author.clone(),
                source: hit.source.clone(),
                sha256,
            });
        }
    }

    // 2. Embedded metadata, DMM stamp, mod-identity.json, or install journal (by VPK sha256).
    let matched = crate::identify::identify(vpk_path, identities, journal);
    if let Some(id) = matched.gamebanana_id {
        return Some(RecoveredSlot::NeedsProfile {
            gamebanana_id: id,
            file_id: matched.file_id,
            name: matched.name,
            author: matched.author,
            source: "browse".to_string(),
            sha256,
        });
    }
    if let Some(name) = matched.name.filter(|n| !n.trim().is_empty()) {
        return Some(RecoveredSlot::Full {
            meta: ModMeta {
                slot,
                size_bytes,
                name,
                author: matched.author,
                thumbnail_url: None,
                gamebanana_id: None,
                source: matched.source,
                recorded_at: now_iso(),
            },
            sha256,
        });
    }

    // 3. library-extra.json: kept even after library.json was pruned, keyed by (slot, size_bytes).
    if let Some(extra) = extras.find(slot, size_bytes)
        && let Some(id) = extra.gamebanana_id
    {
        return Some(RecoveredSlot::NeedsProfile {
            gamebanana_id: id,
            file_id: None,
            name: None,
            author: None,
            source: "browse".to_string(),
            sha256,
        });
    }

    None
}

/// Fill in a missing preview for the mod in `slot`, only when that slot still holds the same mod
/// (GameBanana id and file size): a lookup that lands late never touches a newer install.
/// True when it wrote.
pub fn set_thumbnail(path: &Path, slot: u16, size_bytes: u64, gamebanana_id: u64, url: &str) -> Result<bool> {
    let mut library = read_library(path).unwrap_or_default();
    let Some(entry) = library.mods.iter_mut().find(|m| {
        m.slot == slot && m.size_bytes == size_bytes && m.gamebanana_id == Some(gamebanana_id)
    }) else {
        return Ok(false);
    };
    if entry.thumbnail_url.is_some() {
        return Ok(false);
    }
    entry.thumbnail_url = Some(url.to_string());
    write_library(path, &library)?;
    Ok(true)
}

/// True when `slot` has a directory VPK on disk now, switched on or off.
pub fn slot_on_disk(addons: &Path, slot: u16) -> bool {
    crate::addons::slot_path(addons, slot, "_dir.vpk").is_file()
        || crate::addons::slot_path(addons, slot, &format!("_dir.vpk{DISABLED_SUFFIX}")).is_file()
}

/// Drop the entries whose slot has no directory VPK on disk now: the file was deleted by hand,
/// or by a path that did not drop its entry. A gone entry would keep the mod "installed" in
/// Browse and would name the next unknown file put in that slot. What an Undo needs lives in
/// the trash record, not here. Nothing is written when the addon folder itself is missing (an
/// unplugged drive or a moved install) or while a vanilla stash is pending beside the library, so
/// a vanilla launch or a bad read never empties the store. Dropped entries are remembered in
/// `library-archive.json` first. Returns the dropped entries. App data only; the game folder is
/// only read.
pub fn prune_missing(path: &Path, addons: &Path) -> Result<Vec<ModMeta>> {
    if !addons.is_dir() {
        return Ok(Vec::new());
    }
    if path.parent().is_some_and(|dir| crate::launch::stash_manifest_path(dir).is_file()) {
        return Ok(Vec::new());
    }
    let mut library = read_library(path)?;
    let (kept, gone): (Vec<ModMeta>, Vec<ModMeta>) =
        library.mods.into_iter().partition(|meta| slot_on_disk(addons, meta.slot));
    library.mods = kept;
    if !gone.is_empty() {
        let archived: Vec<ArchivedMeta> = gone
            .iter()
            .cloned()
            .map(|meta| ArchivedMeta::from_meta(meta, None))
            .collect();
        let _ = remember_in_archive(path, &archived);
        write_library(path, &library)?;
    }
    Ok(gone)
}

// ---------------------------------------------------------------------------
// Detection
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SourceKind {
    Grimoire,
    Dmm,
    Local,
}

impl SourceKind {
    pub fn label(self) -> &'static str {
        match self {
            SourceKind::Grimoire => "Grimoire",
            SourceKind::Dmm => "Deadlock Mod Manager",
            SourceKind::Local => "Local files",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            SourceKind::Grimoire => "grimoire",
            SourceKind::Dmm => "dmm",
            SourceKind::Local => "local",
        }
    }
}

/// One mod another manager (or the user's file picker) knows about.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForeignMod {
    pub name: String,
    pub author: Option<String>,
    pub thumbnail_url: Option<String>,
    pub gamebanana_id: Option<u64>,
    /// The directory VPK, or the archive for a picked `.zip` / `.7z` / `.rar`.
    pub file: PathBuf,
    /// Chunk files that belong to `file`, in archive index order.
    pub chunks: Vec<PathBuf>,
    pub size_bytes: u64,
    pub enabled_in_source: bool,
    /// An archive goes through the install pipeline instead of a plain copy.
    pub archive: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedSource {
    pub kind: SourceKind,
    /// The folder the manager was found in.
    pub root: PathBuf,
    pub mods: Vec<ForeignMod>,
    pub warnings: Vec<String>,
}

/// Where to look for other managers' data. `from_environment` reads the usual per-OS folders;
/// tests pass temp folders.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DetectRoots {
    /// Roaming config folders: `%APPDATA%`, `~/Library/Application Support`, `XDG_CONFIG_HOME`.
    pub config: Vec<PathBuf>,
    /// Local data folders: `%LOCALAPPDATA%`, `XDG_DATA_HOME`.
    pub data: Vec<PathBuf>,
}

impl DetectRoots {
    pub fn from_environment() -> Self {
        let mut roots = DetectRoots::default();
        let env_dir = |name: &str| std::env::var_os(name).map(PathBuf::from);
        let home = env_dir("HOME").or_else(|| env_dir("USERPROFILE"));
        if let Some(path) = env_dir("APPDATA") {
            roots.config.push(path);
        }
        if let Some(path) = env_dir("LOCALAPPDATA") {
            roots.data.push(path);
        }
        if cfg!(target_os = "macos")
            && let Some(home) = &home
        {
            roots.config.push(home.join("Library").join("Application Support"));
        }
        if cfg!(all(unix, not(target_os = "macos"))) {
            match (env_dir("XDG_CONFIG_HOME"), &home) {
                (Some(path), _) => roots.config.push(path),
                (None, Some(home)) => roots.config.push(home.join(".config")),
                _ => {}
            }
            match (env_dir("XDG_DATA_HOME"), &home) {
                (Some(path), _) => roots.data.push(path),
                (None, Some(home)) => roots.data.push(home.join(".local").join("share")),
                _ => {}
            }
        }
        roots
    }

    fn all(&self) -> Vec<PathBuf> {
        let mut all: Vec<PathBuf> = Vec::new();
        for root in self.config.iter().chain(self.data.iter()) {
            if !all.contains(root) {
                all.push(root.clone());
            }
        }
        all
    }
}

/// Find Grimoire and Deadlock Mod Manager and list their mods. Read only.
///
/// A manager counts as found when its data file exists. Mods that live in the game folder
/// need `game_root`; without it only what the data file names is listed.
pub fn detect_sources(roots: &DetectRoots, game_root: Option<&Path>) -> Vec<DetectedSource> {
    let mut found = Vec::new();

    for root in roots.all() {
        for name in [GRIMOIRE_DIR_NAME, "Grimoire"] {
            let dir = root.join(name);
            if dir.join("mod-metadata.json").is_file() || dir.join("settings.json").is_file() {
                if found
                    .iter()
                    .any(|source: &DetectedSource| source.kind == SourceKind::Grimoire)
                {
                    continue;
                }
                found.push(read_grimoire(&dir, game_root));
            }
        }
    }

    let dmm_dirs: Vec<PathBuf> = roots
        .all()
        .into_iter()
        .map(|root| root.join(DMM_IDENTIFIER))
        .filter(|dir| dir.is_dir())
        .collect();
    let dmm_manifest = game_root
        .map(|root| addons_dir(root).join(".dmm.json"))
        .filter(|path| path.is_file());
    if dmm_dirs.iter().any(|dir| dir.join("state.json").is_file()) || dmm_manifest.is_some() {
        found.push(read_dmm(&dmm_dirs, game_root));
    }

    found
}

/// Grimoire's mods: metadata from `mod-metadata.json`, files from the game folder.
///
/// Enabled mods sit in `citadel/addons` (already Sigil's folder: listed so their names can be
/// adopted, never copied), in overflow folders `citadel/addons1..9` and in `citadel/grimoire`.
/// Disabled mods are parked in `citadel/addons/.disabled/` under free-form names.
pub fn read_grimoire(user_data: &Path, game_root: Option<&Path>) -> DetectedSource {
    let mut warnings = Vec::new();
    let metadata: BTreeMap<String, Value> =
        match fs::read_to_string(user_data.join("mod-metadata.json")) {
            Ok(text) => match serde_json::from_str::<Value>(&text) {
                Ok(Value::Object(map)) => map.into_iter().collect(),
                Ok(_) | Err(_) => {
                    warnings.push("mod-metadata.json could not be read.".to_string());
                    BTreeMap::new()
                }
            },
            Err(_) => BTreeMap::new(),
        };

    let mut mods = Vec::new();
    if let Some(game_root) = game_root {
        let citadel = game_root.join("game").join("citadel");
        let mut folders: Vec<(PathBuf, String, bool)> = vec![
            (citadel.join("addons"), String::new(), true),
            (citadel.join("addons").join(".disabled"), String::new(), false),
            (citadel.join("grimoire"), "grimoire/".to_string(), true),
        ];
        for n in 1..=9 {
            folders.push((citadel.join(format!("addons{n}")), format!("addons{n}/"), true));
        }
        for (folder, key_prefix, enabled) in folders {
            for (file, chunks) in dir_vpks_in(&folder) {
                let file_name = file_name_of(&file);
                let meta = metadata.get(&format!("{key_prefix}{file_name}"));
                let field = |name: &str| {
                    meta.and_then(|value| value.get(name))
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|text| !text.is_empty())
                        .map(str::to_string)
                };
                mods.push(ForeignMod {
                    name: field("modName").unwrap_or_else(|| pretty_name(&file_name)),
                    author: field("author"),
                    thumbnail_url: field("thumbnailUrl").filter(|url| is_http(url)),
                    gamebanana_id: meta
                        .and_then(|value| value.get("gameBananaId"))
                        .and_then(Value::as_u64),
                    size_bytes: file_size(&file),
                    file,
                    chunks,
                    enabled_in_source: enabled,
                    archive: false,
                });
            }
        }
    } else {
        warnings.push("The game folder is unknown, so Grimoire's files could not be listed.".to_string());
    }

    DetectedSource {
        kind: SourceKind::Grimoire,
        root: user_data.to_path_buf(),
        mods,
        warnings,
    }
}

/// Deadlock Mod Manager's mods for the default profile.
///
/// `state.json` names the mods (`local-config` holds `{state: {localMods}}`, as a JSON string
/// or an object). `citadel/addons/.dmm.json` maps each mod id to `currentVpks` (enabled, in its
/// shard folder `addons` or `addonsN`) and `disabledVpks` (parked in `addons` as
/// `<id>_<name>.vpk`). Mods with no file on disk fall back to the download cache
/// `<app dir>/mods/<id>/files`.
pub fn read_dmm(app_dirs: &[PathBuf], game_root: Option<&Path>) -> DetectedSource {
    let mut warnings = Vec::new();
    let root = app_dirs.first().cloned().unwrap_or_default();

    let mut records: BTreeMap<String, Value> = BTreeMap::new();
    for dir in app_dirs {
        let Ok(text) = fs::read_to_string(dir.join("state.json")) else {
            continue;
        };
        let Ok(store) = serde_json::from_str::<Value>(&text) else {
            warnings.push(format!("{} could not be read.", dir.join("state.json").display()));
            continue;
        };
        let config = match store.get("local-config") {
            Some(Value::String(inner)) => serde_json::from_str::<Value>(inner).unwrap_or(Value::Null),
            Some(other) => other.clone(),
            None => Value::Null,
        };
        // `localMods` is the active profile's list; every profile also keeps its own `mods`.
        // The default profile's files are the ones in `citadel/addons`, and it need not be
        // the active one, so names come from all of them (active first).
        let mut lists: Vec<&Vec<Value>> = Vec::new();
        if let Some(list) = config.pointer("/state/localMods").and_then(Value::as_array) {
            lists.push(list);
        }
        match config.pointer("/state/profiles") {
            Some(Value::Object(profiles)) => lists.extend(
                profiles
                    .values()
                    .filter_map(|profile| profile.get("mods").and_then(Value::as_array)),
            ),
            Some(Value::Array(profiles)) => lists.extend(
                profiles
                    .iter()
                    .filter_map(|profile| profile.get("mods").and_then(Value::as_array)),
            ),
            _ => {}
        }
        for list in lists {
            for record in list {
                if let Some(id) = dmm_id(record.get("remoteId")) {
                    records.entry(id).or_insert_with(|| record.clone());
                }
            }
        }
    }

    let manifest: BTreeMap<String, Value> = game_root
        .map(|root| addons_dir(root).join(".dmm.json"))
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|value| value.get("mods").cloned())
        .and_then(|mods| match mods {
            Value::Object(map) => Some(map.into_iter().collect()),
            _ => None,
        })
        .unwrap_or_default();

    let ids: BTreeSet<String> = records.keys().chain(manifest.keys()).cloned().collect();
    let base = game_root.map(addons_dir);
    let mut mods = Vec::new();
    // DMM's stamps in the addon folders, read once when a mod's manifest names no file on
    // disk (the player renamed or moved it) and for stamped files DMM's state lost.
    let mut stamped: Option<Vec<(PathBuf, crate::dmm_stamp::DmmStamp)>> = None;
    let mut used: BTreeSet<PathBuf> = BTreeSet::new();

    for id in &ids {
        let id = id.clone();
        let record = records.get(&id);
        let entry = manifest.get(&id);
        let enabled = entry
            .and_then(|value| value.get("enabled"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let shard = entry
            .and_then(|value| value.get("shard"))
            .and_then(Value::as_u64)
            .filter(|shard| *shard >= 1)
            .unwrap_or(1);
        let names = |key: &str| -> Vec<String> {
            entry
                .and_then(|value| value.get(key))
                .and_then(Value::as_array)
                .map(|list| {
                    list.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default()
        };

        let mut files: Vec<PathBuf> = Vec::new();
        if let Some(base) = &base {
            let shard_dir = if shard <= 1 {
                base.clone()
            } else {
                base.with_file_name(format!("addons{shard}"))
            };
            let (first, second) = if enabled {
                (names("currentVpks"), names("disabledVpks"))
            } else {
                (names("disabledVpks"), names("currentVpks"))
            };
            // Every file of the mod, not just the first: a mod with two VPKs fills two slots,
            // and a slot left out here would show as a nameless mod in Installed. A slot file
            // Sigil switched off (`pakNN_dir.vpk.disabled`) is still the same file.
            for list in [&first, &second] {
                for name in list.iter().filter(|name| is_plain_file_name(name)) {
                    let found = [&shard_dir, base].into_iter().find_map(|dir| {
                        [dir.join(name), dir.join(format!("{name}{DISABLED_SUFFIX}"))]
                            .into_iter()
                            .find(|path| path.is_file() && !files.contains(path))
                    });
                    if let Some(path) = found {
                        files.push(path);
                    }
                }
                if !files.is_empty() {
                    break;
                }
            }
        }
        if files.is_empty()
            && let Some(base) = &base
        {
            let stamps = stamped.get_or_insert_with(|| dmm_stamped_files(base));
            if let Some((file, _)) = stamps.iter().find(|(file, stamp)| stamp.mod_id.trim() == id && !used.contains(file)) {
                files.push(file.clone());
            }
        }
        if files.is_empty() {
            for dir in app_dirs {
                if let Some((file, _)) = dir_vpks_under(&dir.join("mods").join(&id).join("files"))
                    .into_iter()
                    .next()
                {
                    files.push(file);
                    break;
                }
            }
        }

        let field = |name: &str| {
            record
                .and_then(|value| value.get(name))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_string)
        };
        let name = field("name")
            .and_then(|name| clean_imprint_text(&name))
            .unwrap_or_else(|| format!("Mod {id}"));

        if files.is_empty() {
            warnings.push(format!("{name}: no VPK file was found on disk."));
            continue;
        }
        let thumbnail_url = field("thumbnailUrl").filter(|url| is_http(url)).or_else(|| {
            record
                .and_then(|value| value.get("images"))
                .and_then(Value::as_array)
                .and_then(|images| {
                    images
                        .iter()
                        .filter_map(Value::as_str)
                        .find(|url| is_http(url))
                        .map(str::to_string)
                })
        });

        let author = field("author").and_then(|author| clean_imprint_text(&author));
        for file in files {
            used.insert(file.clone());
            mods.push(ForeignMod {
                name: name.clone(),
                author: author.clone(),
                thumbnail_url: thumbnail_url.clone(),
                gamebanana_id: id.parse::<u64>().ok(),
                chunks: chunks_for(&file),
                size_bytes: file_size(&file),
                file,
                enabled_in_source: enabled,
                archive: false,
            });
        }
    }

    // Stamped files no state or manifest entry claims: still DMM's, still tied to their mod.
    if let Some(base) = &base {
        let stamps = stamped.get_or_insert_with(|| dmm_stamped_files(base));
        for (file, stamp) in stamps.iter() {
            let id = stamp.mod_id.trim();
            if used.contains(file) || ids.contains(id) {
                continue;
            }
            used.insert(file.clone());
            let name = stamp
                .original_stem()
                .map(|stem| pretty_name(&stem))
                .unwrap_or_else(|| format!("Mod {id}"));
            mods.push(ForeignMod {
                name,
                author: None,
                thumbnail_url: None,
                gamebanana_id: stamp.gamebanana_id(),
                chunks: chunks_for(file),
                size_bytes: file_size(file),
                file: file.clone(),
                enabled_in_source: false,
                archive: false,
            });
        }
    }

    DetectedSource {
        kind: SourceKind::Dmm,
        root,
        mods,
        warnings,
    }
}

/// Name the slots another manager already put in `game/citadel/addons`, with no import.
///
/// Deadlock Mod Manager keeps a switched-on mod as a plain `pakNN_dir.vpk` in the addon folder
/// and Grimoire does the same, so a player who switches to Sigil finds those files already
/// installed. Without a record they showed as nameless mods. For every mod `sources` list
/// whose file is a slot file directly in `addons` (on or off), and whose slot has no library
/// entry for that file size, the manager's name, author, preview and GameBanana id are
/// recorded, as an import's Adopt would. A slot Sigil already has a name for is never
/// renamed, and a mod known only by its file name (a Grimoire file with no metadata) is left
/// out. Writes the library store (app data) only, never the game folder. Returns what was
/// named, `(slot, name)`.
pub fn name_known_slots(sources: &[DetectedSource], addons: &Path, library_path: &Path) -> Result<Vec<(u16, String)>> {
    let mut library = read_library(library_path)?;
    let mut named = Vec::new();
    for source in sources {
        for foreign in &source.mods {
            if foreign.archive {
                continue;
            }
            let Some(slot) = slot_in_folder(&foreign.file, addons) else {
                continue;
            };
            let size = file_size(&foreign.file);
            if size == 0 || library.find(slot, size).is_some() || named.iter().any(|(s, _)| *s == slot) {
                continue;
            }
            if foreign.name.trim().is_empty() || foreign.name == file_name_of(&foreign.file) {
                continue;
            }
            library.mods.retain(|entry| entry.slot != slot);
            library.mods.push(ModMeta {
                slot,
                size_bytes: size,
                name: foreign.name.clone(),
                author: foreign.author.clone(),
                thumbnail_url: foreign.thumbnail_url.clone(),
                gamebanana_id: foreign.gamebanana_id,
                source: source.kind.key().to_string(),
                recorded_at: now_iso(),
            });
            named.push((slot, foreign.name.clone()));
        }
    }
    if !named.is_empty() {
        library.mods.sort_by_key(|entry| entry.slot);
        write_library(library_path, &library)?;
    }
    Ok(named)
}

/// Every VPK in the addon folder and DMM's shard folders (`addons2`, `addons3`, ...) that
/// carries Deadlock Mod Manager's stamp, sorted by path. Read only.
fn dmm_stamped_files(addons: &Path) -> Vec<(PathBuf, crate::dmm_stamp::DmmStamp)> {
    let mut folders = vec![addons.to_path_buf()];
    for shard in 2..=32 {
        let folder = addons.with_file_name(format!("addons{shard}"));
        if folder.is_dir() {
            folders.push(folder);
        }
    }
    let mut out = Vec::new();
    for folder in folders {
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        let mut files: Vec<PathBuf> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_file() && file_name_of(path).to_ascii_lowercase().ends_with(".vpk"))
            .collect();
        files.sort();
        for file in files {
            if let Some(stamp) = crate::dmm_stamp::read(&file) {
                out.push((file, stamp));
            }
        }
    }
    out
}

/// Files the user picked: a directory VPK (its chunks are found next to it), an archive, or a
/// folder (every `_dir.vpk` in it and one level down). Each gets a readable name, best first:
///
/// 1. the title the VPK carries itself (`addoninfo.txt` or `modinfo.json`, with its author and
///    GameBanana id), as Deadlock Mod Manager and Grimoire read it;
/// 2. for a bare slot name such as `pak05_dir.vpk`, the folder it sits in (`Neon Haze/pak05_dir.vpk`
///    is "Neon Haze"), or the picked folder's name;
/// 3. the file name, tidied (`neon_haze_dir.vpk` is "Neon haze").
pub fn local_mods(paths: &[PathBuf]) -> Vec<ForeignMod> {
    let mut out = Vec::new();
    for path in paths {
        if path.is_dir() {
            for (file, chunks) in dir_vpks_under(path) {
                out.push(local_vpk(&file, chunks));
            }
            continue;
        }
        if !path.is_file() {
            continue;
        }
        let name = file_name_of(path);
        let lower = name.to_ascii_lowercase();
        let archive = [".zip", ".7z", ".rar"]
            .iter()
            .any(|ext| lower.ends_with(ext));
        if archive {
            out.push(ForeignMod {
                name: pretty_name(&name),
                author: None,
                thumbnail_url: None,
                gamebanana_id: None,
                file: path.clone(),
                chunks: Vec::new(),
                size_bytes: file_size(path),
                enabled_in_source: false,
                archive,
            });
        } else {
            out.push(local_vpk(path, chunks_for(path)));
        }
    }
    out
}

/// One local directory VPK with the readable name [`local_mods`] describes.
fn local_vpk(path: &Path, chunks: Vec<PathBuf>) -> ForeignMod {
    let mut embedded = crate::identify::read_embedded(path).unwrap_or_default();
    // A Deadlock Mod Manager file carries its mod id in DMM's stamp (`dmm_stamp.rs`).
    if embedded.gamebanana_id.is_none()
        && let Some(stamp) = crate::dmm_stamp::read(path)
    {
        embedded.gamebanana_id = stamp.gamebanana_id();
        let file_name = file_name_of(path);
        if embedded.title.is_none() && pretty_name(&file_name) == file_name {
            embedded.title = stamp.original_stem().map(|stem| pretty_name(&stem));
        }
    }
    let file_name = file_name_of(path);
    let mut name = pretty_name(&file_name);
    if name == file_name
        && let Some(folder) = path.parent().and_then(|parent| parent.file_name())
    {
        let folder = folder.to_string_lossy();
        let pretty = pretty_name(&folder);
        if !pretty.is_empty() && !matches!(folder.to_ascii_lowercase().as_str(), "addons" | "citadel" | "game") {
            name = pretty;
        }
    }
    let title = embedded.title.as_deref().and_then(clean_imprint_text);
    let author = embedded.author.as_deref().and_then(clean_imprint_text);
    ForeignMod {
        name: title.unwrap_or(name),
        author,
        thumbnail_url: None,
        gamebanana_id: embedded.gamebanana_id,
        file: path.to_path_buf(),
        chunks,
        size_bytes: file_size(path),
        enabled_in_source: false,
        archive: false,
    }
}

// ---------------------------------------------------------------------------
// Plan
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum ImportAction {
    /// Copy into this free slot as `pakNN_dir.vpk.disabled`.
    Copy { slot: u16 },
    /// Install the archive into this slot through the install pipeline, disabled.
    Archive { slot: u16 },
    /// Already in the addon folder at this slot: only the name and preview are recorded.
    Adopt { slot: u16 },
    /// Already in the addon folder under a name the game ignores (Deadlock Mod Manager parks a
    /// switched-off mod as `<id>_pak01_dir.vpk`): renamed into this free slot as
    /// `pakNN_dir.vpk.disabled`, so the mod is not kept twice.
    Move { slot: u16 },
    Skip { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedImport {
    pub source: ForeignMod,
    pub action: ImportAction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPlan {
    pub kind: SourceKind,
    pub addons_dir: PathBuf,
    pub items: Vec<PlannedImport>,
}

impl ImportPlan {
    /// Items that write a file into the addon folder.
    pub fn copies(&self) -> usize {
        self.items
            .iter()
            .filter(|item| {
                matches!(
                    item.action,
                    ImportAction::Copy { .. } | ImportAction::Archive { .. } | ImportAction::Move { .. }
                )
            })
            .count()
    }
}

/// The lowest free slots, one per request, in order: past 99 they are in the extra addon folders.
/// `None` once every slot is taken. Pure.
pub fn assign_slots(used: &BTreeSet<u16>, count: usize) -> Vec<Option<u16>> {
    let mut free = (1..=crate::addons::MAX_SLOT).filter(|slot| !used.contains(slot));
    (0..count).map(|_| free.next()).collect()
}

/// Validate, deduplicate and slot every mod. Reads the addon folder and each VPK; writes nothing.
///
/// A mod whose directory VPK already sits in `game/citadel/addons` under a slot name is adopted
/// (metadata only). A mod whose bytes equal an installed slot is adopted for that slot. A VPK
/// that fails the payload rules, or references a chunk that is not next to it, is skipped with
/// the reason.
pub fn plan_import(kind: SourceKind, addons: &Path, mods: Vec<ForeignMod>) -> Result<ImportPlan> {
    let used = occupied_slots(addons)?;
    let installed = installed_dir_files(addons);
    let mut items = Vec::with_capacity(mods.len());
    let mut needs_slot = Vec::new();

    for source in mods {
        let action = if source.archive {
            None
        } else if let Some(slot) = slot_in_folder(&source.file, addons) {
            Some(ImportAction::Adopt { slot })
        } else if let Some(slot) = same_bytes_slot(&source, &installed) {
            Some(ImportAction::Adopt { slot })
        } else {
            check_vpk(&source).err().map(|reason| ImportAction::Skip { reason })
        };
        if action.is_none() {
            needs_slot.push(items.len());
        }
        items.push(PlannedImport {
            source,
            action: action.unwrap_or(ImportAction::Skip {
                reason: String::new(),
            }),
        });
    }

    let slots = assign_slots(&used, needs_slot.len());
    for (index, slot) in needs_slot.into_iter().zip(slots) {
        let archive = items[index].source.archive;
        let parked = !archive && directly_in(&items[index].source.file, addons);
        items[index].action = match slot {
            Some(slot) if archive => ImportAction::Archive { slot },
            Some(slot) if parked => ImportAction::Move { slot },
            Some(slot) => ImportAction::Copy { slot },
            None => ImportAction::Skip {
                reason: "Every addon slot from 01 to 99 is taken.".to_string(),
            },
        };
    }

    Ok(ImportPlan {
        kind,
        addons_dir: addons.to_path_buf(),
        items,
    })
}

/// The question a VPK asks before it installs (`install::ask_before_install`), if any.
fn vpk_ask(source: &ForeignMod) -> Option<String> {
    let directory = read_vpk_directory_with(&source.file, &ReadVpkOptions { keep_preload: false }).ok()?;
    let entries: Vec<String> = directory.entries.iter().map(|entry| entry.path.clone()).collect();
    crate::install::ask_before_install(&entries)
}

fn check_vpk(source: &ForeignMod) -> std::result::Result<(), String> {
    let directory = read_vpk_directory_with(&source.file, &ReadVpkOptions {
        keep_preload: false,
    })
    .map_err(|error| format!("Not a readable VPK: {error}"))?;
    let entries: Vec<String> = directory.entries.iter().map(|entry| entry.path.clone()).collect();
    let issues = validate_payload(&entries, &PayloadOptions::default());
    // A skeleton or gameplay data alone is a question for the player when the import runs
    // (`ApplyContext::allow_risky`), not a reason to leave the mod out of the review.
    let blocking = |issue: &&crate::payload::PayloadIssue| {
        issue.severity == crate::payload::Severity::Error && !matches!(issue.code, "skeleton" | "gameplay_data")
    };
    if issues.iter().any(|issue| blocking(&issue)) {
        let first = issues
            .iter()
            .find(blocking)
            .map(|issue| issue.message.clone())
            .unwrap_or_default();
        return Err(format!("Fails the payload rules: {first}"));
    }
    let indexes: BTreeSet<u16> = directory
        .entries
        .iter()
        .map(|entry| entry.archive_index)
        .filter(|index| *index != VPK_DIRECTORY_ARCHIVE)
        .collect();
    for index in indexes {
        if chunk_index_path(source, index).is_none() {
            return Err(format!("Chunk {index:03} is missing next to the VPK."));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Apply
// ---------------------------------------------------------------------------

/// What `apply_plan` needs besides the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyContext {
    pub game_root: PathBuf,
    /// Sigil's workspace, for archives that go through the install pipeline.
    pub workspace: PathBuf,
    /// The library store, see [`library_path`].
    pub library: PathBuf,
    /// The player chose Install anyway for mods that replace a skeleton or ship gameplay data
    /// (`install::ASKS_BEFORE_INSTALL`). Without it such an item fails with that question.
    pub allow_risky: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    /// `(slot, name)` for every mod written into the addon folder.
    pub imported: Vec<(u16, String)>,
    /// `(slot, name)` for mods already installed whose name and preview were recorded.
    pub adopted: Vec<(u16, String)>,
    /// `(name, reason)`.
    pub failed: Vec<(String, String)>,
}

/// Copy a confirmed import plan into `game/citadel/addons`. Game install write.
///
/// Call it only from an explicit user confirmation. For each `Copy` item it checks that the
/// source still has its planned size and that the slot is still free (no `pakNN_dir.vpk`, no
/// `.disabled`, no chunk), copies the chunks renamed to `pakNN_MMM.vpk`, then the directory
/// VPK as `pakNN_dir.vpk.disabled`, each through a temp file and a rename. The mod is off
/// until the user enables it. If any file of an item fails, the files written for that item
/// are removed and the next item continues. Nothing that exists is overwritten, so there is
/// nothing to back up. `Archive` items run [`crate::install::plan_install`] and
/// [`crate::install::apply_install_with`] with `land_disabled`, which validates the payload.
/// `Adopt` items write nothing to the game. Every success records its metadata in the library.
pub fn apply_plan(plan: &ImportPlan, context: &ApplyContext) -> Result<ImportReport> {
    let addons = addons_dir(&context.game_root);
    if addons != plan.addons_dir {
        return Err(Error::msg(format!(
            "The plan was made for {}, not {}. Nothing was written.",
            plan.addons_dir.display(),
            addons.display()
        )));
    }
    if !context.game_root.join("game").join("citadel").is_dir() {
        return Err(Error::msg(format!(
            "{} no longer holds game/citadel. Nothing was written.",
            context.game_root.display()
        )));
    }
    fs::create_dir_all(&addons)?;

    let mut report = ImportReport::default();
    let source_key = plan.kind.key();

    for item in &plan.items {
        let name = item.source.name.clone();
        let result = match &item.action {
            ImportAction::Skip { .. } => continue,
            ImportAction::Adopt { slot } => {
                let size = slot_dir_size(&addons, *slot);
                record(context, &item.source, *slot, size, source_key)
                    .map(|_| report.adopted.push((*slot, name.clone())))
            }
            ImportAction::Move { .. } | ImportAction::Copy { .. }
                if let Some(ask) = (!context.allow_risky && !crate::payload::allow_scripts())
                    .then(|| vpk_ask(&item.source))
                    .flatten() =>
            {
                Err(Error::msg(ask))
            }
            ImportAction::Move { slot } => move_item(&addons, &item.source, *slot).and_then(|size| {
                record(context, &item.source, *slot, size, source_key)
                    .map(|_| report.imported.push((*slot, name.clone())))
            }),
            ImportAction::Copy { slot } => copy_item(&addons, &item.source, *slot).and_then(|size| {
                record(context, &item.source, *slot, size, source_key)
                    .map(|_| report.imported.push((*slot, name.clone())))
            }),
            ImportAction::Archive { slot } => {
                install_archive(context, &item.source, *slot).and_then(|size| {
                    record(context, &item.source, *slot, size, source_key)
                        .map(|_| report.imported.push((*slot, name.clone())))
                })
            }
        };
        if let Err(error) = result {
            report.failed.push((name, error.to_string()));
        }
    }

    // Mods past slot 99 landed in extra folders, which gameinfo.gi has to mount.
    if report.imported.iter().any(|(slot, _)| crate::addons::folder_index(*slot) > 0)
        && let Err(error) = crate::addons::sync_overflow_mount(&addons)
    {
        report.failed.push((
            "gameinfo.gi".to_string(),
            format!("Mods past slot 99 were imported, but mounting their folder failed: {error}"),
        ));
    }

    Ok(report)
}

fn copy_item(addons: &Path, source: &ForeignMod, slot: u16) -> Result<u64> {
    if file_size(&source.file) != source.size_bytes || !source.file.is_file() {
        return Err(Error::msg(format!(
            "{} changed since the plan. Nothing was copied.",
            source.file.display()
        )));
    }
    if occupied_slots(addons)?.contains(&slot) {
        return Err(Error::msg(format!(
            "Slot {slot:02} was taken since the plan. Nothing was copied."
        )));
    }

    let mut written: Vec<PathBuf> = Vec::new();
    let outcome = (|| -> Result<u64> {
        for chunk in &source.chunks {
            let index = chunk_index_of(chunk).ok_or_else(|| {
                Error::msg(format!("{} is not named like a VPK chunk.", chunk.display()))
            })?;
            let target = crate::addons::slot_path(addons, slot, &format!("_{index:03}.vpk"));
            copy_new(chunk, &target)?;
            written.push(target);
        }
        let target = crate::addons::slot_path(addons, slot, &format!("_dir.vpk{DISABLED_SUFFIX}"));
        copy_new(&source.file, &target)?;
        written.push(target.clone());
        Ok(file_size(&target))
    })();

    if outcome.is_err() {
        for path in &written {
            let _ = fs::remove_file(path);
        }
    }
    outcome
}

/// Rename a file parked directly in the addon folder (and its chunks) into a free slot,
/// switched off. Same checks as [`copy_item`]; a failure puts back what was renamed.
fn move_item(addons: &Path, source: &ForeignMod, slot: u16) -> Result<u64> {
    if !source.file.is_file() || file_size(&source.file) != source.size_bytes {
        return Err(Error::msg(format!(
            "{} changed since the plan. Nothing was moved.",
            source.file.display()
        )));
    }
    if occupied_slots(addons)?.contains(&slot) {
        return Err(Error::msg(format!(
            "Slot {slot:02} was taken since the plan. Nothing was moved."
        )));
    }
    let mut moved: Vec<(PathBuf, PathBuf)> = Vec::new();
    let outcome = (|| -> Result<u64> {
        let mut pairs: Vec<(PathBuf, PathBuf)> = Vec::new();
        for chunk in &source.chunks {
            let index = chunk_index_of(chunk).ok_or_else(|| {
                Error::msg(format!("{} is not named like a VPK chunk.", chunk.display()))
            })?;
            pairs.push((chunk.clone(), crate::addons::slot_path(addons, slot, &format!("_{index:03}.vpk"))));
        }
        let target = crate::addons::slot_path(addons, slot, &format!("_dir.vpk{DISABLED_SUFFIX}"));
        pairs.push((source.file.clone(), target.clone()));
        for (from, to) in pairs {
            if to.exists() {
                return Err(Error::msg(format!("{} already exists. Nothing was overwritten.", to.display())));
            }
            if let Some(parent) = to.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::rename(&from, &to)?;
            moved.push((from, to));
        }
        Ok(file_size(&target))
    })();
    if outcome.is_err() {
        for (from, to) in moved.iter().rev() {
            let _ = fs::rename(to, from);
        }
    }
    outcome
}

fn install_archive(context: &ApplyContext, source: &ForeignMod, slot: u16) -> Result<u64> {
    use crate::install::{
        ApplyOptions, InstallRequest, PlanOptions, apply_install_with, plan_install,
    };
    let request = InstallRequest::new(source.file.display().to_string(), context.workspace.clone())?
        .with_slot(Some(slot));
    let options = PlanOptions {
        game_root: Some(context.game_root.clone()),
        allow_risky_once: context.allow_risky,
        ..PlanOptions::default()
    };
    let plan = plan_install(&request, &options)?;
    let record = apply_install_with(&plan, true, ApplyOptions { land_disabled: true })?;
    Ok(record.entry.vpk_bytes)
}

fn record(
    context: &ApplyContext,
    source: &ForeignMod,
    slot: u16,
    size_bytes: u64,
    source_key: &str,
) -> Result<()> {
    record_meta(&context.library, ModMeta {
        slot,
        size_bytes,
        name: source.name.clone(),
        author: source.author.clone(),
        thumbnail_url: source.thumbnail_url.clone(),
        gamebanana_id: source.gamebanana_id,
        source: source_key.to_string(),
        recorded_at: now_iso(),
    })
}

/// Copy to a path that must not exist yet, through a temp file and a rename.
fn copy_new(source: &Path, destination: &Path) -> Result<()> {
    if destination.exists() {
        return Err(Error::msg(format!(
            "{} already exists. Nothing was overwritten.",
            destination.display()
        )));
    }
    let temporary = destination.with_file_name(format!("{}.sigil-tmp", file_name_of(destination)));
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    if let Err(error) = fs::copy(source, &temporary) {
        let _ = fs::remove_file(&temporary);
        return Err(error.into());
    }
    if let Err(error) = fs::rename(&temporary, destination) {
        let _ = fs::remove_file(&temporary);
        return Err(error.into());
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn file_name_of(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn file_size(path: &Path) -> u64 {
    fs::metadata(path).map(|meta| meta.len()).unwrap_or(0)
}

fn is_http(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

fn is_plain_file_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\']) && name != "." && name != ".."
}

fn dmm_id(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(text) if !text.trim().is_empty() => Some(text.trim().to_string()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

/// `glamorous_geist_dir.vpk` becomes `Glamorous geist`; `pak03_dir.vpk` stays `pak03_dir.vpk`.
/// Copy markers and version noise are dropped: `Neon Haze (1)_dir.vpk` is `Neon Haze`.
fn pretty_name(file_name: &str) -> String {
    let lower = file_name.to_ascii_lowercase();
    if lower.starts_with("pak") && lower.len() >= 13 && lower[3..5].chars().all(|c| c.is_ascii_digit()) {
        // A bare slot says nothing; `local_vpk` uses its folder or its stamp instead.
        return file_name.to_string();
    }
    let mut stem = file_name.to_string();
    for suffix in [".disabled", ".vpk", ".zip", ".7z", ".rar", "_dir"] {
        if stem.to_ascii_lowercase().ends_with(suffix) {
            stem.truncate(stem.len() - suffix.len());
        }
    }
    let spaced: String = stem
        .chars()
        .map(|c| if c == '_' || c == '-' { ' ' } else { c })
        .collect();
    let trimmed = tidy_name(&spaced);
    if trimmed.is_empty() {
        return file_name.to_string();
    }
    let mut chars = trimmed.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => file_name.to_string(),
    }
}

/// Imprint text is whatever the VPK's author wrote, and it names mods the player never typed.
/// Control, bidi and zero-width characters go (a bidi override can disguise a name), whitespace
/// collapses, the length is capped, and nothing left means absent. Grimoire's
/// `cleanImprintText`, on the same ranges.
fn clean_imprint_text(value: &str) -> Option<String> {
    const MAX: usize = 120;
    let mut cleaned = String::with_capacity(value.len());
    for c in value.chars() {
        let ignored = matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}');
        if ignored {
            continue;
        }
        cleaned.push(if c.is_control() { ' ' } else { c });
    }
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let capped: String = collapsed.chars().take(MAX).collect();
    let capped = capped.trim_end().to_string();
    (!capped.is_empty()).then_some(capped)
}

/// The last whitespace-separated token, without surrounding brackets.
fn last_token(name: &str) -> (&str, &str) {
    let trimmed = name.trim_end();
    let start = trimmed.rfind(char::is_whitespace).map_or(0, |index| index + 1);
    (&trimmed[..start], &trimmed[start..])
}

/// `true` for a version token such as `v1.2`, `1.2.3` or `[v2.0]`.
fn is_version_token(token: &str) -> bool {
    let token = token.trim_matches(|c| "()[]{}".contains(c));
    let token = token.strip_prefix(['v', 'V']).unwrap_or(token);
    let parts: Vec<&str> = token.split('.').collect();
    (2..=4).contains(&parts.len())
        && parts.iter().all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
}

/// Drop copy markers (`(1)`, `- Copy`) and version noise from a name read off a file, folder or
/// stamp. A name that is nothing but noise keeps its original text.
fn tidy_name(name: &str) -> String {
    let mut out = name.split_whitespace().collect::<Vec<_>>().join(" ");
    loop {
        let lower = out.to_ascii_lowercase();
        let mut cut = [" (copy)", " [copy]", " - copy", " copy", "-copy", "_copy"]
            .iter()
            .find_map(|marker| {
                if lower.ends_with(marker) {
                    Some(out.len() - marker.len())
                } else {
                    None
                }
            });
        if cut.is_none() {
            let (rest, token) = last_token(&out);
            let bare = token.trim_matches(|c| "()[]{}".contains(c));
            let copy_number = !bare.is_empty() && bare.chars().all(|c| c.is_ascii_digit());
            if copy_number || is_version_token(token) {
                cut = Some(rest.len());
            }
        }
        let Some(cut) = cut else { break };
        let trimmed = out[..cut].trim_end_matches([' ', '-', '_', '(', '[', '.']).trim_end().to_string();
        if trimmed.chars().count() < 3 {
            break;
        }
        out = trimmed;
    }
    if out.is_empty() { name.trim().to_string() } else { out }
}

/// `<stem>_dir.vpk` files in one folder (not recursive), each with its `<stem>_NNN.vpk` chunks.
fn dir_vpks_in(folder: &Path) -> Vec<(PathBuf, Vec<PathBuf>)> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut found: Vec<(PathBuf, Vec<PathBuf>)> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && file_name_of(path).to_ascii_lowercase().ends_with("_dir.vpk"))
        .map(|path| {
            let chunks = chunks_for(&path);
            (path, chunks)
        })
        .collect();
    found.sort();
    found
}

/// `dir_vpks_in` one level deep as well, for download caches.
fn dir_vpks_under(folder: &Path) -> Vec<(PathBuf, Vec<PathBuf>)> {
    let mut found = dir_vpks_in(folder);
    if let Ok(entries) = fs::read_dir(folder) {
        let mut nested: Vec<PathBuf> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .collect();
        nested.sort();
        for dir in nested {
            found.extend(dir_vpks_in(&dir));
        }
    }
    found
}

/// Chunk files next to a directory VPK: `<stem>_dir.vpk` owns `<stem>_000.vpk` and up.
fn chunks_for(dir_file: &Path) -> Vec<PathBuf> {
    let name = file_name_of(dir_file);
    let lower = name.to_ascii_lowercase();
    let Some(stem_len) = lower.find("_dir.vpk") else {
        return Vec::new();
    };
    let stem = lower[..stem_len].to_string();
    let Some(folder) = dir_file.parent() else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut chunks: Vec<(u16, PathBuf)> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter_map(|path| {
            let other = file_name_of(&path).to_ascii_lowercase();
            let rest = other.strip_prefix(&stem)?.strip_prefix('_')?.strip_suffix(".vpk")?;
            if rest.len() != 3 || !rest.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            rest.parse::<u16>().ok().map(|index| (index, path))
        })
        .collect();
    chunks.sort();
    chunks.into_iter().map(|(_, path)| path).collect()
}

fn chunk_index_of(chunk: &Path) -> Option<u16> {
    let name = file_name_of(chunk).to_ascii_lowercase();
    let rest = name.strip_suffix(".vpk")?;
    let digits = rest.rsplit('_').next()?;
    (digits.len() == 3 && digits.chars().all(|c| c.is_ascii_digit()))
        .then(|| digits.parse().ok())
        .flatten()
}

fn chunk_index_path(source: &ForeignMod, index: u16) -> Option<&PathBuf> {
    source
        .chunks
        .iter()
        .find(|chunk| chunk_index_of(chunk) == Some(index))
}

/// Whether `file` sits directly in the addon folder (whatever its name).
fn directly_in(file: &Path, addons: &Path) -> bool {
    let Some(parent) = file.parent() else {
        return false;
    };
    match (fs::canonicalize(parent), fs::canonicalize(addons)) {
        (Ok(a), Ok(b)) => a == b,
        _ => parent == addons,
    }
}

/// The slot of a file that already sits directly in the addon folder under a slot name.
fn slot_in_folder(file: &Path, addons: &Path) -> Option<u16> {
    let parent = file.parent()?;
    let same = match (fs::canonicalize(parent), fs::canonicalize(addons)) {
        (Ok(a), Ok(b)) => a == b,
        _ => parent == addons,
    };
    if !same {
        return None;
    }
    let name = file_name_of(file).to_ascii_lowercase();
    let rest = name.strip_prefix("pak")?;
    let slot: u16 = rest.get(..2)?.parse().ok()?;
    let tail = rest.get(2..)?;
    ((1..=99).contains(&slot) && (tail == "_dir.vpk" || tail == "_dir.vpk.disabled")).then_some(slot)
}

/// `(slot, path, size)` for every directory VPK in the addon folder, either name.
fn installed_dir_files(addons: &Path) -> Vec<(u16, PathBuf, u64)> {
    let Ok(entries) = fs::read_dir(addons) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter_map(|path| {
            let slot = slot_in_folder(&path, addons)?;
            let size = file_size(&path);
            Some((slot, path, size))
        })
        .collect()
}

/// An installed slot whose directory VPK has the same bytes as `source`.
fn same_bytes_slot(source: &ForeignMod, installed: &[(u16, PathBuf, u64)]) -> Option<u16> {
    let candidates: Vec<&(u16, PathBuf, u64)> = installed
        .iter()
        .filter(|(_, _, size)| *size == source.size_bytes && *size > 0)
        .collect();
    if candidates.is_empty() {
        return None;
    }
    let wanted = fs::read(&source.file).ok()?;
    candidates
        .into_iter()
        .find(|(_, path, _)| fs::read(path).map(|bytes| bytes == wanted).unwrap_or(false))
        .map(|(slot, _, _)| *slot)
}

fn slot_dir_size(addons: &Path, slot: u16) -> u64 {
    let enabled = crate::addons::slot_path(addons, slot, "_dir.vpk");
    if enabled.is_file() {
        return file_size(&enabled);
    }
    file_size(&crate::addons::slot_path(addons, slot, &format!("_dir.vpk{DISABLED_SUFFIX}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vpk_write::{PackOptions, pack_vpk};

    fn scratch(name: &str) -> PathBuf {
        let root = std::env::temp_dir()
            .join("sigil-import-test")
            .join(format!("{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    fn fake_game(root: &Path) -> PathBuf {
        let game = root.join("Deadlock");
        fs::create_dir_all(game.join("game").join("citadel").join("addons")).unwrap();
        game
    }

    /// A real directory VPK through the crate writer, renamed to `name` in `folder`.
    fn make_vpk(folder: &Path, name: &str, paths: &[(&str, &[u8])]) -> PathBuf {
        let work = folder.join(format!(".work-{name}"));
        let staging = work.join("staging");
        for (path, data) in paths {
            let target = staging.join(path);
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(target, data).unwrap();
        }
        let packed = pack_vpk(&PackOptions::new(staging, work.join("out"), "pak01")).unwrap();
        fs::create_dir_all(folder).unwrap();
        let target = folder.join(name);
        fs::copy(&packed.dir_path, &target).unwrap();
        let stem = name.trim_end_matches("dir.vpk");
        for chunk in &packed.chunk_paths {
            let index = chunk_index_of(chunk).unwrap();
            fs::copy(chunk, folder.join(format!("{stem}{index:03}.vpk"))).unwrap();
        }
        let _ = fs::remove_dir_all(&work);
        target
    }

    #[test]
    fn assigns_the_lowest_free_slots_in_order() {
        let used: BTreeSet<u16> = [1, 2, 4].into_iter().collect();
        assert_eq!(assign_slots(&used, 3), vec![Some(3), Some(5), Some(6)]);
        // Past 99 the slots carry on into the extra addon folders.
        let main_full: BTreeSet<u16> = (1..=98).collect();
        assert_eq!(assign_slots(&main_full, 2), vec![Some(99), Some(100)]);
        let full: BTreeSet<u16> = (1..crate::addons::MAX_SLOT).collect();
        assert_eq!(assign_slots(&full, 2), vec![Some(crate::addons::MAX_SLOT), None]);
    }

    #[test]
    fn library_round_trips_and_matches_on_slot_and_size() {
        let root = scratch("library");
        let path = library_path(&root);
        assert_eq!(read_library(&path).unwrap(), Library::default());

        let meta = ModMeta {
            slot: 3,
            size_bytes: 120,
            name: "Violet recolor".to_string(),
            thumbnail_url: Some("https://images.gamebanana.com/x.jpg".to_string()),
            gamebanana_id: Some(715100),
            source: "browse".to_string(),
            ..ModMeta::default()
        };
        record_meta(&path, meta.clone()).unwrap();
        record_meta(&path, ModMeta { name: "Replaced".to_string(), ..meta.clone() }).unwrap();

        let library = read_library(&path).unwrap();
        assert_eq!(library.mods.len(), 1);
        assert_eq!(library.find(3, 120).unwrap().name, "Replaced");
        assert!(library.find(3, 121).is_none());
        assert!(library.find(4, 120).is_none());
        let _ = fs::remove_dir_all(&root);
    }

    fn browse_meta(slot: u16, id: u64) -> ModMeta {
        ModMeta {
            slot,
            size_bytes: 4,
            name: format!("Mod {id}"),
            gamebanana_id: Some(id),
            source: "browse".to_string(),
            ..ModMeta::default()
        }
    }

    #[test]
    fn prune_drops_entries_whose_files_are_gone_and_keeps_the_rest() {
        let root = scratch("prune");
        let game = fake_game(&root);
        let addons = addons_dir(&game);
        let path = library_path(&root);
        // On, off, in the second folder, and two deleted by hand.
        fs::write(addons.join("pak01_dir.vpk"), b"abcd").unwrap();
        fs::write(addons.join(format!("pak02_dir.vpk{DISABLED_SUFFIX}")), b"abcd").unwrap();
        let second = crate::addons::slot_path(&addons, 105, "_dir.vpk");
        fs::create_dir_all(second.parent().unwrap()).unwrap();
        fs::write(&second, b"abcd").unwrap();
        for (slot, id) in [(1, 11), (2, 12), (105, 15), (3, 13), (4, 14)] {
            record_meta(&path, browse_meta(slot, id)).unwrap();
        }
        let gone = prune_missing(&path, &addons).unwrap();
        let mut gone_ids: Vec<u64> = gone.iter().filter_map(|m| m.gamebanana_id).collect();
        gone_ids.sort_unstable();
        assert_eq!(gone_ids, vec![13, 14]);
        let kept: Vec<u16> = read_library(&path).unwrap().mods.iter().map(|m| m.slot).collect();
        assert_eq!(kept, vec![1, 2, 105]);
        // A second pass has nothing to do.
        assert!(prune_missing(&path, &addons).unwrap().is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn prune_never_empties_the_store_when_the_addon_folder_is_missing() {
        let root = scratch("prune-missing-folder");
        let path = library_path(&root);
        record_meta(&path, browse_meta(1, 11)).unwrap();
        let gone = prune_missing(&path, &root.join("unplugged").join("addons")).unwrap();
        assert!(gone.is_empty());
        assert_eq!(read_library(&path).unwrap().mods.len(), 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_trashed_mod_leaves_the_store_and_undo_brings_it_back() {
        let root = scratch("prune-trash");
        let game = fake_game(&root);
        let addons = addons_dir(&game);
        let path = library_path(&root);
        let trash = root.join("trash");
        fs::write(addons.join("pak01_dir.vpk"), b"abcd").unwrap();
        record_meta(&path, browse_meta(1, 11)).unwrap();
        let entry = crate::trash::trash_slot(&game, &trash, 1, Some(browse_meta(1, 11)), true).unwrap();
        // Whether or not the delete dropped the entry itself, the next scan does.
        let gone = prune_missing(&path, &addons).unwrap();
        assert_eq!(gone.len(), 1);
        assert!(read_library(&path).unwrap().mods.is_empty());
        // Undo: the trash record holds the entry.
        let report = crate::trash::restore(&entry.dir, true).unwrap();
        record_meta(&path, report.meta.unwrap()).unwrap();
        assert!(prune_missing(&path, &addons).unwrap().is_empty());
        assert_eq!(read_library(&path).unwrap().mods[0].gamebanana_id, Some(11));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn another_managers_record_of_a_gone_file_does_not_name_it_again() {
        let root = scratch("prune-foreign");
        let game = fake_game(&root);
        let addons = addons_dir(&game);
        let path = library_path(&root);
        let file = addons.join("pak03_dir.vpk");
        let source = DetectedSource {
            kind: SourceKind::Dmm,
            root: root.clone(),
            mods: vec![ForeignMod {
                name: "From DMM".to_string(),
                gamebanana_id: Some(33),
                file: file.clone(),
                size_bytes: 4,
                ..ForeignMod::default()
            }],
            warnings: Vec::new(),
        };
        fs::write(&file, b"abcd").unwrap();
        assert_eq!(name_known_slots(std::slice::from_ref(&source), &addons, &path).unwrap().len(), 1);
        fs::remove_file(&file).unwrap();
        assert_eq!(prune_missing(&path, &addons).unwrap().len(), 1);
        // DMM still lists the file; it is gone, so it names nothing.
        assert!(name_known_slots(std::slice::from_ref(&source), &addons, &path).unwrap().is_empty());
        assert!(read_library(&path).unwrap().mods.is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detects_grimoire_and_lists_its_parked_and_overflow_mods() {
        let root = scratch("grimoire");
        let game = fake_game(&root);
        let citadel = game.join("game").join("citadel");
        let config = root.join("config");
        let user_data = config.join(GRIMOIRE_DIR_NAME);
        fs::create_dir_all(&user_data).unwrap();
        fs::write(
            user_data.join("mod-metadata.json"),
            r#"{
                "pak01_dir.vpk": {"modName": "Enabled one", "gameBananaId": 11},
                "glamorous_geist_dir.vpk": {"modName": "Glamorous Geist", "author": "ash",
                    "thumbnailUrl": "https://images.gamebanana.com/g.jpg", "gameBananaId": 22},
                "addons2/pak01_dir.vpk": {"modName": "Overflow"}
            }"#,
        )
        .unwrap();
        let payload: &[(&str, &[u8])] = &[("materials/a.vmat_c", b"a")];
        make_vpk(&citadel.join("addons"), "pak01_dir.vpk", payload);
        make_vpk(&citadel.join("addons").join(".disabled"), "glamorous_geist_dir.vpk", &[("materials/b.vmat_c", b"b")]);
        make_vpk(&citadel.join("addons2"), "pak01_dir.vpk", &[("materials/c.vmat_c", b"c")]);

        let roots = DetectRoots { config: vec![config], data: Vec::new() };
        let sources = detect_sources(&roots, Some(&game));
        assert_eq!(sources.len(), 1);
        let source = &sources[0];
        assert_eq!(source.kind, SourceKind::Grimoire);
        let names: Vec<&str> = source.mods.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, vec!["Enabled one", "Glamorous Geist", "Overflow"]);
        let geist = &source.mods[1];
        assert_eq!(geist.author.as_deref(), Some("ash"));
        assert_eq!(geist.gamebanana_id, Some(22));
        assert!(!geist.enabled_in_source);
        assert_eq!(geist.chunks.len(), 1);

        // The enabled one is already in addons: adopted, never copied.
        let addons = addons_dir(&game);
        let plan = plan_import(SourceKind::Grimoire, &addons, source.mods.clone()).unwrap();
        assert_eq!(plan.items[0].action, ImportAction::Adopt { slot: 1 });
        assert_eq!(plan.items[1].action, ImportAction::Copy { slot: 2 });
        assert_eq!(plan.items[2].action, ImportAction::Copy { slot: 3 });
        assert_eq!(plan.copies(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detects_dmm_from_state_and_manifest() {
        let root = scratch("dmm");
        let game = fake_game(&root);
        let addons = addons_dir(&game);
        let data = root.join("data");
        let app = data.join(DMM_IDENTIFIER);
        fs::create_dir_all(&app).unwrap();
        let inner = serde_json::json!({
            "state": {"localMods": [
                {"remoteId": "715100", "name": "Asa Mitaka over Paige", "author": "toast",
                 "images": ["https://images.gamebanana.com/a.jpg"]},
                {"remoteId": "local-0f8fad5b-d9cb-469f-a165-70867728950e", "name": "My local"}
            ]},
            "version": 3
        });
        fs::write(
            app.join("state.json"),
            serde_json::json!({"local-config": inner.to_string()}).to_string(),
        )
        .unwrap();
        make_vpk(&addons, "715100_pak01_dir.vpk", &[("materials/a.vmat_c", b"a")]);
        fs::write(
            addons.join(".dmm.json"),
            r#"{"version":3,"mods":{
                "715100":{"enabled":false,"shard":1,"currentVpks":[],"disabledVpks":["715100_pak01_dir.vpk"]},
                "local-0f8fad5b-d9cb-469f-a165-70867728950e":{"enabled":false,"currentVpks":[],"disabledVpks":["gone.vpk"]}
            }}"#,
        )
        .unwrap();

        let roots = DetectRoots { config: Vec::new(), data: vec![data] };
        let sources = detect_sources(&roots, Some(&game));
        assert_eq!(sources.len(), 1);
        let source = &sources[0];
        assert_eq!(source.kind, SourceKind::Dmm);
        assert_eq!(source.mods.len(), 1, "{:?}", source.warnings);
        let asa = &source.mods[0];
        assert_eq!(asa.name, "Asa Mitaka over Paige");
        assert_eq!(asa.gamebanana_id, Some(715100));
        assert_eq!(asa.thumbnail_url.as_deref(), Some("https://images.gamebanana.com/a.jpg"));
        assert_eq!(asa.chunks.len(), 1);
        assert!(source.warnings.iter().any(|w| w.contains("My local")));

        // The parked file is in addons but not under a slot name: it is moved, not copied.
        let plan = plan_import(SourceKind::Dmm, &addons, source.mods.clone()).unwrap();
        assert_eq!(plan.items[0].action, ImportAction::Move { slot: 1 });
        let _ = fs::remove_dir_all(&root);
    }

    /// A Deadlock Mod Manager default profile as DMM 2.x leaves it: switched-on mods as plain
    /// `pakNN_dir.vpk` in `citadel/addons` (one mod with two files), a switched-off mod parked
    /// as `<id>_pak01_dir.vpk`, names in `state.json` (here under a profile that is not the
    /// active one), slots in `.dmm.json`.
    fn dmm_profile(root: &Path) -> (PathBuf, DetectRoots) {
        let game = fake_game(root);
        let addons = addons_dir(&game);
        let config = root.join("roaming");
        let app = config.join(DMM_IDENTIFIER);
        fs::create_dir_all(&app).unwrap();
        let inner = serde_json::json!({
            "state": {
                "localMods": [],
                "activeProfileId": "other",
                "profiles": {
                    "default": {"isDefault": true, "folderName": null, "mods": [
                        {"remoteId": "501", "name": "Neon Haze", "author": "ana"},
                        {"remoteId": "502", "name": "Gold Abrams Pack", "author": "bo"},
                        {"remoteId": "503", "name": "Quiet Footsteps"},
                        {"remoteId": "504", "name": "Parked Skin"}
                    ]},
                    "other": {"isDefault": false, "folderName": "other", "mods": []}
                }
            },
            "version": 3
        });
        fs::write(app.join("state.json"), serde_json::json!({"local-config": inner.to_string()}).to_string()).unwrap();
        make_vpk(&addons, "pak01_dir.vpk", &[("materials/a.vmat_c", b"a")]);
        make_vpk(&addons, "pak02_dir.vpk", &[("materials/b1.vmat_c", b"b1")]);
        make_vpk(&addons, "pak03_dir.vpk", &[("materials/b2.vmat_c", b"b2")]);
        make_vpk(&addons, "pak04_dir.vpk", &[("sounds/c.vsnd_c", b"c")]);
        make_vpk(&addons, "504_pak01_dir.vpk", &[("materials/d.vmat_c", b"d")]);
        fs::write(
            addons.join(".dmm.json"),
            r#"{"version":3,"mods":{
                "501":{"enabled":true,"shard":1,"currentVpks":["pak01_dir.vpk"],"disabledVpks":[],"originalVpkNames":["pak01_dir.vpk"]},
                "502":{"enabled":true,"shard":1,"currentVpks":["pak02_dir.vpk","pak03_dir.vpk"],"disabledVpks":[],"originalVpkNames":["pak01_dir.vpk","pak02_dir.vpk"]},
                "503":{"enabled":true,"shard":1,"currentVpks":["pak04_dir.vpk"],"disabledVpks":[]},
                "504":{"enabled":false,"shard":1,"currentVpks":[],"disabledVpks":["504_pak01_dir.vpk"]}
            }}"#,
        )
        .unwrap();
        (game, DetectRoots { config: vec![config], data: Vec::new() })
    }

    fn names_by_slot(library: &Path, game: &Path) -> Vec<(u16, Option<String>)> {
        let library = read_library(library).unwrap();
        crate::addons::list_installed(game)
            .unwrap()
            .iter()
            .map(|addon| (addon.slot, library.find(addon.slot, addon.size_bytes).map(|m| m.name.clone())))
            .collect()
    }

    #[test]
    fn dmm_files_already_in_addons_are_named_at_first_start() {
        let root = scratch("dmm-first-start");
        let (game, roots) = dmm_profile(&root);
        let addons = addons_dir(&game);
        let library = library_path(&root.join("app"));

        // What the player saw: four slots and no names for any of them.
        assert!(names_by_slot(&library, &game).iter().all(|(_, name)| name.is_none()));

        let sources = detect_sources(&roots, Some(&game));
        let named = name_known_slots(&sources, &addons, &library).unwrap();
        assert_eq!(named.len(), 4);
        assert_eq!(
            names_by_slot(&library, &game),
            vec![
                (1, Some("Neon Haze".to_string())),
                (2, Some("Gold Abrams Pack".to_string())),
                (3, Some("Gold Abrams Pack".to_string())),
                (4, Some("Quiet Footsteps".to_string())),
            ]
        );
        assert_eq!(read_library(&library).unwrap().find(1, file_size(&addons.join("pak01_dir.vpk"))).unwrap().gamebanana_id, Some(501));
        // Running again names nothing new and never renames a slot Sigil knows.
        assert!(name_known_slots(&sources, &addons, &library).unwrap().is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn dmm_import_adopts_in_place_and_moves_parked_files_without_duplicates() {
        let root = scratch("dmm-import");
        let (game, roots) = dmm_profile(&root);
        let addons = addons_dir(&game);
        let source = detect_sources(&roots, Some(&game)).remove(0);
        assert_eq!(source.mods.len(), 5, "{:?}", source.warnings);

        let plan = plan_import(SourceKind::Dmm, &addons, source.mods.clone()).unwrap();
        let actions: Vec<ImportAction> = plan.items.iter().map(|item| item.action.clone()).collect();
        assert_eq!(
            actions,
            vec![
                ImportAction::Adopt { slot: 1 },
                ImportAction::Adopt { slot: 2 },
                ImportAction::Adopt { slot: 3 },
                ImportAction::Adopt { slot: 4 },
                ImportAction::Move { slot: 5 },
            ]
        );
        let context = ApplyContext {
            game_root: game.clone(),
            workspace: root.join("workspace"),
            library: library_path(&root.join("app")),
            allow_risky: false,
        };
        let report = apply_plan(&plan, &context).unwrap();
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        assert_eq!(report.imported, vec![(5, "Parked Skin".to_string())]);

        // Five mods, five slots, every one named; the parked file is gone, not doubled.
        let names = names_by_slot(&context.library, &game);
        assert_eq!(names.len(), 5);
        assert!(names.iter().all(|(_, name)| name.is_some()), "{names:?}");
        assert!(!addons.join("504_pak01_dir.vpk").exists());
        assert!(addons.join("pak05_dir.vpk.disabled").is_file());
        assert!(addons.join("pak05_000.vpk").is_file());
        let vpks = fs::read_dir(&addons)
            .unwrap()
            .flatten()
            .filter(|e| file_name_of(&e.path()).contains("_dir.vpk"))
            .count();
        assert_eq!(vpks, 5);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn dmm_mods_the_player_switched_off_in_sigil_keep_their_names() {
        let root = scratch("dmm-switched-off");
        let (game, roots) = dmm_profile(&root);
        let addons = addons_dir(&game);
        // The report: the player turned the nameless rows off in Sigil before any import.
        for slot in 1..=4u16 {
            crate::addons::set_enabled(&game, slot, false, true).unwrap();
        }
        let sources = detect_sources(&roots, Some(&game));
        let library = library_path(&root.join("app"));
        assert_eq!(name_known_slots(&sources, &addons, &library).unwrap().len(), 4);
        assert!(names_by_slot(&library, &game).iter().all(|(_, name)| name.is_some()));
        // And an import after that still copies nothing it already has.
        let plan = plan_import(SourceKind::Dmm, &addons, sources[0].mods.clone()).unwrap();
        assert_eq!(plan.items.iter().filter(|i| matches!(i.action, ImportAction::Copy { .. })).count(), 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn dmm_stamps_find_renamed_and_unclaimed_files() {
        let root = scratch("dmm-stamp");
        let game = fake_game(&root);
        let addons = addons_dir(&game);
        let data = root.join("data");
        fs::create_dir_all(data.join(DMM_IDENTIFIER)).unwrap();
        let stamp = |id: &str, original: &str| {
            format!(r#"{{"version":1,"id":"f{id}","modId":"{id}","originalName":"{original}","issuedAt":1,"contentHash":"x"}}"#)
        };
        let renamed = stamp("715100", "asa_paige_dir.vpk");
        let orphan = stamp("612000", "neon_haze_dir.vpk");
        // The manifest says pak01, but the player renamed the file to pak05.
        make_vpk(&addons, "pak05_dir.vpk", &[("materials/a.vmat_c", b"a"), (crate::dmm_stamp::STAMP_PATH, renamed.as_bytes())]);
        make_vpk(&addons, "pak09_dir.vpk", &[("materials/b.vmat_c", b"b"), (crate::dmm_stamp::STAMP_PATH, orphan.as_bytes())]);
        make_vpk(&addons, "pak11_dir.vpk", &[("materials/c.vmat_c", b"c")]);
        fs::write(
            addons.join(".dmm.json"),
            r#"{"version":3,"mods":{"715100":{"enabled":true,"shard":1,"currentVpks":["pak01_dir.vpk"],"disabledVpks":[]}}}"#,
        )
        .unwrap();

        let roots = DetectRoots { config: Vec::new(), data: vec![data] };
        let sources = detect_sources(&roots, Some(&game));
        let source = &sources[0];
        assert_eq!(source.kind, SourceKind::Dmm);
        let found: Vec<(&str, Option<u64>, String)> = source
            .mods
            .iter()
            .map(|m| (m.name.as_str(), m.gamebanana_id, file_name_of(&m.file)))
            .collect();
        assert_eq!(
            found,
            vec![
                ("Mod 715100", Some(715_100), "pak05_dir.vpk".to_string()),
                ("Neon haze", Some(612_000), "pak09_dir.vpk".to_string()),
            ]
        );

        // A picked file with no addoninfo still names its mod through the stamp.
        let picked = local_mods(&[addons.join("pak09_dir.vpk")]);
        assert_eq!((picked[0].name.as_str(), picked[0].gamebanana_id), ("Neon haze", Some(612_000)));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn nothing_is_detected_on_a_clean_machine() {
        let root = scratch("clean");
        let game = fake_game(&root);
        let roots = DetectRoots { config: vec![root.join("c")], data: vec![root.join("d")] };
        assert!(detect_sources(&roots, Some(&game)).is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn plan_skips_denied_payloads_and_missing_chunks() {
        let root = scratch("plan-skip");
        let game = fake_game(&root);
        let addons = addons_dir(&game);
        let picked = root.join("picked");
        let bad = make_vpk(&picked, "bad_dir.vpk", &[("bin/tool.exe", b"MZ")]);
        let chunked = make_vpk(&picked, "chunked_dir.vpk", &[("materials/a.vmat_c", b"a")]);
        fs::remove_file(picked.join("chunked_000.vpk")).unwrap();

        let plan = plan_import(SourceKind::Local, &addons, local_mods(&[bad, chunked])).unwrap();
        assert!(matches!(&plan.items[0].action, ImportAction::Skip { reason } if reason.contains("payload")));
        assert!(matches!(&plan.items[1].action, ImportAction::Skip { reason } if reason.contains("Chunk 000")));
        assert_eq!(plan.copies(), 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_dropped_skeleton_mod_asks_then_imports_switched_off_when_allowed() {
        let root = scratch("plan-skeleton");
        let game = fake_game(&root);
        let addons = addons_dir(&game);
        let picked = root.join("picked");
        let yamato = make_vpk(
            &picked,
            "yamato_dir.vpk",
            &[
                ("models/heroes_staging/yamato_v2/yamato.vnmskel_c", b"s"),
                ("models/heroes_staging/yamato_v2/yamato.vmdl_c", b"m"),
            ],
        );
        let plan = plan_import(SourceKind::Local, &addons, local_mods(&[yamato])).unwrap();
        assert!(matches!(plan.items[0].action, ImportAction::Copy { .. }), "a skeleton is a question, not a skip");
        let mut context = ApplyContext {
            game_root: game.clone(),
            workspace: root.join("workspace"),
            library: library_path(&root.join("app")),
            allow_risky: false,
        };
        let report = apply_plan(&plan, &context).unwrap();
        assert!(report.imported.is_empty());
        let ask = crate::install::install_ask(&report.failed[0].1).unwrap();
        assert_eq!(ask.heroes, vec!["Yamato".to_string()]);
        assert!(!addons.join("pak01_dir.vpk.disabled").exists(), "nothing was written before the answer");
        context.allow_risky = true;
        let report = apply_plan(&plan, &context).unwrap();
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        assert!(addons.join("pak01_dir.vpk.disabled").is_file(), "it lands switched off");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn apply_copies_disabled_into_free_slots_and_records_metadata() {
        let root = scratch("apply");
        let game = fake_game(&root);
        let addons = addons_dir(&game);
        // Slot 01 is the user's own disabled mod; it must stay untouched.
        fs::write(addons.join("pak01_dir.vpk.disabled"), b"mine").unwrap();
        let picked = root.join("picked");
        let one = make_vpk(&picked, "violet_dir.vpk", &[("materials/a.vmat_c", b"a")]);
        let same_as_installed = make_vpk(&picked, "copy_dir.vpk", &[("materials/z.vmat_c", b"z")]);
        fs::copy(&same_as_installed, addons.join("pak05_dir.vpk")).unwrap();

        let mut mods = local_mods(&[one, same_as_installed]);
        mods[0].thumbnail_url = Some("https://images.gamebanana.com/v.jpg".to_string());
        let plan = plan_import(SourceKind::Local, &addons, mods).unwrap();
        assert_eq!(plan.items[0].action, ImportAction::Copy { slot: 2 });
        assert_eq!(plan.items[1].action, ImportAction::Adopt { slot: 5 });

        let context = ApplyContext {
            game_root: game.clone(),
            workspace: root.join("workspace"),
            library: library_path(&root.join("app")),
            allow_risky: false,
        };
        let report = apply_plan(&plan, &context).unwrap();
        assert_eq!(report.imported, vec![(2, "Violet".to_string())]);
        assert_eq!(report.adopted, vec![(5, "Copy".to_string())]);
        assert!(report.failed.is_empty());

        assert!(addons.join("pak02_dir.vpk.disabled").is_file());
        assert!(!addons.join("pak02_dir.vpk").exists());
        assert!(addons.join("pak02_000.vpk").is_file());
        assert_eq!(fs::read(addons.join("pak01_dir.vpk.disabled")).unwrap(), b"mine");
        assert!(fs::read_dir(&addons).unwrap().flatten().all(|e| !file_name_of(&e.path()).ends_with(".sigil-tmp")));

        // The slot shows up as an off addon, and the switch turns it on.
        let listed = crate::addons::list_installed(&game).unwrap();
        let two = listed.iter().find(|addon| addon.slot == 2).unwrap();
        assert!(!two.enabled);
        assert_eq!(two.entry_count, Some(1));
        crate::addons::set_enabled(&game, 2, true, true).unwrap();

        let library = read_library(&context.library).unwrap();
        let size = file_size(&addons.join("pak02_dir.vpk"));
        let meta = library.find(2, size).unwrap();
        assert_eq!(meta.name, "Violet");
        assert_eq!(meta.source, "local");
        assert!(library.find(5, file_size(&addons.join("pak05_dir.vpk"))).is_some());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn apply_refuses_a_slot_taken_after_planning_and_leaves_no_partial_files() {
        let root = scratch("apply-race");
        let game = fake_game(&root);
        let addons = addons_dir(&game);
        let picked = root.join("picked");
        let one = make_vpk(&picked, "late_dir.vpk", &[("materials/a.vmat_c", b"a")]);
        let plan = plan_import(SourceKind::Local, &addons, local_mods(&[one])).unwrap();
        assert_eq!(plan.items[0].action, ImportAction::Copy { slot: 1 });

        // Something else lands in slot 01 between plan and apply.
        fs::write(addons.join("pak01_dir.vpk"), b"someone else").unwrap();
        let context = ApplyContext {
            game_root: game.clone(),
            workspace: root.join("workspace"),
            library: library_path(&root.join("app")),
            allow_risky: false,
        };
        let report = apply_plan(&plan, &context).unwrap();
        assert!(report.imported.is_empty());
        assert_eq!(report.failed.len(), 1);
        assert_eq!(fs::read(addons.join("pak01_dir.vpk")).unwrap(), b"someone else");
        assert!(!addons.join("pak01_000.vpk").exists());
        assert!(!addons.join("pak01_dir.vpk.disabled").exists());

        // A plan for another game folder is refused outright.
        let other = ApplyContext { game_root: root.join("Elsewhere"), ..context };
        assert!(apply_plan(&plan, &other).is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn local_mods_get_readable_names() {
        let root = scratch("local-names");
        let named = root.join("Neon Haze");
        fs::create_dir_all(&named).unwrap();
        let slot_file = make_vpk(&named, "pak05_dir.vpk", &[("materials/a.vmat_c", b"a")]);
        let plain = make_vpk(&root, "gold_abrams_dir.vpk", &[("materials/b.vmat_c", b"b")]);
        let titled_dir = root.join("titled");
        fs::create_dir_all(&titled_dir).unwrap();
        make_vpk(
            &titled_dir,
            "pak09_dir.vpk",
            &[("addoninfo.txt", b"\"addontitle\" \"Shiny Sword\"\n\"addonauthor\" \"Ana\"\n\"gamebananaid\" \"4242\"")],
        );

        let mods = local_mods(&[slot_file, plain, titled_dir.clone()]);
        let names: Vec<&str> = mods.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["Neon Haze", "Gold abrams", "Shiny Sword"]);
        assert_eq!(mods[2].author.as_deref(), Some("Ana"));
        assert_eq!(mods[2].gamebanana_id, Some(4242));
        assert!(mods.iter().all(|m| !m.archive));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn pretty_names_from_file_names() {
        assert_eq!(pretty_name("glamorous_geist_dir.vpk"), "Glamorous geist");
        assert_eq!(pretty_name("pak03_dir.vpk"), "pak03_dir.vpk");
        assert_eq!(pretty_name("cool-mod.zip"), "Cool mod");
    }

    #[test]
    fn copy_markers_and_versions_are_trimmed_from_names() {
        assert_eq!(pretty_name("Neon Haze (1)_dir.vpk"), "Neon Haze");
        assert_eq!(pretty_name("Neon Haze - Copy_dir.vpk"), "Neon Haze");
        assert_eq!(pretty_name("Neon Haze [2]_dir.vpk"), "Neon Haze");
        assert_eq!(pretty_name("Neon Haze v1.2.3_dir.vpk"), "Neon Haze");
        assert_eq!(pretty_name("Neon Haze [v1.2]_dir.vpk"), "Neon Haze");
        assert_eq!(pretty_name("Neon Haze (Red)_dir.vpk"), "Neon Haze (Red)");
        // A bare slot keeps its file name so `local_vpk` can fall back to its folder.
        assert_eq!(pretty_name("Pak03_dir (1).vpk"), "Pak03_dir (1).vpk");
        // A name that is only noise keeps its text rather than becoming empty.
        assert_eq!(pretty_name("(1)_dir.vpk"), "(1)");
    }

    #[test]
    fn imprint_text_is_cleaned_before_it_names_a_mod() {
        assert_eq!(
            clean_imprint_text("  Minimal\u{0}\r\n\tHUD\u{7f} \u{85}v2  ").as_deref(),
            Some("Minimal HUD v2")
        );
        assert_eq!(
            clean_imprint_text("\u{202e}DUH\u{202c} Minimal\u{200b}").as_deref(),
            Some("DUH Minimal")
        );
        assert_eq!(clean_imprint_text("\u{200b}\u{200d}\u{feff}"), None);
        assert_eq!(clean_imprint_text(&"x".repeat(1_000)).unwrap().chars().count(), 120);
        assert_eq!(clean_imprint_text("Neon Vindicta (Red) [v1.2]").as_deref(), Some("Neon Vindicta (Red) [v1.2]"));
    }
}

#[cfg(test)]
mod thumbnail_tests {
    use super::*;

    #[test]
    fn a_late_preview_only_fills_the_same_mod_in_its_slot() {
        let dir = std::env::temp_dir().join(format!("sigil-thumb-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("library.json");
        let meta = |slot: u16, size: u64, id: u64| ModMeta {
            slot,
            size_bytes: size,
            name: "A mod".into(),
            author: None,
            thumbnail_url: None,
            gamebanana_id: Some(id),
            source: "browse".into(),
            recorded_at: String::new(),
        };
        record_meta(&path, meta(3, 100, 42)).unwrap();
        // Another mod took slot 3 since the lookup started: nothing is written.
        assert!(!set_thumbnail(&path, 3, 100, 7, "https://images.gamebanana.com/a.jpg").unwrap());
        assert!(!set_thumbnail(&path, 3, 999, 42, "https://images.gamebanana.com/a.jpg").unwrap());
        // The same mod: filled once, then left alone.
        assert!(set_thumbnail(&path, 3, 100, 42, "https://images.gamebanana.com/a.jpg").unwrap());
        assert!(!set_thumbnail(&path, 3, 100, 42, "https://images.gamebanana.com/b.jpg").unwrap());
        let library = read_library(&path).unwrap();
        assert_eq!(library.mods[0].thumbnail_url.as_deref(), Some("https://images.gamebanana.com/a.jpg"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn vanilla_stash_never_prunes_library_and_archive_recovers_full_metadata() {
        let root = std::env::temp_dir().join(format!("sigil-vanilla-meta-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let game = root.join("Deadlock");
        let addons = addons_dir(&game);
        let data = root.join("data");
        fs::create_dir_all(&addons).unwrap();
        fs::create_dir_all(&data).unwrap();
        fs::write(game.join("game/citadel/gameinfo.gi"), "\"GameInfo\" {}\n").unwrap();

        let vpk_bytes = b"simulated-yamato-vpk-content-0123456789";
        fs::write(addons.join("pak02_dir.vpk"), vpk_bytes).unwrap();
        let lib_path = library_path(&data);
        let meta = ModMeta {
            slot: 2,
            size_bytes: vpk_bytes.len() as u64,
            name: "Yamato Remodel".into(),
            author: Some("Artist".into()),
            thumbnail_url: Some("https://images.gamebanana.com/yamato.jpg".into()),
            gamebanana_id: Some(715_100),
            source: "browse".into(),
            recorded_at: "2026-12-10T00:00:00Z".into(),
        };
        record_meta(&lib_path, meta.clone()).unwrap();

        // Stash for vanilla: addons/ is now empty, but prune_missing must leave library.json intact.
        crate::launch::stash_vanilla(&game, &data, true).unwrap();
        assert!(!addons.join("pak02_dir.vpk").exists());
        assert!(prune_missing(&lib_path, &addons).unwrap().is_empty());
        assert_eq!(read_library(&lib_path).unwrap().mods.len(), 1);

        // Even if library.json is wiped (e.g. from an older build), archive recovers full metadata
        // by SHA-256 even if the mod lands in another slot.
        crate::launch::restore_vanilla(&data, true).unwrap();
        write_library(&lib_path, &Library::default()).unwrap();
        let moved = addons.join("pak09_dir.vpk");
        fs::rename(addons.join("pak02_dir.vpk"), &moved).unwrap();

        let archive = read_archive(&lib_path);
        let recovered = recover_slot_offline(
            9,
            &moved,
            vpk_bytes.len() as u64,
            &archive,
            &crate::mod_extras::Extras::default(),
            &crate::identify::Identities::default(),
            &[],
        )
        .expect("archive recovers exact bytes");
        match recovered {
            RecoveredSlot::Full { meta: got, .. } => {
                assert_eq!(got.slot, 9);
                assert_eq!(got.name, "Yamato Remodel");
                assert_eq!(got.author.as_deref(), Some("Artist"));
                assert_eq!(got.thumbnail_url.as_deref(), Some("https://images.gamebanana.com/yamato.jpg"));
                assert_eq!(got.gamebanana_id, Some(715_100));
            }
            other => panic!("expected full archive recovery, got {other:?}"),
        }

        // Without an archive, library-extra.json still supplies the GameBanana id for online recovery.
        let mut extras = crate::mod_extras::Extras::default();
        extras.entry(crate::mod_extras::SlotKey {
            slot: 9,
            size_bytes: vpk_bytes.len() as u64,
            gamebanana_id: Some(715_100),
        });
        let from_extras = recover_slot_offline(
            9,
            &moved,
            vpk_bytes.len() as u64,
            &LibraryArchive::default(),
            &extras,
            &crate::identify::Identities::default(),
            &[],
        )
        .expect("extras recovers GameBanana id");
        assert!(matches!(
            from_extras,
            RecoveredSlot::NeedsProfile { gamebanana_id: 715_100, .. }
        ));
        let _ = fs::remove_dir_all(&root);
    }
}
