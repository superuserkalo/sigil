//! The website's data (sigilmods.app/deadlock-config), written from Sigil's own engine so the page
//! and the app agree.
//!
//! - `export_site_configs` (ignored, network): fetches the community configs and Valve's convar
//!   list the way the app does, then writes `site/data/configs/perf.json` and `convars.json`.
//!   Run it through `scripts/export-site-configs.sh`.
//! - `crosshair_web_parity_is_current`: the crosshair geometry the page draws, checked against
//!   `tests/fixtures/crosshair-web-parity.json`. `DAH_BLESS=1` rewrites it.

use std::path::{Path, PathBuf};

use deadlock_core::autoexec::convars::parse_dump;
use deadlock_core::crosshair::{Crosshair, builtin_presets};
use deadlock_core::performance::{self, catalog, site_export};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn write_json(path: &Path, value: &Value) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut text = serde_json::to_string(value).unwrap();
    text.push('\n');
    std::fs::write(path, text).unwrap();
}

/// The site's own config: published by the site's owner, featured first.
const FEATURED: &str = "deadlock-max-fps";

/// Whether the page may publish a config's settings: a licence that allows it with a notice
/// (GPL-3.0), or the site owner's own config.
fn publishable(config: &performance::Config) -> bool {
    config.source.license == "GPL-3.0" || config.id() == FEATURED
}

