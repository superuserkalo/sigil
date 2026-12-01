//! What a config changed, read from `gameinfo.gi` itself: every line Sigil's markers tag, with
//! the value before and the value now, and a few settings a player can check in the game's
//! console to see the config is in effect.
//!
//! Read from the file, not from what Sigil meant to write, so it shows what the game will read.

use super::{GameConvars, MARKER, entry_key, match_entry_line, strip_comment};

/// The part of the game a setting changes, for grouping a long list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Area {
    DrawDistance,
    Shadows,
    Lighting,
    Textures,
    Effects,
    Network,
    Engine,
    Other,
}

impl Area {
    pub const ALL: [Area; 8] = [
        Area::DrawDistance,
        Area::Shadows,
        Area::Lighting,
        Area::Textures,
        Area::Effects,
        Area::Network,
        Area::Engine,
        Area::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Area::DrawDistance => "Draw distance and detail",
            Area::Shadows => "Shadows",
            Area::Lighting => "Lighting, fog and post-processing",
            Area::Textures => "Textures",
            Area::Effects => "Particles, decals and physics",
            Area::Network => "Network",
            Area::Engine => "Engine sections",
            Area::Other => "Other",
        }
    }

    /// The area a convar belongs to, from words in its name. Order matters: `csm_` shadows
    /// before lighting, `texture` before `lod`.
    pub fn of(key: &str) -> Area {
        let k = key.to_ascii_lowercase();
        let any = |words: &[&str]| words.iter().any(|w| k.contains(w));
        if any(&["shadow", "csm_", "sparseshadow"]) {
            Area::Shadows
        } else if any(&["texture", "mip", "rtx_"]) {
            Area::Textures
        } else if any(&["farz", "lod", "fade", "cull", "draw_distance", "drawdistance"]) {
            Area::DrawDistance
        } else if any(&[
            "light", "fog", "ssao", "bloom", "tonemap", "postprocess", "colorcorrection", "sun",
            "exposure", "reflect", "gpu_preview",
        ]) {
            Area::Lighting
        } else if any(&["particle", "decal", "ragdoll", "phys", "impact", "cable", "wind", "gib"]) {
            Area::Effects
        } else if any(&["rate", "interp", "net_", "cl_lagcomp", "sv_lagcomp", "cl_updaterate", "cl_cmdrate"]) {
            Area::Network
        } else {
            Area::Other
        }
    }
}

/// One setting Sigil's config holds in the file.
#[derive(Debug, Clone, PartialEq)]
pub struct FileChange {
    /// `ConVars`, or the engine section path such as `RenderSystem`.
    pub section: String,
    pub key: String,
    /// The value before Sigil: Valve's line in the file, else the game's default (ConVars),
    /// else `None` (the key was not set).
    pub stock: Option<String>,
    /// The value the file holds now; `None` when Sigil commented Valve's line out.
    pub now: Option<String>,
    pub area: Area,
    /// The value the game keeps instead, when `now` is outside the range Valve's list gives.
    pub clamped: Option<f64>,
    /// The in-game settings menu also sets this (in `video.txt`, read after `gameinfo.gi`), so
    /// the menu's value is the one the game uses.
    pub menu: bool,
}

