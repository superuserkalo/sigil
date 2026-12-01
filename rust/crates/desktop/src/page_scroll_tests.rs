//! Every page scrolls. Each page is opened in a window shorter than its content and a wheel
//! over the content must move it. Guards the height chain from the window down to each page's
//! scroll viewport: one wrapper without a bounded height (no `min_h(0)` on a growing column)
//! makes the viewport as tall as its content, and then nothing scrolls (0.1.46: the sidebar
//! glide's wrapper did that to Performance, Stats and others).

use rune::{Env, Runtime};

use crate::app::{self, State};

const BROWSE_FIXTURE: &str = include_str!("../fixtures/browse/subfeed.json");

/// Wide enough for the sidebar and a page, and shorter than every listed page's content.
const WIDTH: f32 = 1100.0;
const HEIGHT: f32 = 260.0;

fn scene(name: &str) -> fn(&mut State) {
    crate::all_scenes()
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, f)| *f)
        .unwrap_or_else(|| panic!("no scene {name}"))
}

fn runtime_with(name: &str, h: f32, extra: impl FnOnce(&mut State)) -> Runtime<State> {
    let mut s = crate::data::init_state();
    s.prefs.reduce_motion = true;
    if name.starts_with("browse") {
        // Headless scenes read the stored subfeed; a test is not headless, so load it here.
        crate::data::browse_from_body(&mut s, BROWSE_FIXTURE);
        if let Some(page) = s.browse.page.as_mut() {
            page.complete = true;
        }
    }
    scene(name)(&mut s);
    extra(&mut s);
    let mut rt = Runtime::new(s, app::view, (WIDTH, h), Env::new(true, 1.0));
    rt.check_live_only(false);
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<State>) {
    for n in 0..240 {
        if !rt.frame(1.0 / 60.0) && n > 2 {
            return;
        }
    }
}

/// How far the page's content (right of the sidebar) is scrolled: the most any element of it
/// is carried by its scroll viewports. The sidebar's own list does not count.
fn scrolled(rt: &Runtime<State>) -> f32 {
    let left = rect(rt, "main-glide").map_or(0.0, |r| r[0]);
    rt.elements()
        .iter()
        .filter(|e| !e.exiting && e.rect[0] >= left - 0.5)
        .map(|e| e.scrolled[1])
        .fold(0.0, f32::max)
}

fn rect(rt: &Runtime<State>, key: &str) -> Option<[f32; 4]> {
    rt.elements().into_iter().find(|e| !e.exiting && e.key.as_deref() == Some(key)).map(|e| e.rect)
}

/// A point inside `key`'s part of the window (the page area when `key` is empty).
fn point(rt: &Runtime<State>, h: f32, key: &str) -> Option<(f32, f32)> {
    let r = rect(rt, if key.is_empty() { "main-glide" } else { key })?;
    let (x0, y0) = (r[0].max(0.0), r[1].max(0.0));
    let (x1, y1) = ((r[0] + r[2]).min(WIDTH), (r[1] + r[3]).min(h));
    (x1 > x0 + 4.0 && y1 > y0 + 4.0).then(|| ((x0 + x1) / 2.0, y0 + (y1 - y0) * 0.7))
}

/// Shell parts that must fit the window: a scroll viewport inside them is bounded only if they
/// are.
const SHELL: &[&str] = &["root", "main-glide", "main", "page"];

/// Why `rt`'s page does not scroll under a wheel at `key`, if it does not.
fn wheel_problem(rt: &mut Runtime<State>, h: f32, key: &str) -> Option<String> {
    for part in SHELL {
        if let Some(r) = rect(rt, part)
            && r[1] + r[3] > h + 0.5
        {
            return Some(format!("shell `{part}` is {:.0} tall in a {h:.0} window", r[3]));
        }
    }
    let Some((x, y)) = point(rt, h, key) else {
        return Some(format!("no `{key}` on screen"));
    };
    let before = scrolled(rt);
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    rt.wheel(x, y, -240.0);
    settle(rt);
    let after = scrolled(rt);
    (after <= before + 1.0).then(|| format!("a wheel at ({x:.0}, {y:.0}) moved nothing ({before:.0} to {after:.0})"))
}

