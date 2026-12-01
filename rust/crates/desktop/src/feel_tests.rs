//! Guards the interaction feel: everything a player can press answers the pointer the way the
//! Performance page does. Under the pointer it lights at once (a paint-only hover, no commit),
//! shows the hand cursor, and darkens while a press is held. Driven headless on the real view.

use rune::{Cursor, Env, Runtime};

use crate::app::{self, State};

const BROWSE_FIXTURE: &str = include_str!("../fixtures/browse/subfeed.json");

/// One representative scene per page or shared surface.
const SCENES: &[&str] = &[
    "performance",
    "performance-detail",
    "demo-installed",
    "installed-list",
    "installed-card-menu",
    "browse-card-stress",
    "browse-list",
    "browse-details",
    "browse-creator",
    "browse-sort-menu",
    "locker",
    "locker-hero",
    "crosshair",
    "autoexec",
    "stats",
    "stats-profile",
    "conflicts",
    "servers",
    "downloads-page",
    "settings-general",
    "profiles",
    "packs-list",
];

/// Roles a player presses.
const PRESSABLE: &[&str] = &[
    "button", "switch", "option", "menuitem", "menuitemradio", "menuitemcheckbox", "tab", "checkbox", "radio", "link",
];

fn scene(name: &str) -> Option<fn(&mut State)> {
    app::scenes()
        .iter()
        .chain(crate::bench_scenes::SCENES.iter())
        .find(|(n, _)| *n == name)
        .map(|(_, f)| *f)
}

fn runtime(name: &str, size: (f32, f32)) -> Option<Runtime<State>> {
    let f = scene(name)?;
    let mut s = crate::data::init_state();
    s.prefs.reduce_motion = false;
    if name.starts_with("browse") {
        crate::data::browse_from_body(&mut s, BROWSE_FIXTURE);
        if let Some(page) = s.browse.page.as_mut() {
            page.complete = true;
        }
    }
    f(&mut s);
    let mut rt = Runtime::new(s, app::view, size, Env::new(true, 1.0));
    rt.check_live_only(false);
    settle(&mut rt);
    Some(rt)
}

fn settle(rt: &mut Runtime<State>) {
    for n in 0..240 {
        if !rt.frame(1.0 / 60.0) && n > 2 {
            return;
        }
    }
}

/// What a pressable element did under the pointer.
#[derive(Debug, Default)]
pub(crate) struct Probe {
    pub key: String,
    pub role: &'static str,
    pub hover: bool,
    pub pointer: bool,
    pub press: bool,
    pub commits: u64,
}

/// Is `i` the element `of`, or inside it?
fn within(els: &[rune::ElementInfo], mut i: usize, of: usize) -> bool {
    loop {
        if i == of {
            return true;
        }
        match els[i].parent {
            Some(p) => i = p,
            None => return false,
        }
    }
}

/// Lit: the element, something inside it, or its parent shows the overlay.
fn lit(els: &[rune::ElementInfo], of: usize, amount: impl Fn(&rune::ElementInfo) -> f32) -> bool {
    let near = |i: usize| within(els, i, of) || els[of].parent == Some(i);
    els.iter().enumerate().any(|(i, e)| amount(e) > 0.01 && near(i))
}