/// Every line Sigil's performance config tagged in `text`, in file order.
pub fn changes(text: &str, game: Option<&GameConvars>) -> Vec<FileChange> {
    let text = text.replace("\r\n", "\n");
    let added = format!("// {MARKER} added");
    let was = format!("// {MARKER} was ");
    let removed = format!("// {MARKER} removed: ");
    let mut path: Vec<String> = Vec::new();
    let mut last_word: Option<String> = None;
    let mut out = Vec::new();
    for line in text.split('\n') {
        let code = strip_comment(line);
        if line.contains(MARKER) {
            let section = path.get(1..).map(|p| p.join("/")).unwrap_or_default();
            let entry = |source: &str| {
                let key = entry_key(source)?;
                let value = match_entry_line(source, &key)?.value.trim_matches('"').to_string();
                Some((key, value))
            };
            if let Some(at) = line.find(&removed) {
                if let Some((key, value)) = entry(&line[at + removed.len()..]) {
                    out.push(change(section, key, Some(value), None, game));
                }
            } else if let Some(at) = line.find(&was) {
                let before = line[at + was.len()..].trim().trim_matches('"').to_string();
                if let Some((key, value)) = entry(code) {
                    out.push(change(section, key, Some(before), Some(value), game));
                }
            } else if line.contains(&added)
                && let Some((key, value)) = entry(code)
            {
                let stock = (section == "ConVars")
                    .then(|| game.and_then(|g| g.info(&key)).map(|info| info.default.clone()))
                    .flatten();
                out.push(change(section, key, stock, Some(value), game));
            }
        }
        // Track the section path: `Name` then `{` on its own line, or `Name {`.
        let trimmed = code.trim();
        for (index, part) in trimmed.split_inclusive(['{', '}']).enumerate() {
            let word = part.trim_end_matches(['{', '}']).trim().trim_matches('"');
            if part.ends_with('{') {
                let name = if !word.is_empty() && !word.contains(char::is_whitespace) {
                    word.to_string()
                } else if index == 0 {
                    last_word.take().unwrap_or_default()
                } else {
                    String::new()
                };
                path.push(name);
            } else if part.ends_with('}') {
                path.pop();
            }
        }
        if !trimmed.is_empty() {
            last_word = (!trimmed.contains(char::is_whitespace) && !trimmed.contains(['{', '}']))
                .then(|| trimmed.trim_matches('"').to_string());
        }
    }
    out
}

fn change(section: String, key: String, stock: Option<String>, now: Option<String>, game: Option<&GameConvars>) -> FileChange {
    let convar = section == "ConVars";
    let clamped = convar
        .then(|| game.and_then(|g| g.info(&key)).zip(now.as_deref()))
        .flatten()
        .and_then(|(info, value)| info.clamped(value));
    FileChange {
        area: area_in(&section, &key),
        menu: convar && super::video::label(&key).is_some(),
        clamped,
        section,
        key,
        stock,
        now,
    }
}

fn area_in(section: &str, key: &str) -> Area {
    if section == "ConVars" { Area::of(key) } else { Area::Engine }
}

/// A setting to look up in the game's console, with the value the file sets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub key: String,
    pub expected: String,
}

/// Up to three ConVars the player can type in the console to see the config is in effect:
/// written by the config with a value other than the game's default, known to the game, read
/// from `gameinfo.gi`, visible to a release build's console (not `developmentonly` or
/// `hidden`), not saved by the game itself (`archive` values load after `gameinfo.gi`), and not
/// one the settings menu writes to `video.txt` (which also loads after it). Plain names a player
/// can recognise go first.
pub fn checks(changes: &[FileChange], game: &GameConvars) -> Vec<Check> {
    const FIRST: &[&str] = &["r_farz", "fog_enable", "cl_ragdoll_limit", "r_particle_max_draw_distance"];
    let mut picks: Vec<(usize, Check)> = changes
        .iter()
        .filter(|change| change.section == "ConVars")
        .filter_map(|change| {
            let now = change.now.clone()?;
            let info = game.info(&change.key)?;
            if info.blocked || info.console_hidden || info.archive || super::video::label(&change.key).is_some() {
                return None;
            }
            if super::normalize_value(&now) == super::normalize_value(&info.default) {
                return None;
            }
            let rank = FIRST.iter().position(|k| *k == change.key).unwrap_or(FIRST.len());
            Some((rank, Check { key: change.key.clone(), expected: now }))
        })
        .collect();
    picks.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.key.cmp(&b.1.key)));
    picks.into_iter().take(3).map(|(_, check)| check).collect()
}
