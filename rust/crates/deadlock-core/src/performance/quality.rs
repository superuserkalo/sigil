//! How hard a config cuts what a player sees, from the values it writes, and the group (Light to
//! Potato) that follows. Before 0.1.47 the group was set by hand in `catalog` from the author's
//! own label ("FPS", "Max FPS", "Potato"), which put configs that cut about the same in
//! different groups.
//!
//! Four things decide it, each a convar the game reads from `gameinfo.gi` and the settings menu
//! does not also set (a menu value in `video.txt` loads after `gameinfo.gi`, so it would not say
//! what the player sees): draw distance (`r_farz`), model detail
//! (`sc_screen_size_lod_scale_override`), the texture size cap
//! (`r_texture_stream_max_resolution`) and colour correction (`mat_colorcorrection`).
//! Shadows, fog, lighting and particle settings are cut by nearly every config, so they do not
//! tell configs apart. The thresholds come from the authors' own notes: OptiLock calls a draw
//! distance of 7000 "as low as I'd go" and a model detail of 0.01 "cursed".

use super::{Config, Tier};

/// How far one thing moves from stock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cut {
    Kept,
    Lowered,
    Cut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quality {
    pub draw_distance: Cut,
    pub models: Cut,
    pub textures: Cut,
    pub colour: Cut,
}

fn number(value: Option<&str>) -> Option<f64> {
    value?.trim().trim_matches('"').parse().ok()
}

impl Quality {
    /// From a lookup of the values the config writes (`None`: the config leaves it alone).
    pub fn from_values<'a>(get: impl Fn(&str) -> Option<&'a str>) -> Quality {
        let draw_distance = match number(get("r_farz")) {
            Some(far) if far > 0.0 && far < 7000.0 => Cut::Cut,
            Some(far) if far > 0.0 => Cut::Lowered,
            _ => Cut::Kept,
        };
        let models = match number(get("sc_screen_size_lod_scale_override")) {
            Some(scale) if (0.0..0.05).contains(&scale) => Cut::Cut,
            Some(scale) if scale >= 0.05 => Cut::Lowered,
            _ => Cut::Kept,
        };
        // Valve's list gives this convar a minimum of 512, so the 128, 64 and 1 configs write
        // all end at the same cap: lowered, never further.
        let textures = match number(get("r_texture_stream_max_resolution")) {
            Some(size) if size < 4096.0 => Cut::Lowered,
            _ => Cut::Kept,
        };
        let colour = match get("mat_colorcorrection").map(|v| v.trim().trim_matches('"').to_ascii_lowercase()) {
            Some(v) if v == "false" || v == "0" => Cut::Cut,
            _ => Cut::Kept,
        };
        Quality { draw_distance, models, textures, colour }
    }

    /// From the convars the config writes (the ones the game refuses are not counted).
    pub fn of(config: &Config) -> Quality {
        const KEYS: [&str; 4] = [
            "r_farz",
            "sc_screen_size_lod_scale_override",
            "r_texture_stream_max_resolution",
            "mat_colorcorrection",
        ];
        let mut found: [Option<&str>; 4] = [None; 4];
        for (key, value) in config.body_convars() {
            if let Some(at) = KEYS.iter().position(|k| k == key) {
                found[at] = Some(value.as_str());
            }
        }
        Quality::from_values(|key| KEYS.iter().position(|k| *k == key).and_then(|at| found[at]))
    }

    fn axes(&self) -> [(Cut, &'static str); 4] {
        [
            (self.draw_distance, "draw distance"),
            (self.models, "model detail"),
            (self.textures, "textures"),
            (self.colour, "colour"),
        ]
    }

    /// Potato: colour correction off (darker and greyer) or two things cut hard. Max FPS: one
    /// thing cut hard. Balanced: something lowered. Light: none of the four touched.
    pub fn tier(&self) -> Tier {
        let hard = self.axes().iter().filter(|(cut, _)| *cut == Cut::Cut).count();
        if self.colour == Cut::Cut || hard >= 2 {
            Tier::Potato
        } else if hard == 1 {
            Tier::MaxFps
        } else if self.axes().iter().any(|(cut, _)| *cut == Cut::Lowered) {
            Tier::Balanced
        } else {
            Tier::Light
        }
    }

    /// One line a player reads on the row: "Cuts draw distance. Lowers model detail and
    /// textures. Keeps colour."
    pub fn line(&self) -> String {
        let mut parts = Vec::new();
        for (cut, verb) in [(Cut::Cut, "Cuts"), (Cut::Lowered, "Lowers"), (Cut::Kept, "Keeps")] {
            let names: Vec<&str> = self
                .axes()
                .iter()
                .filter(|(c, _)| *c == cut)
                .map(|(_, name)| *name)
                .collect();
            if names.is_empty() {
                continue;
            }
            let list = match names.len() {
                1 => names[0].to_string(),
                n => format!("{} and {}", names[..n - 1].join(", "), names[n - 1]),
            };
            parts.push(format!("{verb} {list}."));
        }
        parts.join(" ")
    }
}

