//! The website's copy of a config (sigilmods.app/deadlock-config): what the page's in-browser
//! patcher needs to write exactly what [`super::apply_text`] writes, and what the page shows.
//!
//! Pure: no network, no disk. `scripts/export-site-configs.sh` runs the ignored test that calls
//! it; the web parity vectors in `tests/fixtures/performance/web-parity.json` come from it too.

use serde_json::{Value, json};

use super::{Config, ConvarState, GameConvars, Options};

/// A config as the page reads it. Only GitHub configs with a licence that allows it are exported
/// with their values; the caller decides which (`exportable`).
pub fn config_json(config: &Config, game: Option<&GameConvars>) -> Value {
    let quality = config.quality();
    let cut = |c: super::quality::Cut| match c {
        super::quality::Cut::Kept => "kept",
        super::quality::Cut::Lowered => "lowered",
        super::quality::Cut::Cut => "cut",
    };
    let state = |key: &str| match game.map(|g| g.state(key)) {
        Some(ConvarState::Ignored) => "ignored",
        Some(ConvarState::Unknown) => "unknown",
        _ => "read",
    };
    let opt_ins: Vec<Value> = config
        .switchable()
        .map(|opt| {
            json!({
                "key": opt.key,
                "value": opt.value,
                "group": opt.group.id(),
                "groupLabel": opt.group.label(),
                "on": opt.group.on_by_default(),
                "stock": opt.stock,
                "state": state(&opt.key),
            })
        })
        .collect();
    json!({
        "id": config.id(),
        "name": config.name(),
        "author": config.def.author,
        "note": config.def.note,
        "testing": config.def.testing,
        "source": {
            "name": config.source.name,
            "url": config.source.url(),
            "license": config.source.license,
        },
        "credit": config.credit(),
        "link": config.link(),
        "version": config.version,
        "commit": config.commit,
        "date": config.date,
        "group": tier_id(config.tier()),
        "quality": {
            "drawDistance": cut(quality.draw_distance),
            "models": cut(quality.models),
            "textures": cut(quality.textures),
            "colour": cut(quality.colour),
            "line": quality.line(),
        },
        "convars": config.body.convars,
        "optIns": opt_ins,
        "sectionOps": config.body.section_ops,
        "held": config.body.held,
        "ignored": config.ignored,
        "unknown": config.unknown,
        "video": config.videos.iter().map(|set| json!({
            "file": set.file,
            "label": set.label,
            "settings": set.settings,
        })).collect::<Vec<_>>(),
    })
}

pub fn tier_id(tier: super::Tier) -> &'static str {
    match tier {
        super::Tier::Light => "light",
        super::Tier::Balanced => "balanced",
        super::Tier::MaxFps => "maxfps",
        super::Tier::Potato => "potato",
    }
}

/// The switches as the page's patcher takes them.
pub fn options_json(options: &Options) -> Value {
    json!({
        "optIns": options.opt_ins,
        "engine": options.engine,
        "edits": options.edits,
    })
}
