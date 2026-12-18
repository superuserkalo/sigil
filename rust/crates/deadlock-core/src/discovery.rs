//! Deadlock install discovery, gameinfo SearchPaths and addon slot status.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::util::absolute;

pub const DEADLOCK_APP_ID: &str = "1422450";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeadlockInstall {
    pub steam_root: PathBuf,
    pub game_root: PathBuf,
    pub citadel_dir: PathBuf,
    pub gameinfo_path: PathBuf,
    pub addons_dir: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GameInfoStatus {
    pub present: bool,
    pub addons_search_path: bool,
    pub line: Option<usize>,
    /// Required `SearchPaths` lines the file lacks, as `Key path` ([`REQUIRED_SEARCH_PATHS`]).
    /// Empty when all are there or the block could not be read.
    #[serde(default)]
    pub missing_paths: Vec<String>,
}

/// `SearchPaths` lines a modded game needs besides `Game citadel/addons` (Grimoire and Deadlock
/// Mod Manager declare them too). Valve's stock file can lack them:
/// - the language and low-violence mounts: without them localized hero-name art is hidden even
///   with every mod off; they must come before the base game's `Game citadel`;
/// - `Mod` and `Write` for citadel and core: with mod folders mounted ahead of citadel the game
///   dies at launch ("Unable to read default keybinding configuration") without them.
pub const REQUIRED_SEARCH_PATHS: [(&str, &str); 6] = [
    ("Game_UILanguage", "citadel_*LANGUAGE*"),
    ("Game_LowViolence", "citadel_lv"),
    ("Mod", "citadel"),
    ("Write", "citadel"),
    ("Mod", "core"),
    ("Write", "core"),
];

/// The zero-based line range of the `SearchPaths { ... }` block: the line naming it through the
/// line of its closing brace. `None` when it cannot be found unambiguously.
pub fn search_paths_block(text: &str) -> Option<(usize, usize)> {
    let lines: Vec<&str> = text.lines().collect();
    let code = |line: &str| match line.find("//") {
        Some(at) => line[..at].to_string(),
        None => line.to_string(),
    };
    let start = lines.iter().position(|line| code(line).trim().eq_ignore_ascii_case("SearchPaths"))?;
    let mut depth = 0i32;
    let mut opened = false;
    for (index, line) in lines.iter().enumerate().skip(start) {
        for ch in code(line).chars() {
            match ch {
                '{' => {
                    depth += 1;
                    opened = true;
                }
                '}' => {
                    depth -= 1;
                    if opened && depth == 0 {
                        return Some((start, index));
                    }
                }
                _ => {}
            }
        }
    }
    None
}

/// The required lines `text` lacks, compared case-insensitively inside the `SearchPaths` block.
pub fn missing_search_paths(text: &str) -> Vec<String> {
    let Some((start, end)) = search_paths_block(text) else { return Vec::new() };
    let present: Vec<(String, String)> = text
        .lines()
        .skip(start + 1)
        .take(end.saturating_sub(start + 1))
        .filter_map(|line| {
            let code = line.find("//").map_or(line, |at| &line[..at]);
            let mut words = code.split_whitespace();
            let key = words.next()?.to_ascii_lowercase();
            let path = words.next()?.replace('\\', "/").to_ascii_lowercase();
            Some((key, path))
        })
        .collect();
    REQUIRED_SEARCH_PATHS
        .iter()
        .filter(|(key, path)| {
            !present.iter().any(|(k, p)| k == &key.to_ascii_lowercase() && p == &path.to_ascii_lowercase())
        })
        .map(|(key, path)| format!("{key} {path}"))
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AddonSlot {
    pub slot: u16,
    pub file_name: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AddonsStatus {
    pub directory: PathBuf,
    pub present: bool,
    pub slots: Vec<AddonSlot>,
    pub chunk_files: Vec<String>,
    pub ignored_files: Vec<String>,
    pub next_free_slot: Option<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InstallDiscovery {
    pub install: Option<DeadlockInstall>,
    pub searched_roots: Vec<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GameStatus {
    pub install: Option<DeadlockInstall>,
    pub searched_roots: Vec<PathBuf>,
    pub gameinfo: Option<GameInfoStatus>,
    pub addons: Option<AddonsStatus>,
}

#[derive(Debug, Clone, Default)]
pub struct InstallDiscoveryOptions {
    pub steam_roots: Option<Vec<PathBuf>>,
    /// Deadlock game folder, its `game` folder, or `game/citadel`. Overrides Steam discovery.
    pub game_dir: Option<PathBuf>,
    pub platform: Option<String>,
    pub home: Option<PathBuf>,
    /// When set, replaces the process environment lookup of `DAH_GAME_DIR`.
    pub env_game_dir: Option<PathBuf>,
}

pub fn parse_library_folders(vdf: &str) -> Vec<String> {
    let mut libraries = Vec::new();
    let bytes = vdf.as_bytes();
    let mut i = 0;

    while let Some(pos) = vdf[i..].find("\"path\"") {
        let mut cur = i + pos + 6;
        // Require at least one whitespace character between `"path"` and the opening quote.
        let ws_start = cur;
        while let Some(ch) = vdf[cur..].chars().next() {
            if ch.is_whitespace() {
                cur += ch.len_utf8();
            } else {
                break;
            }
        }
        if cur == ws_start || cur >= bytes.len() || bytes[cur] != b'"' {
            i = i + pos + 6;
            continue;
        }
        cur += 1;
        let val_start = cur;
        let mut closed = false;
        while cur < bytes.len() {
            match bytes[cur] {
                b'\\' if cur + 1 < bytes.len() => cur += 2,
                b'"' => {
                    let raw = &vdf[val_start..cur];
                    if !raw.is_empty() {
                        libraries.push(unescape_vdf(raw));
                    }
                    cur += 1;
                    closed = true;
                    break;
                }
                _ => cur += 1,
            }
        }
        i = if closed { cur } else { break };
    }

    libraries
}

pub fn default_steam_roots() -> Vec<PathBuf> {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut roots = default_steam_roots_for(std::env::consts::OS, home_dir().as_deref(), |name| {
        std::env::var(name).ok()
    });
    // Windows: Steam can live on any drive. Its own path from the registry, then the usual
    // Steam folders on every fixed drive (D:\Steam, E:\SteamLibrary, ...). Read once per run.
    #[cfg(windows)]
    {
        static FOUND: std::sync::OnceLock<Vec<PathBuf>> = std::sync::OnceLock::new();
        for root in FOUND.get_or_init(windows_roots::steam_roots) {
            let known = roots.iter().any(|r| {
                r.to_string_lossy().eq_ignore_ascii_case(&root.to_string_lossy())
            });
            if !known {
                roots.push(root.clone());
            }
        }
    }
    roots
}

/// Windows registry and drive lookups behind [`default_steam_roots`] and Deadlock's own install
/// entry.
#[cfg(windows)]
mod windows_roots {
    use std::path::PathBuf;
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW,
    };

    const DRIVE_FIXED: u32 = 3;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    fn reg_string(root: HKEY, sub: &str, name: &str) -> Option<String> {
        let (sub, name) = (wide(sub), wide(name));
        let mut buf = vec![0u16; 1024];
        let mut bytes = (buf.len() * 2) as u32;
        // SAFETY: NUL-terminated strings; `buf` holds `bytes` bytes and the call writes at most
        // that.
        let rc = unsafe {
            RegGetValueW(
                root,
                sub.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut bytes,
            )
        };
        if rc != ERROR_SUCCESS {
            return None;
        }
        let len = (bytes as usize / 2).saturating_sub(1).min(buf.len());
        let value = String::from_utf16_lossy(&buf[..len]).trim().to_string();
        (!value.is_empty()).then_some(value)
    }

    /// Steam's install folder as Steam records it.
    fn steam_from_registry() -> Vec<PathBuf> {
        [
            (HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
            (HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"),
            (HKEY_LOCAL_MACHINE, r"SOFTWARE\Valve\Steam", "InstallPath"),
        ]
        .into_iter()
        .filter_map(|(root, sub, name)| reg_string(root, sub, name))
        .map(PathBuf::from)
        .collect()
    }

    /// The root of each fixed drive (`C:\`, `D:\`, ...). Network, removable and optical drives
    /// are left out so a disconnected share never stalls a lookup.
    fn fixed_drives() -> Vec<String> {
        // SAFETY: no arguments; returns a bitmask of drive letters.
        let mask = unsafe { GetLogicalDrives() };
        (0..26u8)
            .filter(|i| mask & (1 << i) != 0)
            .map(|i| format!("{}:\\", (b'A' + i) as char))
            .filter(|root| {
                let w = wide(root);
                // SAFETY: a NUL-terminated root path.
                unsafe { GetDriveTypeW(w.as_ptr()) == DRIVE_FIXED }
            })
            .collect()
    }

    /// Steam's own folder, then every fixed drive's usual Steam folders that hold `steamapps`.
    pub fn steam_roots() -> Vec<PathBuf> {
        const FOLDERS: [&str; 7] = [
            "Steam",
            "SteamLibrary",
            "Steam Library",
            r"Program Files (x86)\Steam",
            r"Program Files\Steam",
            r"Games\Steam",
            r"Games\SteamLibrary",
        ];
        let mut roots = steam_from_registry();
        for drive in fixed_drives() {
            for folder in FOLDERS {
                let root = PathBuf::from(&drive).join(folder);
                if root.join("steamapps").is_dir() {
                    roots.push(root);
                }
            }
        }
        roots
    }

    /// Where Steam installed Deadlock, from its uninstall entry.
    pub fn deadlock_location() -> Option<PathBuf> {
        let key = format!(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Steam App {}",
            super::DEADLOCK_APP_ID
        );
        let wow = key.replacen("SOFTWARE", r"SOFTWARE\WOW6432Node", 1);
        reg_string(HKEY_LOCAL_MACHINE, &key, "InstallLocation")
            .or_else(|| reg_string(HKEY_LOCAL_MACHINE, &wow, "InstallLocation"))
            .map(PathBuf::from)
    }
}

pub fn default_steam_roots_for(
    platform: &str,
    home: Option<&Path>,
    env: impl Fn(&str) -> Option<String>,
) -> Vec<PathBuf> {
    match platform {
        "macos" => home
            .map(|home| {
                vec![
                    home.join("Library")
                        .join("Application Support")
                        .join("Steam"),
                ]
            })
            .unwrap_or_default(),
        "windows" => {
            let program_files_x86 =
                env("ProgramFiles(x86)").unwrap_or_else(|| "C:\\Program Files (x86)".to_string());
            let program_files =
                env("ProgramFiles").unwrap_or_else(|| "C:\\Program Files".to_string());
            vec![
                PathBuf::from(program_files_x86).join("Steam"),
                PathBuf::from(program_files).join("Steam"),
            ]
        }
        _ => home
            .map(|home| {
                vec![
                    home.join(".steam").join("steam"),
                    home.join(".steam").join("root"),
                    home.join(".local").join("share").join("Steam"),
                ]
            })
            .unwrap_or_default(),
    }
}

/// The directory file name of a slot inside its own folder (slot 101 is `pak02_dir.vpk` in
/// `sigil-addons2`; see [`crate::addons::slot_folder`]).
pub fn format_slot_file_name(slot: u16) -> Result<String> {
    if !crate::addons::is_slot(slot) {
        return Err(Error::msg(format!(
            "Addon slot must be an integer from 1 to {}, received {slot}",
            crate::addons::MAX_SLOT
        )));
    }

    Ok(crate::addons::slot_name(slot, "_dir.vpk"))
}

pub fn discover_deadlock_install(options: InstallDiscoveryOptions) -> Result<InstallDiscovery> {
    let configured_game_dir = options
        .game_dir
        .clone()
        .or(options.env_game_dir.clone())
        .or_else(|| std::env::var_os("DAH_GAME_DIR").map(PathBuf::from))
        .filter(|path| !path.as_os_str().is_empty());

    if let Some(configured) = configured_game_dir {
        let configured = absolute(&configured);
        let parent = configured.parent().map(Path::to_path_buf);
        let grandparent = parent
            .as_ref()
            .and_then(|path| path.parent())
            .map(Path::to_path_buf);

        let candidates = [
            (configured.clone(), configured.join("game").join("citadel")),
            match parent {
                Some(parent) => (parent, configured.join("citadel")),
                None => (configured.clone(), configured.join("citadel")),
            },
            match grandparent {
                Some(grandparent) => (grandparent, configured.clone()),
                None => (configured.clone(), configured.clone()),
            },
        ];

        for (game_root, citadel_dir) in candidates {
            if is_directory(&citadel_dir)? {
                return Ok(InstallDiscovery {
                    install: Some(install_at(game_root, citadel_dir)),
                    searched_roots: vec![configured.clone()],
                });
            }
        }

        return Ok(InstallDiscovery {
            install: None,
            searched_roots: vec![configured],
        });
    }

    // Windows: the folder Steam recorded for Deadlock, on whatever drive it is.
    #[cfg(windows)]
    if options.steam_roots.is_none()
        && options.platform.is_none()
        && let Some(game_root) = windows_roots::deadlock_location()
    {
        let citadel_dir = game_root.join("game").join("citadel");
        if is_directory(&citadel_dir)? {
            return Ok(InstallDiscovery {
                install: Some(install_at(game_root.clone(), citadel_dir)),
                searched_roots: vec![game_root],
            });
        }
    }

    let seed_roots = match options.steam_roots {
        Some(roots) => roots,
        // A real run on this machine: every Steam root it can find.
        None if options.platform.is_none() => default_steam_roots(),
        None => {
            let fallback_home = home_dir();
            let home = options.home.as_deref().or(fallback_home.as_deref());
            default_steam_roots_for(
                options.platform.as_deref().unwrap_or(std::env::consts::OS),
                home,
                |name| std::env::var(name).ok(),
            )
        }
    };

    let mut searched_roots: Vec<PathBuf> = Vec::new();

    for root in seed_roots {
        for candidate in expand_steam_root(&root)? {
            if !searched_roots.contains(&candidate) {
                searched_roots.push(candidate);
            }
        }
    }

    for steam_root in &searched_roots {
        let game_root = steam_root.join("steamapps").join("common").join("Deadlock");
        let citadel_dir = game_root.join("game").join("citadel");

        if is_directory(&citadel_dir)? {
            return Ok(InstallDiscovery {
                install: Some(install_at(game_root, citadel_dir)),
                searched_roots,
            });
        }
    }

    Ok(InstallDiscovery {
        install: None,
        searched_roots,
    })
}

pub fn read_game_info_status(gameinfo_path: &Path) -> Result<GameInfoStatus> {
    let text = match fs::read_to_string(gameinfo_path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(GameInfoStatus {
                present: false,
                addons_search_path: false,
                line: None,
                missing_paths: Vec::new(),
            });
        }
        Err(error) => return Err(error.into()),
    };

    Ok(game_info_status_of(&text))
}

fn is_addons_search_path_line(line: &str) -> bool {
    let mut parts = line.split_whitespace();
    let Some(key) = parts.next() else {
        return false;
    };
    let Some(val) = parts.next() else {
        return false;
    };
    if parts.next().is_some() || !key.eq_ignore_ascii_case("game") {
        return false;
    }
    val.eq_ignore_ascii_case("citadel/addons") || val.eq_ignore_ascii_case("citadel\\addons")
}

/// [`read_game_info_status`] for text already read (a present file).
pub fn game_info_status_of(text: &str) -> GameInfoStatus {
    for (index, line) in text.lines().enumerate() {
        let without_comment = match line.find("//") {
            Some(position) => &line[..position],
            None => line,
        };

        if is_addons_search_path_line(without_comment) {
            return GameInfoStatus {
                present: true,
                addons_search_path: true,
                line: Some(index + 1),
                missing_paths: missing_search_paths(text),
            };
        }
    }

    // A Sigil profile with its own folder replaces the plain line with a marked block that
    // mounts `citadel/addons/sigil-<slug>`. Mods load from there, so the search path is set.
    if crate::profiles::profile_block_folder(text).is_some() {
        let line = text
            .lines()
            .position(|line| line.trim() == crate::profiles::PROFILE_BLOCK_BEGIN)
            .map(|index| index + 1);
        return GameInfoStatus {
            present: true,
            addons_search_path: true,
            line,
            missing_paths: missing_search_paths(text),
        };
    }

    GameInfoStatus {
        present: true,
        addons_search_path: false,
        line: None,
        missing_paths: missing_search_paths(text),
    }
}

/// Parse `pakNN_dir.vpk` (case-insensitive ASCII) into `1..=99`.
fn parse_slot_dir_vpk(name: &str) -> Option<u16> {
    let b = name.as_bytes();
    if b.len() != 13
        || !b[..3].eq_ignore_ascii_case(b"pak")
        || !b[3].is_ascii_digit()
        || !b[4].is_ascii_digit()
        || !b[5..].eq_ignore_ascii_case(b"_dir.vpk")
    {
        return None;
    }
    let slot = u16::from(b[3] - b'0') * 10 + u16::from(b[4] - b'0');
    (1..=99).contains(&slot).then_some(slot)
}

/// Match `pakNN_NNN.vpk` (case-insensitive ASCII).
fn is_chunk_vpk(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() == 13
        && b[..3].eq_ignore_ascii_case(b"pak")
        && b[3].is_ascii_digit()
        && b[4].is_ascii_digit()
        && b[5] == b'_'
        && b[6].is_ascii_digit()
        && b[7].is_ascii_digit()
        && b[8].is_ascii_digit()
        && b[9..].eq_ignore_ascii_case(b".vpk")
}

pub fn read_addons_status(addons_dir: &Path) -> Result<AddonsStatus> {
    let read_dir = match fs::read_dir(addons_dir) {
        Ok(read_dir) => read_dir,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(AddonsStatus {
                directory: addons_dir.to_path_buf(),
                present: false,
                slots: Vec::new(),
                chunk_files: Vec::new(),
                ignored_files: Vec::new(),
                next_free_slot: Some(1),
            });
        }
        Err(error) => return Err(error.into()),
    };

    let mut slots = Vec::new();
    let mut chunk_files = Vec::new();
    let mut ignored_files = Vec::new();

    for entry in read_dir.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        // `DirEntry::metadata` does not follow links: a linked `pakNN_dir.vpk` still counts.
        let meta = match entry.metadata() {
            Ok(data) if data.file_type().is_symlink() => fs::metadata(entry.path()).ok(),
            other => other.ok(),
        };

        if !meta.as_ref().is_some_and(fs::Metadata::is_file) {
            ignored_files.push(format!("{name}/"));
            continue;
        }

        if let Some(slot) = parse_slot_dir_vpk(&name) {
            let size_bytes = meta.map(|data| data.len()).unwrap_or(0);
            slots.push(AddonSlot {
                slot,
                file_name: name,
                size_bytes,
            });
            continue;
        }

        if is_chunk_vpk(&name) {
            chunk_files.push(name);
            continue;
        }

        ignored_files.push(name);
    }

    slots.sort_by_key(|slot| slot.slot);
    chunk_files.sort();
    ignored_files.sort();

    let used: Vec<u16> = slots.iter().map(|slot| slot.slot).collect();
    let next_free_slot = (1..=99).find(|slot| !used.contains(slot));

    Ok(AddonsStatus {
        directory: addons_dir.to_path_buf(),
        present: true,
        slots,
        chunk_files,
        ignored_files,
        next_free_slot,
    })
}

/// Read install status. `game_dir` overrides Steam discovery, then `DAH_GAME_DIR`.
pub fn read_game_status(game_dir: Option<PathBuf>) -> Result<GameStatus> {
    let discovery = discover_deadlock_install(InstallDiscoveryOptions {
        game_dir,
        ..InstallDiscoveryOptions::default()
    })?;

    let Some(install) = discovery.install else {
        return Ok(GameStatus {
            install: None,
            searched_roots: discovery.searched_roots,
            gameinfo: None,
            addons: None,
        });
    };

    let gameinfo = read_game_info_status(&install.gameinfo_path)?;
    let addons = read_addons_status(&install.addons_dir)?;

    Ok(GameStatus {
        install: Some(install),
        searched_roots: discovery.searched_roots,
        gameinfo: Some(gameinfo),
        addons: Some(addons),
    })
}

pub fn format_game_status(status: &GameStatus) -> String {
    let mut lines = Vec::new();

    let Some(install) = &status.install else {
        lines.push("Deadlock install: not found".to_string());
        lines.push("Searched Steam roots:".to_string());
        for root in &status.searched_roots {
            lines.push(format!("  {}", root.display()));
        }
        lines.push("Install Deadlock through Steam or pass a steam root explicitly.".to_string());
        return lines.join("\n");
    };

    lines.push(format!("Deadlock install: {}", install.game_root.display()));

    match &status.gameinfo {
        None => lines.push("gameinfo.gi: missing".to_string()),
        Some(gameinfo) if !gameinfo.present => lines.push("gameinfo.gi: missing".to_string()),
        Some(gameinfo) if gameinfo.addons_search_path => lines.push(format!(
            "gameinfo.gi: addons SearchPaths present at line {}",
            gameinfo
                .line
                .map(|line| line.to_string())
                .unwrap_or_else(|| "?".to_string())
        )),
        Some(_) => lines.push(
            "gameinfo.gi: addons SearchPaths missing, mods will not load until repaired"
                .to_string(),
        ),
    }

    match &status.addons {
        None => lines.push("Addon folder: missing".to_string()),
        Some(addons) if !addons.present => lines.push("Addon folder: missing".to_string()),
        Some(addons) if addons.slots.is_empty() => lines.push(format!(
            "Addon folder: {} (no slots used)",
            addons.directory.display()
        )),
        Some(addons) => {
            let used: Vec<String> = addons
                .slots
                .iter()
                .map(|slot| format!("{:02}", slot.slot))
                .collect();
            lines.push(format!("Addon slots in use: {}", used.join(", ")));
        }
    }

    if let Some(addons) = &status.addons {
        match addons.next_free_slot {
            Some(slot) => lines.push(format!(
                "Next free slot: {}",
                format_slot_file_name(slot).unwrap_or_default()
            )),
            None => lines.push("Next free slot: none, all 99 slots are used".to_string()),
        }

        if !addons.ignored_files.is_empty() {
            lines.push(format!(
                "Ignored files: {}",
                addons.ignored_files.join(", ")
            ));
        }
        if !addons.chunk_files.is_empty() {
            lines.push(format!("Chunk files: {}", addons.chunk_files.join(", ")));
        }
    }

    lines.join("\n")
}

fn install_at(game_root: PathBuf, citadel_dir: PathBuf) -> DeadlockInstall {
    DeadlockInstall {
        steam_root: game_root.clone(),
        gameinfo_path: game_root.join("game").join("citadel").join("gameinfo.gi"),
        addons_dir: game_root.join("game").join("citadel").join("addons"),
        game_root,
        citadel_dir,
    }
}

fn expand_steam_root(root: &Path) -> Result<Vec<PathBuf>> {
    let mut roots = vec![root.to_path_buf()];
    let library_file = root.join("steamapps").join("libraryfolders.vdf");

    match fs::read_to_string(&library_file) {
        Ok(vdf) => {
            for library in parse_library_folders(&vdf) {
                let library = PathBuf::from(library);
                if !roots.contains(&library) {
                    roots.push(library);
                }
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }

    Ok(roots)
}

fn unescape_vdf(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut characters = value.chars();

    while let Some(character) = characters.next() {
        if character == '\\' {
            match characters.next() {
                Some(next @ ('"' | '\\')) => output.push(next),
                Some(next) => {
                    output.push('\\');
                    output.push(next);
                }
                None => output.push('\\'),
            }
        } else {
            output.push(character);
        }
    }

    output
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

fn is_directory(path: &Path) -> Result<bool> {
    match fs::metadata(path) {
        Ok(metadata) => Ok(metadata.is_dir()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

#[cfg(test)]
mod profile_block_tests {
    use super::read_game_info_status;

    #[test]
    fn a_mounted_profile_block_counts_as_the_addons_search_path() {
        let dir = std::env::temp_dir().join(format!("dah-gi-profile-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("gameinfo.gi");
        std::fs::write(
            &path,
            "SearchPaths\n{\n\t// sigil:profile-begin\n\tGame\t\tcitadel/addons/sigil-ranked\n\t// sigil:profile-end\n\tGame\t\tcitadel\n}\n",
        )
        .unwrap();
        let status = read_game_info_status(&path).unwrap();
        assert!(status.addons_search_path);
        assert_eq!(status.line, Some(3));
        std::fs::write(&path, "SearchPaths\n{\n\tGame\t\tcitadel\n}\n").unwrap();
        assert!(!read_game_info_status(&path).unwrap().addons_search_path);
        std::fs::remove_dir_all(&dir).ok();
    }
}


#[cfg(test)]
mod addons_status_tests {
    use super::read_addons_status;

    #[test]
    fn slots_chunks_folders_and_other_files_are_sorted_out() {
        let dir = std::env::temp_dir().join(format!("dah-addons-status-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        for name in ["pak01_dir.vpk", "PAK07_DIR.VPK", "pak00_dir.vpk", "pak01_000.vpk", "readme.txt"] {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        let status = read_addons_status(&dir).unwrap();
        let mut slots: Vec<u16> = status.slots.iter().map(|s| s.slot).collect();
        slots.sort_unstable();
        assert_eq!(slots, vec![1, 7]);
        assert_eq!(status.chunk_files, vec!["pak01_000.vpk".to_string()]);
        assert!(status.ignored_files.iter().any(|f| f == "sub/"));
        assert!(status.ignored_files.iter().any(|f| f == "pak00_dir.vpk"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_mod_file_still_counts_as_its_slot() {
        let dir = std::env::temp_dir().join(format!("dah-addons-link-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let target = dir.join("real.bin");
        std::fs::write(&target, b"vpk").unwrap();
        std::os::unix::fs::symlink(&target, dir.join("pak03_dir.vpk")).unwrap();
        let status = read_addons_status(&dir).unwrap();
        assert!(status.slots.iter().any(|s| s.slot == 3 && s.size_bytes == 3));
        assert!(!status.ignored_files.iter().any(|f| f == "pak03_dir.vpk/"));
        std::fs::remove_dir_all(&dir).ok();
    }
}