/// A page and where to wheel on it: `at` names an element (empty: the page beside the sidebar).
struct Case {
    what: String,
    scene: &'static str,
    setup: Box<dyn Fn(&mut State)>,
    at: &'static str,
}

fn case(scene: &'static str, at: &'static str) -> Case {
    Case { what: scene.to_string(), scene, setup: Box::new(|_| {}), at }
}

fn cases() -> Vec<Case> {
    use crate::screens::settings::Tab as SettingsTab;
    use crate::screens::stats::Tab as StatsTab;
    let mut out = vec![
        case("browse", ""),
        case("browse-dashboard", ""),
        case("browse-list", ""),
        case("demo-installed", ""),
        case("installed-list", ""),
        case("installed-overlap-badges", ""),
        case("locker", ""),
        case("locker-list", ""),
        // The Crosshair page keeps the stage in view and scrolls its controls column.
        case("crosshair", "crosshair-controls-scroll"),
        case("crosshair-community", "crosshair-controls-scroll"),
        case("autoexec-file", ""),
        case("autoexec-presets", ""),
        case("autoexec-flags", ""),
        case("performance", ""),
        case("performance-detail", ""),
        case("performance-editor", ""),
        case("stats", ""),
        case("stats-board", ""),
        case("stats-loading-parts", ""),
        case("conflicts", ""),
        case("profiles", ""),
        case("profiles-list", ""),
        case("servers", ""),
        case("servers-maps", ""),
        case("downloads-page", ""),
        case("updates", ""),
        case("installed-updates", ""),
        case("servers-map-detail", ""),
        case("stats-hero", ""),
        case("stats-people", ""),
        case("browse-creator", ""),
    ];
    // The mod details: the dialog (one viewport under both columns) and docked beside the grid.
    for (what, at, docked) in [
        ("details reading column", "browse-details-reading", false),
        ("details action column", "browse-details-info", false),
        ("details docked", "browse-details-dock-scroll", true),
    ] {
        out.push(Case {
            what: what.to_string(),
            scene: "browse",
            setup: Box::new(move |s| open_details(s, docked)),
            at,
        });
    }
    for tab in StatsTab::ROW {
        out.push(Case {
            what: format!("stats-profile {tab:?}"),
            scene: "stats-profile",
            setup: Box::new(move |s| s.stats.tab = tab),
            at: "",
        });
    }
    for tab in [
        SettingsTab::Game,
        SettingsTab::Backups,
        SettingsTab::Mods,
        SettingsTab::General,
        SettingsTab::Appearance,
        SettingsTab::Integrations,
        SettingsTab::Privacy,
        SettingsTab::Network,
        SettingsTab::Logs,
        SettingsTab::Storage,
        SettingsTab::Experimental,
        SettingsTab::About,
    ] {
        out.push(Case {
            what: format!("settings {tab:?}"),
            scene: "settings",
            setup: Box::new(move |s| crate::screens::settings::scene_tab(s, tab)),
            at: "settings-scroll",
        });
    }
    out
}

/// Opens the first card's details, as a press on it does (the page itself loads later).
fn open_details(s: &mut State, docked: bool) {
    let Some(first) = s.browse.page.as_ref().and_then(|p| p.mods.first()) else { return };
    let card = crate::screens::browse::clone_card(first);
    s.browse_view.details = Some(crate::screens::browse::Details::from_card(&card));
    s.browse_view.docked = docked;
}

/// Every page, in a window shorter than its content, scrolls under the wheel.
#[test]
fn every_page_scrolls_under_the_wheel() {
    let _globals = crate::ui::test_globals();
    let mut broken = Vec::new();
    for c in cases() {
        let mut rt = runtime_with(c.scene, HEIGHT, &c.setup);
        if let Some(why) = wheel_problem(&mut rt, HEIGHT, c.at) {
            broken.push(format!("{}: {why}", c.what));
        }
    }
    assert!(broken.is_empty(), "pages that do not scroll:\n{}", broken.join("\n"));
}

