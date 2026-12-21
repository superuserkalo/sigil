//! One build of each shared part (`ui::parts`): a screen that draws its own slider, checkbox,
//! progress bar, busy glyph, chip or uppercase section head fails here. Build it with the `Ui`
//! method instead (`slider`, `checkbox`, `check_row`, `progress`, `busy`, `filter_chip`, `tag`,
//! `section_head`).
//!
//! The pages still hold their copies from before the shared layer, listed in `BEFORE` by the
//! run that moves them (`.scratch/design/app-feel/spec.md` 9). The guard fails on a copy that is
//! not in the list, so no new one appears, and on a line of the list that no longer matches, so
//! each run deletes its lines as it converts them. Run G expects the list to hold only the
//! out of scope lines.

/// (kind, file under `src/`, function) for each copy that predates the shared parts.
const BEFORE: &[(&str, &str, &str)] = &[
    // Run B.
    ("busy", "screens/browse/collections.rs", "collection_dialog"),
    ("busy", "screens/browse/details.rs", "install_block"),
    ("busy", "screens/browse/grid/cards.rs", "card_el"),
    ("busy", "screens/browse/grid/menus.rs", "categories_pending"),
    ("busy", "screens/browse/grid/menus.rs", "list_row"),
    ("busy", "screens/browse/grid/menus.rs", "tail_row"),
    ("busy", "screens/browse/panels.rs", "hero_picker_dialog"),
    ("busy", "screens/browse/quick.rs", "glyph"),
    ("checkbox", "screens/import.rs", "checkbox"),
    ("chip", "screens/browse/quick.rs", "status_chip"),
    ("slider", "screens/browse/grid/menus.rs", "audio_slider"),
    ("uppercase", "screens/browse/details/content.rs", "update_card"),
    ("uppercase", "screens/browse/grid/cards.rs", "nsfw_tag"),
    // Run C.
    ("busy", "screens/installed.rs", "update_chip"),
    ("busy", "screens/installed.rs", "updates_chip"),
    ("busy", "screens/installed/sound.rs", "button"),
    ("busy", "screens/profiles.rs", "import_layer"),
    ("busy", "screens/profiles.rs", "import_row"),
    ("checkbox", "screens/installed.rs", "check_box"),
    ("checkbox", "screens/packs.rs", "checkbox"),
    ("checkbox", "screens/profiles.rs", "checkbox"),
    ("checkbox", "screens/profiles.rs", "snapshot_row"),
    ("checkbox", "screens/profiles.rs", "switcher"),
    ("chip", "screens/installed.rs", "filter_chip"),
    ("chip", "screens/installed.rs", "update_chip"),
    ("chip", "screens/installed.rs", "updates_chip"),
    ("chip", "screens/installed/order.rs", "place_chip"),
    ("chip", "screens/installed/search.rs", "solo_chip"),
    ("chip", "screens/installed/tools.rs", "merged_chip"),
    // Run D.
    ("checkbox", "screens/settings/support.rs", "checkbox"),
    ("chip", "screens/settings.rs", "theme_chip"),
    ("slider", "screens/settings/personalize.rs", "slider"),
    ("uppercase", "screens/settings.rs", "sheet_head"),
    // Run E.
    ("busy", "screens/locker/card_art.rs", "dialog"),
    ("busy", "screens/locker/game_sounds.rs", "play_button"),
    ("busy", "screens/locker/game_sounds.rs", "swap_panel"),
    ("busy", "screens/performance/benchmark/view.rs", "running_view"),
    ("busy", "screens/performance/hosted.rs", "files"),
    ("checkbox", "screens/locker.rs", "picker_dialog"),
    ("slider", "screens/locker/cards.rs", "el_slider"),
    ("slider", "screens/performance/scale.rs", "view"),
    ("uppercase", "screens/locker.rs", "general_card"),
    ("uppercase", "screens/locker.rs", "general_page"),
    ("uppercase", "screens/locker.rs", "hero_page"),
    // Run F.
    ("busy", "screens/servers.rs", "join_dialog"),
    ("busy", "screens/servers_host/view.rs", "server_section"),
    ("busy", "screens/servers_host/view.rs", "setup_section"),
    ("busy", "screens/servers_host/view.rs", "step_mark"),
    ("checkbox", "screens/servers.rs", "menu_row"),
    ("checkbox", "screens/servers_host/view.rs", "map_row"),
    ("chip", "screens/servers.rs", "toggle_chip"),
    ("chip", "screens/stats/heroes.rs", "hero_chip"),
    ("chip", "screens/stats/roll.rs", "hero_chip"),
    ("chip", "screens/stats/shared.rs", "hero_chip"),
    // Out of scope (agent pages and the 3D viewer): they stay.
    ("busy", "screens/workbench.rs", "tool_line"),
    ("chip", "viewer/controls.rs", "recording_pill"),
    ("progress", "viewer/mod.rs", "waiting"),
    ("slider", "viewer/controls.rs", "exposure_row"),
    ("slider", "viewer/controls.rs", "timeline"),
    ("slider", "viewer/mod.rs", "seek_bar"),
];