/// The four values of each built-in config as its author shipped it (OptimizationLock at
/// c636bda, OptiLock 6.1b, read 2026-11-25) and the group they give. For the tests and the
/// headless scenes; the app reads the values from the downloaded files.
pub const SAMPLES: &[(&str, Option<&str>, Option<&str>, Option<&str>, Option<&str>, Tier)] = &[
    // id, r_farz, lod scale, texture cap, colour correction, group
    ("piggy", None, None, None, None, Tier::Light),
    ("eskay", None, Some("0.55"), Some("128"), Some("1"), Tier::Balanced),
    ("optilock-fps", Some("12000"), Some("0.10"), Some("64"), Some("true"), Tier::Balanced),
    ("sqooky", Some("6800"), Some("0.55"), Some("128"), Some("1"), Tier::MaxFps),
    ("boot", Some("6000"), Some("0.001"), Some("128"), Some("1"), Tier::Potato),
    ("sqooky-max", Some("6000"), Some("0.00001"), Some("128"), Some("1"), Tier::Potato),
    ("kaizu", Some("4500"), Some("0.000001"), Some("1"), None, Tier::Potato),
    ("kaizu-extreme", Some("4000"), Some("0.000001"), Some("1"), Some("0"), Tier::Potato),
    ("optilock-community", Some("7000"), Some("0.001"), Some("1"), Some("false"), Tier::Potato),
    ("optilock-potato", Some("8500"), Some("0.01"), Some("64"), Some("false"), Tier::Potato),
    ("optilock-ultra-potato", Some("7000"), Some("0.001"), Some("64"), Some("false"), Tier::Potato),
    // superuserkalo/deadlock-max-fps at 2026-12-01.
    ("deadlock-max-fps", Some("6000"), Some("0.001"), Some("64"), Some("false"), Tier::Potato),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_configs_land_in_the_group_their_values_say() {
        for &(id, farz, lod, tex, colour, tier) in SAMPLES {
            let quality = Quality::from_values(|key| match key {
                "r_farz" => farz,
                "sc_screen_size_lod_scale_override" => lod,
                "r_texture_stream_max_resolution" => tex,
                "mat_colorcorrection" => colour,
                _ => None,
            });
            assert_eq!(quality.tier(), tier, "{id}: {}", quality.line());
            // The catalog's fallback group (shown before a config is downloaded) agrees.
            assert_eq!(super::super::catalog::config(id).unwrap().tier, tier, "{id} catalog");
        }
    }

    /// The question from the owner: OptiLock FPS writes more lines than boot's Max FPS, yet it
    /// is the lighter one. What it keeps and cuts says so; the line count does not.
    #[test]
    fn optilock_fps_is_lighter_than_boot() {
        let fps = Quality { draw_distance: Cut::Lowered, models: Cut::Lowered, textures: Cut::Lowered, colour: Cut::Kept };
        assert_eq!(fps.line(), "Lowers draw distance, model detail and textures. Keeps colour.");
        let boot = Quality { draw_distance: Cut::Cut, models: Cut::Cut, textures: Cut::Lowered, colour: Cut::Kept };
        assert_eq!(boot.line(), "Cuts draw distance and model detail. Lowers textures. Keeps colour.");
        assert!(fps.tier() < boot.tier());
    }
}