#[test]
#[ignore = "network: fetches configs and Valve's convar list; run scripts/export-site-configs.sh"]
fn export_site_configs() {
    let out = std::env::var_os("DAH_SITE_OUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| manifest().join("../../../site/data/configs"));
    let data = std::env::var_os("DAH_SITE_DATA").map(PathBuf::from).unwrap_or_else(|| {
        let dir = std::env::temp_dir().join(format!("sigil-site-export-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    });
    if std::env::var_os("DAH_SITE_OFFLINE").is_none() {
        let report = performance::refresh(&data).expect("refresh the configs");
        eprintln!("refresh: {report:?}");
        performance::refresh_convar_list(&data).expect("refresh Valve's convar list");
    }
    let loaded = performance::load(&data);
    let game = loaded.game.as_deref();
    assert!(game.is_some(), "Valve's convar list is missing from {}", data.display());
    let stock = std::fs::read_to_string(manifest().join("tests/fixtures/stock-gameinfo.gi")).unwrap();

    let mut configs = Vec::new();
    for config in &loaded.configs {
        if catalog::is_custom(config.id()) || config.id() == catalog::FROM_MOD_ID {
            continue;
        }
        if config.def.gamebanana.is_some() || !publishable(config) {
            continue;
        }
        let mut value = site_export::config_json(config, game);
        value["featured"] = json!(config.id() == FEATURED);
        if config.id() == FEATURED {
            // As the config's own README credits them.
            value["basedOn"] = json!(["dacooderr (OptiLock)", "Sqooky (OptimizationLock)", "boot", "kaizuchanerus"]);
        }
        let options = config.default_options();
        let text = performance::apply_text(&stock, config, &options).expect("apply to the stock fixture").text;
        value["stockSha256"] = json!(format!("{:x}", Sha256::digest(text.as_bytes())));
        configs.push(value);
    }
    assert!(configs.len() >= 5, "only {} configs loaded: {:?}", configs.len(), loaded.errors);
    // Configs Sigil downloads from GameBanana: no stated licence, so a link only.
    let link_only: Vec<Value> = catalog::CONFIGS
        .iter()
        .filter_map(|def| {
            let hosted = def.gamebanana?;
            Some(json!({
                "id": def.id,
                "name": def.name,
                "author": def.author,
                "note": def.note,
                "group": site_export::tier_id(def.tier),
                "link": format!("https://gamebanana.com/mods/{}", hosted.mod_id),
                "modId": hosted.mod_id,
                "linkOnly": true,
            }))
        })
        .collect();
    let tiers: Vec<Value> = catalog::Tier::ALL
        .iter()
        .map(|tier| json!({ "id": site_export::tier_id(*tier), "label": tier.label(), "blurb": tier.blurb() }))
        .collect();
    // The stock file's own ConVars values (the clean gameinfo.gi OptimizationLock keeps current):
    // what "stock" means on the page where the file sets a value over Valve's default.
    let baseline = std::fs::read_to_string(
        performance::fetch::cache_root(&data).join("files").join(catalog::BASELINE_ID).join("gameinfo.gi"),
    )
    .expect("the stock gameinfo.gi");
    let stock_convars = performance::convar_values(&baseline);
    let index = performance::fetch::read_index(&data);
    let generated = chrono::Utc::now().format("%Y-%m-%d").to_string();
    write_json(
        &out.join("perf.json"),
        &json!({
            "generated": generated,
            "convarList": { "commit": index.convars_commit, "source": "https://github.com/SteamTracking/GameTracking-Deadlock/blob/master/DumpSource2/convars.txt" },
            "defaultId": FEATURED,
            "groups": tiers,
            "stockConvars": stock_convars,
            "configs": configs,
            "linkOnly": link_only,
        }),
    );

    // Valve's facts for every convar a retail game has (`parse_dump` drops `developmentonly` and
    // `hidden`): [default, min, max, description, flags, read from gameinfo.gi].
    let dump = std::fs::read_to_string(
        performance::fetch::cache_root(&data)
            .join("files")
            .join(performance::fetch::CONVARS_ID)
            .join(performance::fetch::CONVARS_FILE),
    )
    .unwrap();
    let mut facts = serde_json::Map::new();
    for convar in parse_dump(&dump) {
        let blocked = game.and_then(|g| g.info(&convar.name)).is_some_and(|info| info.blocked);
        facts.insert(
            convar.name.clone(),
            json!([convar.default, convar.min, convar.max, convar.description, convar.flags.join(" "), !blocked]),
        );
    }
    write_json(
        &out.join("convars.json"),
        &json!({
            "generated": generated,
            "note": "Every convar a retail game has, as Valve's game data lists it (DumpSource2/convars.txt via SteamTracking/GameTracking-Deadlock): [default, min, max, description, flags, read from gameinfo.gi].",
            "convars": facts,
        }),
    );
    if std::env::var_os("DAH_SITE_DATA").is_none() {
        let _ = std::fs::remove_dir_all(&data);
    }
}

fn crosshair_cases() -> Vec<(String, Crosshair)> {
    let mut cases: Vec<(String, Crosshair)> = builtin_presets()
        .into_iter()
        .map(|preset| (preset.id.to_string(), preset.settings))
        .collect();
    let base = Crosshair::default();
    cases.push(("odd".into(), Crosshair { pip_gap: 7, pip_width: 3, pip_height: 9, pip_outline_gap: 2, pip_outline_border: 3, dot_size: 5, dot_outline_gap: 1, dot_outline_border: 1, dot_opacity: 1.0, ..base.clone() }));
    cases.push(("no-pips".into(), Crosshair { pip_width: 0, dot_size: 6, dot_opacity: 1.0, ..base.clone() }));
    cases.push(("max".into(), Crosshair { pip_gap: 64, pip_width: 64, pip_height: 64, pip_outline_border: 16, pip_outline_gap: 16, dot_size: 64, dot_outline_border: 16, dot_outline_gap: 16, ..base }));
    cases
}

#[test]
fn crosshair_web_parity_is_current() {
    let rect = |r: &deadlock_core::crosshair::Rect| json!([r.x, r.y, r.w, r.h]);
    let mut vectors = Vec::new();
    for (name, crosshair) in crosshair_cases() {
        let mut layouts = Vec::new();
        for scale in [1.0_f32, 1440.0 / 1080.0, 2.0, 0.75] {
            let layout = crosshair.layout(scale);
            layouts.push(json!({
                "scale": scale,
                "pips": layout.pips.iter().map(rect).collect::<Vec<_>>(),
                "pipOutlines": layout.pip_outlines.iter().map(rect).collect::<Vec<_>>(),
                "pipOutlineBorder": layout.pip_outline_border,
                "dot": rect(&layout.dot),
                "dotOutline": rect(&layout.dot_outline),
                "dotOutlineBorder": layout.dot_outline_border,
                "reach": layout.reach,
            }));
        }
        vectors.push(json!({
            "name": name,
            "settings": crosshair,
            "commands": crosshair.command_text(),
            "console": crosshair.console_line(),
            "layouts": layouts,
        }));
    }
    let presets: Vec<Value> = builtin_presets()
        .into_iter()
        .map(|p| json!({ "id": p.id, "name": p.name, "settings": p.settings }))
        .collect();
    let mut text = serde_json::to_string_pretty(&json!({
        "note": "Generated by deadlock-core tests/site_export.rs crosshair_web_parity_is_current.",
        "defaults": Crosshair::default(),
        "gameDefaults": Crosshair::game_defaults(),
        "presets": presets,
        "cases": vectors,
    }))
    .unwrap();
    text.push('\n');
    let path = manifest().join("tests/fixtures/crosshair-web-parity.json");
    if std::env::var_os("DAH_BLESS").is_some() {
        std::fs::write(&path, &text).unwrap();
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("{} missing: run with DAH_BLESS=1", path.display()));
    assert_eq!(text, expected, "crosshair-web-parity.json is stale: run with DAH_BLESS=1");
}

/// CompLock's gameinfo.gi as a config for the page's Pack mode (`site/data/configs/complock.json`),
/// through the same diff and classification as every other config. CompLock publishes the file in
/// jcStani's Complock-App repository under MIT; `scripts/site-complock.py` fetches it at a pinned
/// commit and runs this with:
///   DAH_COMPLOCK_GI        CompLock's gameinfo.gi
///   DAH_COMPLOCK_BASELINE  the stock gameinfo.gi the community configs are diffed against
///   DAH_COMPLOCK_OUT       where to write the config as the page reads it
/// The script fills in CompLock's own name, source and licence afterwards.
#[test]
#[ignore = "input files: run scripts/site-complock.py"]
fn export_complock() {
    let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
    let text = std::fs::read_to_string(var("DAH_COMPLOCK_GI")).unwrap();
    let baseline = std::fs::read_to_string(var("DAH_COMPLOCK_BASELINE")).unwrap();
    let def: &'static catalog::ConfigDef = Box::leak(Box::new(catalog::ConfigDef {
        id: "complock",
        name: "CompLock",
        author: "HoppCX",
        tier: catalog::Tier::Balanced,
        source: "mod",
        folders: &[],
        file: "gameinfo.gi",
        videos: &[],
        testing: false,
        note: "",
        gamebanana: None,
    }));
    let meta = performance::fetch::CachedConfig {
        id: "complock".into(),
        version: String::new(),
        commit: String::new(),
        date: String::new(),
        path: "gameinfo.gi".into(),
        blob: String::new(),
        videos: Vec::new(),
    };
    let parsed = performance::generate::parse(&baseline);
    let config = performance::Config::from_texts(def, &meta, &parsed, &text, &[], None);
    let value = site_export::config_json(&config, None);
    write_json(Path::new(&var("DAH_COMPLOCK_OUT")), &value);
}