fn sources() -> Vec<(String, String)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut stack = vec![root.clone()];
    let mut out = Vec::new();
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("read src") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            if !name.ends_with(".rs") || name.ends_with("_tests.rs") || name == "tests.rs" {
                continue;
            }
            let rel = path.strip_prefix(&root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
            if rel == "ui.rs" || rel == "ui/parts.rs" {
                continue;
            }
            out.push((rel, std::fs::read_to_string(&path).unwrap_or_default()));
        }
    }
    out
}

/// What each function builds of its own, roughly: the function bodies are split at `fn `.
fn copies() -> Vec<(String, String, String)> {
    let mut found = Vec::new();
    for (path, text) in sources() {
        let code = text.split("#[cfg(test)]").next().unwrap_or_default();
        for body in code.split("fn ").skip(1) {
            let name: String = body.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            let mut kinds = Vec::new();
            if body.contains("role(\"slider\")") {
                kinds.push("slider");
            }
            if body.contains("icons::CHECK")
                && ["size(16.0, 16.0)", "size(18.0, 18.0)", "size(14.0, 14.0)"].iter().any(|s| body.contains(s))
            {
                kinds.push("checkbox");
            }
            if body.contains("role(\"progressbar\")") {
                kinds.push("progress");
            }
            // A still loader glyph reads as hung: the busy mark pulses while work runs.
            if body.contains("icons::LOADER") {
                kinds.push("busy");
            }
            // Section heads are sentence case everywhere.
            if body.contains(".to_uppercase())") || body.contains("MICRO_CAPS)") {
                kinds.push("uppercase");
            }
            if (name.ends_with("_chip") || name.ends_with("_pill")) && body.contains(".radius(") && !path.starts_with("ui/") {
                kinds.push("chip");
            }
            for kind in kinds {
                found.push((kind.to_string(), path.clone(), name.clone()));
            }
        }
    }
    found.sort();
    found.dedup();
    found
}

#[test]
fn screens_build_no_shared_part_of_their_own() {
    let found = copies();
    let listed = |k: &str, p: &str, n: &str| BEFORE.iter().any(|&(a, b, c)| a == k && b == p && c == n);
    let new: Vec<String> = found
        .iter()
        .filter(|(k, p, n)| !listed(k, p, n))
        .map(|(k, p, n)| format!("{k}: {p}: fn {n}"))
        .collect();
    let gone: Vec<String> = BEFORE
        .iter()
        .filter(|&&(k, p, n)| !found.iter().any(|(a, b, c)| a == k && b == p && c == n))
        .map(|(k, p, n)| format!("(\"{k}\", \"{p}\", \"{n}\")"))
        .collect();
    assert!(
        new.is_empty(),
        "a screen builds its own part; use the Ui method (ui/parts.rs):\n{}",
        new.join("\n")
    );
    assert!(gone.is_empty(), "converted: delete these lines from BEFORE in ui/parts_tests.rs:\n{}", gone.join("\n"));
}
