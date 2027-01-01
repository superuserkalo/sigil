//! What a GameBanana file holds, from GameBanana's own listing of the archive
//! (`File/<id>/RawFileList`), read before anything is downloaded.
//!
//! A mod page can offer a Windows program, a settings file and the mod itself side by side, and
//! the newest upload can be the program. The listing tells them apart, so Install offers a file
//! Sigil can install. A listing that cannot be read is [`FileKind::Unknown`] and installs as
//! before: the install checks are still the ones that decide.

use crate::Result;
use crate::gamebanana::{GAMEBANANA_API_BASE, get_body};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileKind {
    /// It has a VPK or compiled game files.
    Mod,
    /// A `gameinfo.gi`, `.cfg` or `video.txt`: the settings review opens it.
    Settings,
    Cursors,
    /// Source files that still need compiling, or the source code of a tool.
    Source,
    /// A Windows program or script.
    Program,
    /// A full listing with nothing of the above: notes, pictures.
    Other,
    /// No listing, or one that does not settle it (an archive in an archive).
    Unknown,
}

impl FileKind {
    /// Install can work for this file, as far as the listing tells.
    pub fn installs(self) -> bool {
        matches!(self, FileKind::Mod | FileKind::Unknown)
    }

    /// Worth an Install button: a mod goes in, settings and cursors open their own way in, and the
    /// install says what anything unusual holds. A program or sources never go in.
    pub fn usable(self) -> bool {
        !matches!(self, FileKind::Program | FileKind::Source)
    }
}

/// Read a listing: one path per line.
pub fn of_listing(listing: &str) -> FileKind {
    let text = listing.trim_start();
    // An error answer is JSON or a page, not a list of paths.
    if text.is_empty() || text.starts_with(['{', '[', '<', '"']) {
        return FileKind::Unknown;
    }
    let mut found = FileKind::Other;
    let rank = |kind: FileKind| match kind {
        FileKind::Unknown | FileKind::Other => 0,
        FileKind::Source => 1,
        FileKind::Program => 2,
        FileKind::Cursors => 3,
        FileKind::Settings => 4,
        FileKind::Mod => 5,
    };
    for line in text.lines() {
        let path = line.trim().replace('\\', "/").to_ascii_lowercase();
        let name = path.rsplit('/').next().unwrap_or_default();
        let extension = name.rsplit_once('.').map(|(_, ext)| ext).unwrap_or_default();
        let kind = match extension {
            // An archive inside the archive can hold anything.
            "zip" | "7z" | "rar" => return FileKind::Unknown,
            "vpk" | "ttf" | "otf" | "webm" => FileKind::Mod,
            _ if extension.ends_with("_c") => FileKind::Mod,
            "txt" if path.contains("localization/") => FileKind::Mod,
            _ if name == "video.txt" => FileKind::Settings,
            "gi" | "cfg" | "vcfg" => FileKind::Settings,
            _ if crate::cursors::is_cursor_file_name(name) => FileKind::Cursors,
            "exe" | "msi" | "bat" | "cmd" | "ps1" | "py" | "jar" | "vbs" => FileKind::Program,
            "vmat" | "vmdl" | "vpcf" | "vsndevts" | "vtex" | "vxml" | "vcss" | "vjs" | "fbx" | "blend" | "psd" | "wav" | "mp3" => FileKind::Source,
            "cs" | "csproj" | "sln" | "rs" | "cpp" | "h" | "ts" | "gitignore" => FileKind::Source,
            _ => continue,
        };
        if rank(kind) > rank(found) {
            found = kind;
        }
    }
    found
}

/// What an unpacked archive holds, by the names of its files. Nested archives are unpacked there
/// too, so this knows at least as much as the listing.
pub fn of_folder(folder: &std::path::Path) -> FileKind {
    fn walk(folder: &std::path::Path, names: &mut String, depth: usize) {
        let Ok(entries) = std::fs::read_dir(folder) else { return };
        for entry in entries.flatten() {
            match entry.file_type() {
                Ok(kind) if kind.is_dir() && depth < 12 => walk(&entry.path(), names, depth + 1),
                Ok(kind) if kind.is_file() => {
                    names.push_str(&entry.file_name().to_string_lossy());
                    names.push('\n');
                }
                _ => {}
            }
        }
    }
    let mut names = String::new();
    walk(folder, &mut names, 0);
    of_listing(&names)
}

/// Ask GameBanana what file `file_id` holds.
pub fn fetch(file_id: u64) -> Result<FileKind> {
    let body = get_body(&format!("{GAMEBANANA_API_BASE}/File/{file_id}/RawFileList"), &format!("file {file_id}"))?;
    Ok(of_listing(&body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_beside_its_notes_is_a_program_and_a_vpk_is_a_mod() {
        assert_eq!(of_listing("DeadlockTool.exe\nHOW TO INSTALL.txt\n"), FileKind::Program);
        assert_eq!(of_listing("pak01_dir.vpk"), FileKind::Mod);
        assert_eq!(of_listing("README!.txt\r\naddons/pak01_dir.vpk\r\ngameinfo.gi\r\n"), FileKind::Mod, "a mod that also ships settings is a mod");
        assert_eq!(of_listing("setup.exe\nHud\\panorama\\layout\\hud.vxml_c"), FileKind::Mod, "loose compiled files install too");
        assert!(!FileKind::Program.installs() && !FileKind::Program.usable());
    }

    #[test]
    fn settings_and_sources_are_told_apart() {
        assert_eq!(of_listing("citadel/gameinfo.gi\nreadme.txt"), FileKind::Settings);
        assert_eq!(of_listing("cfg/autoexec.cfg\napply.bat"), FileKind::Settings);
        assert_eq!(of_listing("materials/a.vmat\nmodels/a.vmdl"), FileKind::Source);
        assert_eq!(of_listing(".gitignore\nREADME.md\nsrc/Program.cs\npackages/Thing.nupkg"), FileKind::Source, "a tool's own code");
        assert_eq!(of_listing("resource/localization/citadel_gc/citadel_gc_english.txt"), FileKind::Mod);
        assert!(FileKind::Settings.usable() && !FileKind::Settings.installs());
    }

    #[test]
    fn anything_unclear_still_installs_as_before() {
        for listing in ["", "{\"_sErrorCode\":\"NOT_FOUND\"}", "<html></html>", "setup.exe\nvariants/red.zip"] {
            assert_eq!(of_listing(listing), FileKind::Unknown, "{listing}");
        }
        assert!(FileKind::Unknown.installs());
        assert_eq!(of_listing("readme.txt\npreview.png"), FileKind::Other, "a full listing without a mod is an answer");
        assert!(FileKind::Other.usable() && !FileKind::Other.installs());
    }

    /// Reads GameBanana: a mod whose newest upload is a Windows program. Run with `--ignored`.
    #[test]
    #[ignore = "reads gamebanana.com"]
    fn live_a_page_led_by_a_program_installs_its_mod() {
        assert_eq!(fetch(1_956_676).unwrap(), FileKind::Program);
        assert_eq!(fetch(1_956_675).unwrap(), FileKind::Mod);
        let file = crate::install::fetch_gamebanana_file(727_681).unwrap();
        println!("{} {}", file.file_id, file.file_name);
        assert_eq!(fetch(file.file_id).unwrap(), FileKind::Mod);
    }
}
