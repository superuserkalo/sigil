//! The website's data (sigilmods.app/deadlock-config), written from Sigil's own engine so the page
//! and the app agree.
//!
//! - `export_site_configs` (ignored, network): fetches the community configs and Valve's convar
//!   list the way the app does, then writes `site/data/configs/perf.json` and `convars.json`.
//!   Run it through `scripts/export-site-configs.sh`.

use std::path::{Path, PathBuf};

use deadlock_core::autoexec::convars::parse_dump;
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
