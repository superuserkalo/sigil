//! Hold place (`spec.md` A1): a card the player switches stays where it is, in the group it was
//! in, until the page is left or the filter changes. The switch, the dim look and the counts
//! follow at once; only the card's place waits. Driven headless on the real view over a real
//! game folder, so the toggle renames a real file and the folder read lands as in the app.

use rune::{Env, Runtime};

use crate::app::{self, State};

/// A game folder with `mods` real VPKs, every fifth slot off.
fn game(name: &str, mods: u16) -> std::path::PathBuf {
    use deadlock_core::addons::{DISABLED_SUFFIX, slot_path};
    let root = std::env::temp_dir().join(format!("sigil-hold-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let addons = deadlock_core::deploy::addons_dir(&root);
    std::fs::create_dir_all(&addons).expect("addons folder");
    let packs = root.join("packs");
    for slot in 1..=mods {
        let staging = root.join("staging").join(slot.to_string());
        let folder = staging.join("materials").join(format!("m{slot}"));
        std::fs::create_dir_all(&folder).expect("staging");
        std::fs::write(folder.join("part.vmat_c"), slot.to_string()).expect("staging file");
        let vpk = deadlock_core::vpk_write::pack_vpk_single(&deadlock_core::vpk_write::PackOptions::new(staging, packs.clone(), format!("m{slot}")))
            .expect("pack");
        let suffix = if slot % 5 == 0 { format!("_dir.vpk{DISABLED_SUFFIX}") } else { "_dir.vpk".to_string() };
        let path = slot_path(&addons, slot, &suffix);
        std::fs::create_dir_all(path.parent().expect("folder")).expect("slot folder");
        std::fs::rename(vpk.dir_path, path).expect("move");
    }
    let _ = std::fs::remove_dir_all(root.join("staging"));
    root
}

fn runtime(name: &str, list: bool) -> (Runtime<State>, std::path::PathBuf) {
    let root = game(name, 12);
    let mut s = crate::data::init_state();
    crate::bench_scenes::installed_stress_of(&mut s, 12);
    s.demo = false;
    // The page's poll looks up requirements and missing previews on GameBanana: a test never does.
    s.prefs.offline = true;
    let ids: Vec<u64> = s.installed.library.mods.iter().filter_map(|m| m.gamebanana_id).collect();
    s.installed.preview_tried.extend(ids);
    s.game_root = Some(root.clone());
    crate::data::scan_addons_now(&mut s);
    if list {
        s.installed.layout = super::layout::Layout::List;
    }
    s.prefs.reduce_motion = false;
    let mut rt = Runtime::new(s, app::view, (1360.0, 1400.0), Env::new(true, 1.0));
    rt.check_live_only(false);
    // The app's poll lets the held slots go on the frame after a filter change.
    rt.poll = Some(|s, _, _| {
        super::hold::poll(s);
        false
    });
    settle(&mut rt);
    (rt, root)
}

fn settle(rt: &mut Runtime<State>) {
    for n in 0..240 {
        if !rt.frame(1.0 / 60.0) && n > 2 {
            return;
        }
    }
}

fn rect(rt: &Runtime<State>, key: &str) -> Option<[f32; 4]> {
    rt.elements().into_iter().filter(|e| !e.exiting).find(|e| e.key.as_deref() == Some(key)).map(|e| e.rect)
}

fn press(rt: &mut Runtime<State>, key: &str) {
    let r = rect(rt, key).unwrap_or_else(|| panic!("no {key} to press"));
    let (x, y) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

/// The folder read the toggle started, as the app's poll takes it, then the page at rest.
fn land(rt: &mut Runtime<State>) {
    let wait = std::time::Instant::now();
    while rt.state.addon_job.is_running() && wait.elapsed() < std::time::Duration::from_secs(30) {
        std::thread::sleep(std::time::Duration::from_millis(5));
        rt.update_if(|s, _tx| crate::data::take_addon_scan(s));
    }
    rt.update_if(|s, _tx| crate::data::take_addon_scan(s) | super::poll(s));
    settle(rt);
}

fn enabled(rt: &Runtime<State>, slot: u16) -> Option<bool> {
    rt.state.addons.addons.iter().find(|a| a.slot == slot).map(|a| a.enabled)
}

/// Every card or row on the page, by key, with its rect.
fn cards(rt: &Runtime<State>, prefix: &str) -> Vec<(String, [i32; 4])> {
    let mut out: Vec<(String, [i32; 4])> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| {
            let key = e.key.filter(|k| k.strip_prefix(prefix).is_some_and(|n| n.chars().all(|c| c.is_ascii_digit())))?;
            Some((key, e.rect.map(|v| v.round() as i32)))
        })
        .collect();
    out.sort();
    out
}

fn holds_place(list: bool) {
    let _globals = crate::ui::test_globals();
    let (mut rt, root) = runtime(if list { "list" } else { "grid" }, list);
    let prefix = if list { "addon-row-" } else { "addon-" };
    let before = cards(&rt, prefix);
    assert!(before.len() >= 10, "the page shows the library: {before:?}");
    assert_eq!(enabled(&rt, 2), Some(true));

    // Off: the switch flips, the card stays where it was, and nothing else moves.
    press(&mut rt, "toggle-02");
    land(&mut rt);
    assert_eq!(enabled(&rt, 2), Some(false), "the switch turned the mod off");
    assert_eq!(cards(&rt, prefix), before, "a card moved when one mod was switched off");

    // On again: still in place.
    press(&mut rt, "toggle-02");
    land(&mut rt);
    // The stress library files several mods under one hero, so turning one on asks first.
    if rt.state.installed.gates.open.is_some() {
        rt.update(|s, _| {
            s.installed.gates.open = None;
            super::toggle_one(s, 2, true);
        });
        land(&mut rt);
    }
    assert_eq!(enabled(&rt, 2), Some(true));
    assert_eq!(cards(&rt, prefix), before, "a card moved when the mod was switched back on");

    // Off, then a filter change: the page regroups.
    press(&mut rt, "toggle-03");
    land(&mut rt);
    assert_eq!(cards(&rt, prefix), before, "a card moved when one mod was switched off");
    press(&mut rt, "installed-show-Enabled");
    settle(&mut rt);
    assert!(rect(&rt, &format!("{prefix}03")).is_none(), "Show Enabled still shows the mod switched off");
    press(&mut rt, "installed-show-All");
    settle(&mut rt);
    assert_ne!(cards(&rt, prefix), before, "back on All, the mod switched off is in Disabled");
    let _ = std::fs::remove_dir_all(&root);
}

/// Turning every mod off moves every card under Disabled at once, also after a single switch held
/// one in place: the page showed the old groups until a heading was closed and opened.
#[test]
fn turning_all_off_regroups_at_once() {
    let _globals = crate::ui::test_globals();
    let (mut rt, root) = runtime("bulk", false);
    press(&mut rt, "toggle-02");
    land(&mut rt);
    assert!(super::hold::active(&rt.state).is_some(), "one switch holds its card");
    rt.update(|s, _| super::apply_bulk(s, false));
    assert!(rt.state.addons.addons.iter().all(|a| !a.enabled), "the switches follow the press");
    assert!(super::hold::active(&rt.state).is_none(), "no card keeps its old group");
    settle(&mut rt);
    let off = cards(&rt, "addon-");
    land(&mut rt);
    assert_eq!(cards(&rt, "addon-"), off, "the folder read that follows changes nothing");
    rt.update(|s, _| super::apply_bulk(s, true));
    assert!(super::hold::active(&rt.state).is_none() && rt.state.addons.addons.iter().all(|a| a.enabled));
    land(&mut rt);
    let _ = std::fs::remove_dir_all(&root);
}

/// SGL-ZLDZ-92HW: another program renamed or removed slot files while Sigil showed the old rows.
#[test]
fn a_switch_on_a_stale_row_follows_the_folder() {
    let _globals = crate::ui::test_globals();
    let (mut rt, root) = runtime("stale", false);
    let addons = deadlock_core::deploy::addons_dir(&root);
    std::fs::rename(addons.join("pak01_dir.vpk"), addons.join("pak01_dir.vpk.disabled")).expect("rename");
    assert_eq!(enabled(&rt, 1), Some(true), "the row is stale");
    rt.state.status.clear();

    // Already off on disk: the row follows, with no error.
    rt.update(|s, _| super::toggle_one(s, 1, false));
    assert_eq!(enabled(&rt, 1), Some(false), "the row shows what the folder holds");
    assert_eq!(rt.state.status, "", "what the player asked for is no error");
    land(&mut rt);
    assert_eq!(enabled(&rt, 1), Some(false));
    // The next press works.
    rt.update(|s, _| super::toggle_one(s, 1, true));
    assert!(addons.join("pak01_dir.vpk").is_file());
    land(&mut rt);

    // The file is gone: the error shows, and the row goes with the read it starts.
    std::fs::remove_file(addons.join("pak02_dir.vpk")).expect("remove");
    assert_eq!(enabled(&rt, 2), Some(true), "the row is stale");
    rt.update(|s, _| super::toggle_one(s, 2, false));
    assert!(rt.state.status.contains("not installed"), "{}", rt.state.status);
    land(&mut rt);
    assert_eq!(enabled(&rt, 2), None, "a row whose file is gone does not stay");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_switched_card_holds_its_place_in_the_grid() {
    holds_place(false);
}

#[test]
fn a_switched_row_holds_its_place_in_the_list() {
    holds_place(true);
}