/// Page Down and End scroll the page under the pointer, as the wheel does.
#[test]
fn page_keys_scroll_the_page() {
    let _globals = crate::ui::test_globals();
    let mut broken = Vec::new();
    for name in ["performance", "stats-profile", "demo-installed", "autoexec-file"] {
        for key in [rune::Key::PageDown, rune::Key::End] {
            let mut rt = runtime_with(name, HEIGHT, |_| {});
            let Some((x, y)) = point(&rt, HEIGHT, "") else {
                broken.push(format!("{name}: no page"));
                continue;
            };
            rt.pointer_move(x, y);
            rt.frame(1.0 / 60.0);
            rt.key(rune::KeyEvent { key: key.clone(), mods: Default::default() });
            settle(&mut rt);
            if scrolled(&rt) < 1.0 {
                broken.push(format!("{name}: {key:?} moved nothing"));
            }
        }
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

/// Dragging the scroll bar's thumb scrolls the page, on pages the 0.1.46 shell left unbounded.
#[test]
fn dragging_the_thumb_scrolls_the_page() {
    let _globals = crate::ui::test_globals();
    let mut broken = Vec::new();
    for (name, viewport) in [("performance", "perf-list-scroll"), ("stats-profile", "stats-scroll"), ("demo-installed", "installed-scroll")] {
        let mut rt = runtime_with(name, HEIGHT, |_| {});
        let thumb = rt
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some("thumb") && e.path.contains(viewport))
            .map(|e| e.rect);
        let Some(r) = thumb else {
            broken.push(format!("{name}: no thumb on {viewport}"));
            continue;
        };
        let (x, y) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
        rt.pointer_move(x, y);
        rt.frame(1.0 / 60.0);
        rt.pointer_down(x, y);
        rt.frame(1.0 / 60.0);
        for step in 1..=6 {
            rt.pointer_move(x, y + 10.0 * step as f32);
            rt.frame(1.0 / 60.0);
        }
        rt.pointer_up(x, y + 60.0);
        settle(&mut rt);
        if scrolled(&rt) < 1.0 {
            broken.push(format!("{name}: dragging the thumb moved nothing"));
        }
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

/// A Stats page fills part by part: a part landing while the player has scrolled down keeps
/// the page where it is.
#[test]
fn stats_parts_arriving_keep_the_scroll_offset() {
    use deadlock_core::stats::parts::{Arrival, Part, PartKind};
    let _globals = crate::ui::test_globals();
    let mut full = crate::data::init_state();
    crate::screens::stats::scene_profile(&mut full);
    let snap = full.stats.snapshot.clone().expect("fixture snapshot");
    let mut rt = runtime_with("stats-loading-parts", HEIGHT, |_| {});
    assert!(wheel_problem(&mut rt, HEIGHT, "").is_none(), "the loading page does not scroll");
    let before = scrolled(&rt);
    let id = snap.account_id;
    let arrive = |kind: PartKind, part: Part| Arrival {
        account_id: id,
        kind,
        part: Ok(part),
        from_cache: false,
        last: true,
        age: Default::default(),
    };
    for arrival in [
        arrive(PartKind::Rank, Part::Rank(snap.rank.clone(), Default::default())),
        arrive(PartKind::Heroes, Part::Heroes(snap.heroes.clone())),
        arrive(PartKind::Matches, Part::Matches(snap.matches.clone())),
    ] {
        rt.update(move |s, _| crate::screens::stats::progress::apply(s, vec![(arrival, Vec::new())]));
        settle(&mut rt);
        let now = scrolled(&rt);
        assert!(now > 1.0, "a part arriving put the page back at the top ({before:.0} to {now:.0})");
    }
}