/// Every visible, enabled, pressable element of `name`, probed one at a time.
pub(crate) fn probe(name: &str, size: (f32, f32)) -> Vec<Probe> {
    let Some(rt) = runtime(name, size) else {
        return Vec::new();
    };
    let candidates: Vec<(String, &'static str, (f32, f32))> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && !e.inert && e.focusable && e.opacity > 0.6)
        .filter(|e| PRESSABLE.contains(&e.role))
        .filter_map(|e| {
            let v = e.visible;
            let (x, y) = (v[0] + v[2] / 2.0, v[1] + v[3] / 2.0);
            let inside = v[2] >= 6.0 && v[3] >= 6.0 && x > 0.0 && y > 0.0 && x < size.0 && y < size.1;
            inside.then(|| (e.key.clone().unwrap_or_else(|| e.label.clone().unwrap_or_else(|| e.path.clone())), e.role, (x, y)))
        })
        .collect();
    let mut out = Vec::new();
    let mut rt = rt;
    for (key, role, (x, y)) in candidates {
        let find = |rt: &Runtime<State>| {
            let els = rt.elements();
            let i = els.iter().position(|e| {
                !e.exiting && e.role == role && e.key.as_deref().or(e.label.as_deref()).unwrap_or(&e.path) == key
            });
            (els, i)
        };
        let commits = rt.stats.commits;
        rt.pointer_move(x, y);
        rt.frame(1.0 / 60.0);
        rt.frame(1.0 / 60.0);
        let (els, i) = find(&rt);
        let Some(i) = i else { continue };
        let hover = lit(&els, i, |e| e.hover);
        let pointer = rt.cursor() == Cursor::Pointer;
        let commits = rt.stats.commits - commits;
        rt.pointer_down(x, y);
        rt.frame(1.0 / 60.0);
        rt.frame(1.0 / 60.0);
        let (els, i) = find(&rt);
        let press = i.is_some_and(|i| lit(&els, i, |e| e.press));
        // Let go far from it, so the press is cancelled and the page stays as it was.
        rt.pointer_move(size.0 - 2.0, size.1 - 2.0);
        rt.pointer_up(size.0 - 2.0, size.1 - 2.0);
        rt.pointer_leave();
        for _ in 0..12 {
            rt.frame(1.0 / 60.0);
        }
        out.push(Probe { key, role, hover, pointer, press, commits });
    }
    out
}

/// The report behind the audit: every scene, every pressable, what it lacked.
#[test]
#[ignore = "report: cargo test -p dah-desktop feel_report -- --ignored --nocapture"]
fn feel_report() {
    let _globals = crate::ui::test_globals();
    let mut lines = Vec::new();
    for name in SCENES {
        let probes = probe(name, (1280.0, 800.0));
        let n = probes.len();
        let no = |f: fn(&Probe) -> bool| probes.iter().filter(|p| !f(p)).map(|p| p.key.clone()).collect::<Vec<_>>();
        let (h, c, p) = (no(|p| p.hover), no(|p| p.pointer), no(|p| p.press));
        let commits: u64 = probes.iter().map(|p| p.commits).sum();
        lines.push(format!(
            "{name}: {n} pressables, no hover {}, no hand {}, no press {}, hover commits {commits}\n  no hover: {:?}\n  no hand: {:?}\n  no press: {:?}",
            h.len(), c.len(), p.len(), h, c, p
        ));
    }
    let report = lines.join("\n");
    eprintln!("{report}");
    if let Ok(dir) = std::env::var("FEEL_REPORT") {
        let _ = std::fs::write(dir, &report);
    }
}

/// Roles of a pick among several: the current one may stay quiet under the pointer (it is
/// already lit), every other pressable must light.
const PICKS: &[&str] = &["tab", "radio", "option"];

/// The pages the owner named, through the shared helpers: every pressable on them lights under
/// the pointer without a commit, shows the hand and darkens while held. A new row or card that
/// hand-rolls its look without `Ui::pressable` (or a helper built on it) fails here.
#[test]
fn every_pressable_answers_the_pointer_without_a_rebuild() {
    let _globals = crate::ui::test_globals();
    let mut wrong = Vec::new();
    for name in ["performance-detail", "demo-installed", "browse-card-stress", "stats-profile", "servers", "settings-general", "crosshair", "profiles"] {
        let probes = probe(name, (1280.0, 800.0));
        assert!(probes.len() >= 10, "{name}: only {} pressables found", probes.len());
        for p in probes {
            let mut lacks = Vec::new();
            if !p.hover && !PICKS.contains(&p.role) {
                lacks.push("hover");
            }
            if !p.pointer {
                lacks.push("hand cursor");
            }
            if !p.press {
                lacks.push("pressed state");
            }
            if p.commits > 0 {
                lacks.push("paint-only hover (it committed)");
            }
            if !lacks.is_empty() {
                wrong.push(format!("{name} {} ({}): no {}", p.key, p.role, lacks.join(", no ")));
            }
        }
    }
    assert!(wrong.is_empty(), "pressables that do not answer the pointer:\n{}", wrong.join("\n"));
}
