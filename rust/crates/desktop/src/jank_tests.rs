//! Guards against jank: the real view, on real scenes, driven headless on Rune's runtime.
//!
//! - Hover must not re-run the whole view. Every commit rebuilds the window, so a card that
//!   writes hover into `State` makes moving the pointer over a grid cost one full rebuild per
//!   card crossed. Hover-only controls fade in with `hover_group` and `group_opacity` instead.
//! - Hover must not move or resize anything.
//! - A page at rest must stop asking for frames.
//! - Each core scene stays under a layout node budget, so a page can't quietly double in cost.

use rune::{Env, Runtime};

use crate::app::{self, State};

type Scene = fn(&mut State);

const BROWSE_FIXTURE: &str = include_str!("../fixtures/browse/subfeed.json");

fn scene(name: &str) -> Scene {
    app::scenes()
        .iter()
        .chain(crate::bench_scenes::SCENES.iter())
        .find(|(n, _)| *n == name)
        .map(|(_, f)| *f)
        .unwrap_or_else(|| panic!("no scene {name}"))
}

fn runtime(name: &str, size: (f32, f32)) -> Runtime<State> {
    let mut s = crate::data::init_state();
    // The player's own Reduce motion setting must not decide what the motion guards see.
    s.prefs.reduce_motion = false;
    if name.starts_with("browse") {
        // Headless scenes read the stored subfeed; a test is not headless, so load it here.
        crate::data::browse_from_body(&mut s, BROWSE_FIXTURE);
        if let Some(page) = s.browse.page.as_mut() {
            page.complete = true;
        }
    }
    scene(name)(&mut s);
    let mut rt = Runtime::new(s, app::view, size, Env::new(true, 1.0));
    // Count real commits only: debug builds otherwise re-run the view after a live-only
    // event to check it, and that run counts as a commit.
    rt.check_live_only(false);
    settle(&mut rt);
    rt
}

/// Frames until nothing moves (at most four seconds at 60 Hz).
fn settle(rt: &mut Runtime<State>) -> usize {
    for n in 0..240 {
        if !rt.frame(1.0 / 60.0) && n > 2 {
            return n;
        }
    }
    240
}

/// Rects of every keyed element, by key.
fn rects(rt: &Runtime<State>) -> Vec<(String, [i32; 4])> {
    let mut out: Vec<(String, [i32; 4])> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| {
            let r = e.rect.map(|v| (v * 2.0).round() as i32);
            e.key.map(|k| (k, r))
        })
        .collect();
    out.sort();
    out
}

/// Centres of the elements whose key starts with `prefix`.
/// Only those inside the window, where the pointer can reach them.
fn centres(rt: &Runtime<State>, size: (f32, f32), prefix: &str, skip: &[&str]) -> Vec<(f32, f32)> {
    rt.elements()
        .into_iter()
        .filter(|e| {
            e.key.as_deref().is_some_and(|k| {
                k.starts_with(prefix) && !skip.iter().any(|s| k.starts_with(s))
            })
        })
        .map(|e| (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0))
        .filter(|(x, y)| *x > 0.0 && *y > 0.0 && *x < size.0 && *y < size.1)
        .collect()
}

/// Moves the pointer over each point in turn, a few frames on each, and returns how many
/// commits that took.
fn sweep(rt: &mut Runtime<State>, points: &[(f32, f32)]) -> u64 {
    let before = rt.stats.commits;
    for &(x, y) in points {
        rt.pointer_move(x, y);
        for _ in 0..4 {
            rt.frame(1.0 / 60.0);
        }
    }
    rt.pointer_leave();
    settle(rt);
    rt.stats.commits - before
}

fn hover_check(name: &str, size: (f32, f32), prefix: &str, skip: &[&str]) {
    let mut rt = runtime(name, size);
    let points = centres(&rt, size, prefix, skip);
    assert!(points.len() >= 3, "{name}: expected cards under {prefix}, found {}", points.len());
    let before = rects(&rt);
    // Rest on each card (under the 0.5 s tooltip delay: a tooltip may commit), then check
    // nothing moved while the pointer was there.
    let mut moved = Vec::new();
    let commits_before = rt.stats.commits;
    for &(x, y) in &points {
        rt.pointer_move(x, y);
        for _ in 0..20 {
            rt.frame(1.0 / 60.0);
        }
        let now = rects(&rt);
        if now != before {
            let diff: Vec<_> = now
                .iter()
                .filter(|item| !before.contains(item))
                .take(4)
                .map(|(k, r)| format!("{k} {r:?}"))
                .collect();
            moved.push(format!("hover at ({x:.0}, {y:.0}) moved: {}", diff.join(", ")));
        }
    }
    let commits = rt.stats.commits - commits_before;
    assert!(moved.is_empty(), "{name}: hover changed layout:\n{}", moved.join("\n"));
    assert_eq!(
        commits, 0,
        "{name}: hovering {} cards re-ran the whole view {commits} times; paint hover with \
         hover_group/group_opacity instead of keeping it in State",
        points.len()
    );
    // A hover handler that skips the commit (`Tx::live_only`) must leave nothing stale: debug
    // builds re-run the view to compare, and list what differed.
    let mut checked = runtime(name, size);
    checked.check_live_only(true);
    sweep(&mut checked, &points);
    let stale = checked.live_only_warnings();
    assert!(stale.is_empty(), "{name}: a live-only hover left the view stale:\n{}", stale.join("\n"));
}

#[test]
fn hovering_installed_cards_neither_commits_nor_moves() {
    let _globals = crate::ui::test_globals();
    hover_check("demo-installed", (1280.0, 800.0), "addon-", &[]);
}


#[test]
fn hovering_browse_cards_neither_commits_nor_moves() {
    let _globals = crate::ui::test_globals();
    // Tall enough that the grid under the shelves is in the window.
    hover_check("browse-card-stress", (1280.0, 2000.0), "browse-card-", &["browse-card-actions", "browse-card-stat"]);
}

/// Pages at rest draw nothing: no spinner, pulse or timer keeps them awake.
#[test]
fn core_scenes_come_to_rest() {
    let _globals = crate::ui::test_globals();
    // The glass sidebar last: its scene preview is per thread.
    for name in ["demo-installed", "installed-list", "browse-card-stress", "locker", "stats", "sidebar-running", "performance", "glass-sidebar"] {
        let mut rt = runtime(name, (1280.0, 800.0));
        let mut awake = 0;
        for _ in 0..120 {
            if rt.frame(1.0 / 60.0) {
                awake += 1;
            }
        }
        assert!(awake == 0, "{name}: {awake} of 120 frames at rest still animated");
    }
}

/// Layout nodes per scene at 1280x800. A budget, not a target: raise one only with a reason.
#[test]
fn core_scenes_stay_inside_their_node_budget() {
    let _globals = crate::ui::test_globals();
    let budgets: &[(&str, usize)] = &[
        ("demo-installed", 480),
        // 96 mods. Before rows were virtual it built every card: 2685 and 2106 nodes.
        ("installed-stress", 2000),
        ("installed-list-stress", 1700),
        ("browse-card-stress", 700),
        ("locker", 400),
        ("stats", 400),
        ("performance", 600),
    ];
    let mut over = Vec::new();
    for &(name, budget) in budgets {
        let rt = runtime(name, (1280.0, 800.0));
        let nodes = rt.stats.layout_nodes;
        eprintln!("jank: {name} {nodes} layout nodes (budget {budget})");
        if nodes > budget {
            over.push(format!("{name}: {nodes} layout nodes, budget {budget}"));
        }
    }
    assert!(over.is_empty(), "{}", over.join("\n"));
}

/// The update banner arrives over every page and goes from found, to downloading, to ready
/// within a minute of launch. It must keep one height through those, or the page jumps twice.
#[test]
fn update_banner_keeps_one_height_through_its_states() {
    let _globals = crate::ui::test_globals();
    let mut heights = Vec::new();
    for state in ["available", "downloading", "ready"] {
        let mut s = crate::data::init_state();
        scene("demo-installed")(&mut s);
        crate::updater::stage_fixture(&mut s, state);
        s.shell.w4.update_hidden = false;
        let mut rt = Runtime::new(s, app::view, (1280.0, 800.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        settle(&mut rt);
        let height = rects(&rt)
            .into_iter()
            .find(|(key, _)| key == "update-banner")
            .map(|(_, r)| r[3] as f32 / 2.0);
        assert!(height.is_some(), "no update banner in the {state} state");
        heights.push((state, height.unwrap_or(0.0)));
    }
    assert!(
        heights.windows(2).all(|w| (w[0].1 - w[1].1).abs() < 0.5),
        "the update banner changes height: {heights:?}"
    );
}

/// Targets of every keyed element, by key.
fn targets(rt: &Runtime<State>) -> Vec<(String, [i32; 4])> {
    let mut out: Vec<(String, [i32; 4])> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.key.map(|k| (k, e.target.map(|v| (v * 2.0).round() as i32))))
        .collect();
    out.sort();
    out
}

/// The first frame is laid out at the window's real size. A page that learns its width from a
/// layout handler gets it a frame late, so its grid is built for the launch width first and
/// jumps on frame two, on every open and every resize.
#[test]
fn first_frame_is_laid_out_at_the_real_width() {
    let _globals = crate::ui::test_globals();
    let wrong = same_language(first_frame_moves);
    assert!(wrong.is_empty(), "laid out again after the first frame:\n{}", wrong.join("\n"));
}

/// Runs `check` until no other test switched the interface language while it ran: tests run
/// in parallel and the language is process-wide, so a switch mid-run moves text for reasons
/// that have nothing to do with the check.
fn same_language(check: impl Fn() -> Vec<String>) -> Vec<String> {
    let mut found = Vec::new();
    for _ in 0..4 {
        let before = crate::screens::settings::i18n::current();
        found = check();
        if crate::screens::settings::i18n::current() == before {
            break;
        }
    }
    found
}

fn first_frame_moves() -> Vec<String> {
    let mut wrong = Vec::new();
    for name in ["browse-card-stress", "locker", "demo-installed", "stats"] {
        for size in [(1040.0, 680.0), (1600.0, 900.0)] {
            let mut s = crate::data::init_state();
            if name.starts_with("browse") {
                crate::data::browse_from_body(&mut s, BROWSE_FIXTURE);
                if let Some(page) = s.browse.page.as_mut() {
                    page.complete = true;
                }
            }
            scene(name)(&mut s);
            let mut rt = Runtime::new(s, app::view, size, Env::new(true, 1.0));
            rt.check_live_only(false);
            rt.frame(0.0);
            let first = targets(&rt);
            settle(&mut rt);
            let last = targets(&rt);
            let moved: Vec<String> = last
                .iter()
                .filter(|item| first.iter().any(|f| f.0 == item.0) && !first.contains(item))
                .take(3)
                .map(|(k, r)| format!("{k} -> {r:?}"))
                .collect();
            if !moved.is_empty() {
                wrong.push(format!("{name} at {size:?}: {}", moved.join(", ")));
            }
        }
    }
    wrong
}

/// Dragging the window narrower than a column break must not scroll the page. The grid's
/// virtual rows were keyed by their column count too, so every key changed at the break, and
/// the page at its top jumped about 400 pt down.
#[test]
fn resizing_across_a_column_break_keeps_the_page_where_it_is() {
    let _globals = crate::ui::test_globals();
    let mut rt = runtime("browse-card-stress", (1360.0, 680.0));
    let scrolled = |rt: &Runtime<State>| {
        rt.elements().into_iter().find(|e| e.key.as_deref() == Some("browse-page")).map(|e| e.scrolled[1])
    };
    assert_eq!(scrolled(&rt), Some(0.0));
    for width in (1040..=1360).rev().step_by(16) {
        rt.set_viewport((width as f32, 680.0), 1.0);
        rt.frame(1.0 / 60.0);
        let at = scrolled(&rt).unwrap_or(0.0);
        assert!(at.abs() < 0.5, "at {width} pt wide the page scrolled {at} pt by itself");
    }
}


/// Installed builds the rows near the window only (and about two windows either side), so past
/// that a larger library costs the same to build. Before rows were virtual, every card was
/// built: 2685 layout nodes at 96 mods, about 8000 at 300.
#[test]
fn installed_cost_does_not_grow_with_the_library() {
    let _globals = crate::ui::test_globals();
    let nodes = |mods: u16| {
        let mut s = crate::data::init_state();
        crate::bench_scenes::installed_stress_of(&mut s, mods);
        let mut rt = Runtime::new(s, app::view, (1280.0, 800.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        settle(&mut rt);
        rt.stats.layout_nodes
    };
    let (small, large) = (nodes(300), nodes(600));
    eprintln!("jank: installed at 300 mods {small} nodes, at 600 mods {large}");
    assert!(small < 3000, "300 mods built {small} layout nodes");
    assert!(large < small + small / 10, "600 mods built {large} layout nodes against {small} for 300");
}

// --- Motion guards (`motion.rs`, `.scratch/polish-climb/design/motion.md` section 7) ---------

/// One scripted input: press the element with this key, or press Escape.
#[derive(Clone, Copy)]
enum Step {
    Press(&'static str),
    Escape,
    Right,
}

/// Scene, steps before the measured one, the measured step, and the window height.
const MOTION_CASES: &[(&str, &[Step], Step, f32)] = &[
    ("demo-installed", &[], Step::Press("installed-more-03"), 800.0),
    ("demo-installed", &[], Step::Press("nav-settings"), 800.0),
    ("demo-installed", &[Step::Press("installed-more-03")], Step::Escape, 800.0),
    ("settings-general", &[], Step::Press("settings-confirm-launch-switch"), 1400.0),
    ("demo-installed", &[Step::Press("nav-settings")], Step::Escape, 800.0),
    ("servers-detail", &[], Step::Press("server-panel-close"), 800.0),
    ("crosshair", &[], Step::Press("crosshair-groups-1"), 1400.0),
    ("browse-view-menu", &[], Step::Press("menu-size-large"), 800.0),
    ("demo-installed", &[], Step::Press("nav-browse"), 800.0),
    ("stats-profile", &[], Step::Press("stats-tab-heroes"), 800.0),
    // A dialog grows in (`motion::lift`, a small overshoot).
    ("demo-installed", &[], Step::Press("statusbar-shortcuts"), 800.0),
];

/// Picks in strips of uneven parts and the Settings section list: scene, the press, the thumb,
/// the height.
const SELECTION_CASES: &[(&str, Step, &str, f32)] = &[
    ("browse", Step::Press("browse-tab-sounds"), "browse-sections-thumb", 800.0),
    ("demo-installed", Step::Press("installed-show-Enabled"), "installed-show-thumb", 800.0),
    ("servers", Step::Press("servers-tab-maps"), "servers-tabs-thumb", 800.0),
    ("settings-general", Step::Press("settings-tab-appearance"), "settings-nav-thumb", 1400.0),
    // The sidebar's selection is one block that slides to the pressed page.
    ("demo-installed", Step::Press("nav-browse"), "nav-thumb", 800.0),
];

/// A pick in a segmented control or tab strip: the thumb glides, every part of the strip and
/// everything else in page flow is drawn where it is laid out on every frame, the window comes
/// to rest, and under reduced motion (system or Settings) the thumb lands in one step.
#[test]
fn selection_thumbs_glide_and_nothing_in_flow_moves() {
    let _globals = crate::ui::test_globals();
    let mut wrong = Vec::new();
    for &(scene_name, step, thumb, height) in SELECTION_CASES {
        let name = case_name(scene_name, step);
        let frames = run_case(scene_name, &[], step, height, Reduced::No);
        if let Some((n, f)) = frames.iter().enumerate().find(|(_, f)| !f.off.is_empty()) {
            wrong.push(format!("{name} frame {n}: {}", f.off.join("; ")));
        }
        if frames.last().is_some_and(|f| f.asked) {
            wrong.push(format!("{name}: still drawing 48 frames later"));
        }
        for reduced in [Reduced::System, Reduced::Setting] {
            let frames = run_case(scene_name, &[], step, height, reduced);
            if let Some((n, f)) = frames.iter().enumerate().skip(1).find(|(_, f)| f.visible.iter().any(|v| v.contains(thumb))) {
                wrong.push(format!("{name}: reduced, the thumb still moves at frame {n}: {}", f.visible.join("; ")));
            }
        }
    }
    assert!(wrong.is_empty(), "selection motion is wrong:\n{}", wrong.join("\n"));
}

/// Keys whose element, and everything under it, may travel or fade: overlays and the parts
/// that slide inside a fixed box. Anything else is in page flow and must land at once.
const MOVERS: &[&str] = &[
    "-menu", "-popover", "-drawer", "-bar", "toast", "-thumb", "-underline", "-modal", "-scrim",
    "toggle-knob", "-indicator", "settings-layer", "-page-", "-layer",
];

fn mover(path: &str) -> bool {
    path.split('/').any(|seg| MOVERS.iter().any(|m| seg.contains(m)))
}

fn centre_of(rt: &Runtime<State>, key: &str) -> Option<(f32, f32)> {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .find(|e| e.key.as_deref() == Some(key))
        .map(|e| (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0))
}

fn apply(rt: &mut Runtime<State>, step: Step, what: &str) {
    match step {
        Step::Escape => rt.key(rune::KeyEvent { key: rune::Key::Escape, mods: Default::default() }),
        Step::Right => rt.key(rune::KeyEvent { key: rune::Key::Right, mods: Default::default() }),
        Step::Press(key) => {
            let (x, y) = centre_of(rt, key).unwrap_or_else(|| panic!("{what}: no {key} to press"));
            rt.pointer_move(x, y);
            rt.frame(1.0 / 60.0);
            rt.pointer_down(x, y);
            rt.frame(1.0 / 60.0);
            rt.pointer_up(x, y);
        }
    }
}

fn case_name(scene: &str, step: Step) -> String {
    match step {
        Step::Press(k) => format!("{scene}: press {k}"),
        Step::Escape => format!("{scene}: Escape"),
        Step::Right => format!("{scene}: Right"),
    }
}

/// One frame after an input: whether anything visibly moved or faded since the frame before
/// (half a point, or 0.4 percent opacity), whether the window asked for another frame, and the
/// in-flow elements drawn away from where they are laid out.
struct Seen {
    visible: Vec<String>,
    asked: bool,
    off: Vec<String>,
}

/// How motion is reduced in a case: not, by the system, or by Settings > Appearance.
#[derive(Clone, Copy, PartialEq)]
enum Reduced {
    No,
    System,
    Setting,
}

fn run_case(scene_name: &str, before: &[Step], step: Step, height: f32, reduced: Reduced) -> Vec<Seen> {
    let mut rt = runtime(scene_name, (1280.0, height));
    match reduced {
        Reduced::No => {}
        Reduced::System => rt.set_system_reduced_motion(true),
        Reduced::Setting => rt.update(|s, _| s.prefs.reduce_motion = true),
    }
    settle(&mut rt);
    for &b in before {
        apply(&mut rt, b, scene_name);
        settle(&mut rt);
    }
    let name = case_name(scene_name, step);
    let commits = rt.stats.commits;
    apply(&mut rt, step, &name);
    let pressed = match step {
        Step::Press(key) => Some(key),
        _ => None,
    };
    let look = |rt: &Runtime<State>| -> std::collections::HashMap<String, ([f32; 4], f32)> {
        rt.elements().into_iter().map(|e| (format!("{}{}", e.path, if e.exiting { "~" } else { "" }), (e.rect, e.opacity))).collect()
    };
    let mut last = look(&rt);
    let mut out = Vec::new();
    for _ in 0..48 {
        let asked = rt.frame(1.0 / 60.0);
        let now = look(&rt);
        let visible: Vec<String> = now
            .iter()
            .filter(|(path, (rect, opacity))| match last.get(*path) {
                Some((r, o)) => (opacity - o).abs() > 0.004 || rect.iter().zip(r).any(|(a, b)| (a - b).abs() > 0.5),
                // Mounted since the last frame: visible unless it is already whole or gone.
                None => *opacity > 0.004 && *opacity < 0.996,
            })
            .take(3)
            .map(|(path, (rect, opacity))| format!("{path} {rect:?} {opacity:.3}"))
            .collect();
        let elements = rt.elements();
        // The pressed block's own sink (`motion::sinks`) releasing: it and what it holds are
        // drawn scaled about its centre, by at most a few percent. Paint only, so allowed.
        let sink = pressed.and_then(|key| {
            let e = elements.iter().find(|e| !e.exiting && e.key.as_deref() == Some(key))?;
            let scale = e.rect[2] / e.target[2].max(0.001);
            let centre = (e.target[0] + e.target[2] / 2.0, e.target[1] + e.target[3] / 2.0);
            ((0.95..=1.0).contains(&scale)).then(|| (format!("/{key}"), scale, centre))
        });
        let sinking = |e: &rune::ElementInfo| {
            sink.as_ref().is_some_and(|(seg, scale, (cx, cy))| {
                (e.path.contains(&format!("{seg}/")) || e.path.ends_with(seg.as_str())) && {
                    let want = [
                        cx + (e.target[0] - cx) * scale,
                        cy + (e.target[1] - cy) * scale,
                        e.target[2] * scale,
                        e.target[3] * scale,
                    ];
                    e.rect.iter().zip(want.iter()).all(|(a, b)| (a - b).abs() <= 0.5)
                }
            })
        };
        let off: Vec<String> = elements
            .into_iter()
            .filter(|e| !e.exiting && !mover(&e.path) && e.rect[2] > 0.0)
            .filter(|e| e.rect.iter().zip(e.target.iter()).any(|(a, b)| (a - b).abs() > 0.5))
            .filter(|e| !sinking(e))
            .take(3)
            .map(|e| format!("{} drawn {:?} placed {:?}", e.path, e.rect, e.target))
            .collect();
        out.push(Seen { visible, asked, off });
        last = now;
    }
    assert!(rt.stats.commits > commits, "{name}: the input did nothing");
    out
}

/// Every scripted input comes to rest: nothing visibly moves or fades 20 frames (333 ms) after
/// it, at 60 Hz (the longest token is 180 ms), and the window stops drawing within 40 frames.
/// Rune rests a spring when it is within a hair of its target, about 2.5 times its visual
/// duration, and the press fill releases on Rune's own 0.25 s spring, so the last frames
/// before rest change nothing a player can see.
#[test]
fn motion_settles_fast() {
    let _globals = crate::ui::test_globals();
    let mut slow = Vec::new();
    for &(scene_name, before, step, height) in MOTION_CASES {
        let frames = run_case(scene_name, before, step, height, Reduced::No);
        let still = frames.iter().rposition(|f| !f.visible.is_empty()).map_or(0, |i| i + 1);
        let rests = frames.iter().rposition(|f| f.asked).map_or(0, |i| i + 1);
        let name = case_name(scene_name, step);
        eprintln!("motion: {name}: still after {still} frames, rests after {rests}");
        if still > 20 || rests > 40 {
            let late = frames.get(still.saturating_sub(1)).map(|f| f.visible.join("; ")).unwrap_or_default();
            slow.push(format!("{name}: still after {still}, rests after {rests} frames ({late})"));
        }
    }
    assert!(slow.is_empty(), "motion did not come to rest:\n{}", slow.join("\n"));
}

/// While an input's motion runs, everything in page flow is drawn where it is laid out: only
/// overlays and the parts that slide inside a fixed box move. An eased container fails here.
#[test]
fn motion_moves_nothing_in_flow() {
    let _globals = crate::ui::test_globals();
    let mut moved = Vec::new();
    for &(scene_name, before, step, height) in MOTION_CASES {
        let frames = run_case(scene_name, before, step, height, Reduced::No);
        if let Some((n, f)) = frames.iter().enumerate().find(|(_, f)| !f.off.is_empty()) {
            moved.push(format!("{} frame {n}: {}", case_name(scene_name, step), f.off.join("; ")));
        }
    }
    assert!(moved.is_empty(), "in-flow content eased:\n{}", moved.join("\n"));
}

/// Under reduced motion, from the system or from Settings > Appearance > Reduce motion, every
/// input lands at once: whatever changes, changes in one step (the
/// commit's frame, or the next for hover reveals that follow it), and nothing travels or fades
/// after that.
#[test]
fn reduced_motion_is_instant() {
    let _globals = crate::ui::test_globals();
    let mut slow = Vec::new();
    for (&(scene_name, before, step, height), reduced) in MOTION_CASES.iter().flat_map(|c| [(c, Reduced::System), (c, Reduced::Setting)]) {
        let frames = run_case(scene_name, before, step, height, reduced);
        if let Some((n, f)) = frames.iter().enumerate().skip(2).find(|(_, f)| !f.visible.is_empty()) {
            slow.push(format!("{}: still moving at frame {n}: {}", case_name(scene_name, step), f.visible.join("; ")));
        }
        if let Some((n, f)) = frames.iter().enumerate().find(|(_, f)| !f.off.is_empty()) {
            slow.push(format!("{} frame {n}: {}", case_name(scene_name, step), f.off.join("; ")));
        }
    }
    assert!(slow.is_empty(), "reduced motion still animates:\n{}", slow.join("\n"));
}

/// Hover across the sidebar, a page toolbar, a settings page and an open menu: paint only, no
/// commit, and the window rests within 12 frames (200 ms) of the pointer leaving.
#[test]
fn hover_never_commits() {
    let _globals = crate::ui::test_globals();
    let cases: &[(&str, &str, f32)] = &[
        ("demo-installed", "nav-", 800.0),
        ("demo-installed", "-toolbar", 800.0),
        ("settings-general", "settings-", 1400.0),
        ("installed-menu", "menu-", 800.0),
        // Last: the glass preview is per thread.
        ("glass-sidebar", "nav-", 800.0),
    ];
    let mut wrong = Vec::new();
    for &(name, part, height) in cases {
        let size = (1280.0, height);
        let mut rt = runtime(name, size);
        let points: Vec<(f32, f32)> = rt
            .elements()
            .into_iter()
            .filter(|e| !e.exiting && e.key.as_deref().is_some_and(|k| k.contains(part)))
            .flat_map(|e| {
                // Its centre and a point near each end, so a toolbar's controls are crossed.
                let y = e.rect[1] + e.rect[3] / 2.0;
                [0.1, 0.5, 0.9].map(|f| (e.rect[0] + e.rect[2] * f, y))
            })
            .filter(|(x, y)| *x > 0.0 && *y > 0.0 && *x < size.0 && *y < size.1)
            .take(60)
            .collect();
        if points.len() < 3 {
            wrong.push(format!("{name}: only {} points under {part}", points.len()));
            continue;
        }
        let before = rt.stats.commits;
        for &(x, y) in &points {
            rt.pointer_move(x, y);
            for _ in 0..3 {
                rt.frame(1.0 / 60.0);
            }
        }
        rt.pointer_leave();
        let mut rest = 0;
        for n in 1..=60 {
            if !rt.frame(1.0 / 60.0) {
                rest = n;
                break;
            }
        }
        let commits = rt.stats.commits - before;
        eprintln!("motion: hover {name} {part}: {} points, {commits} commits, rests after {rest} frames", points.len());
        if commits > 0 || rest == 0 || rest > 12 {
            wrong.push(format!("{name} {part}: {commits} commits, rests after {rest} frames"));
        }
    }
    assert!(wrong.is_empty(), "hover is not paint only:\n{}", wrong.join("\n"));
}

/// The motion is there: a menu, the settings sheet and the selection thumbs visibly move or
/// fade over at least three frames after their input (a guard against tokens that collapse
/// to nothing), and land within 20.
#[test]
fn overlays_and_selections_move() {
    let _globals = crate::ui::test_globals();
    let cases: &[(&str, &[Step], Step, &str, f32)] = &[
        ("demo-installed", &[], Step::Press("installed-more-03"), "installed-menu", 800.0),
        ("demo-installed", &[], Step::Press("nav-settings"), "settings-panel", 800.0),
        ("crosshair", &[], Step::Press("crosshair-groups-1"), "crosshair-groups-thumb", 1400.0),
        ("browse-view-menu", &[], Step::Press("menu-size-large"), "menu-seg-Cards-thumb", 800.0),
        ("demo-installed", &[], Step::Press("nav-browse"), "page-browse", 800.0),
        // The Stats tab underline flies to the pressed tab on `base`; the tabs stay put.
        ("stats-profile", &[], Step::Press("stats-tab-heroes"), "stats-tabs-thumb", 800.0),
        // The selection box glides between parts of uneven width:
        // Browse's sections, Installed's scope, the Servers tabs and the Settings sections.
        ("browse", &[], Step::Press("browse-tab-sounds"), "browse-sections-thumb", 800.0),
        ("demo-installed", &[], Step::Press("installed-show-Enabled"), "installed-show-thumb", 800.0),
        ("servers", &[], Step::Press("servers-tab-maps"), "servers-tabs-thumb", 800.0),
        ("settings-general", &[], Step::Press("settings-tab-appearance"), "settings-nav-thumb", 1400.0),
        ("demo-installed", &[], Step::Press("nav-browse"), "nav-thumb", 800.0),
        ("demo-installed", &[], Step::Press("statusbar-shortcuts"), "shell-modal-panel", 800.0),
        // A key step on a slider moves its knob on `fast` (a drag lands it under the hand).
        ("crosshair", &[Step::Press("crosshair-groups-1"), Step::Press("slider-DotSize")], Step::Right, "slider-DotSize/#2", 1400.0),
    ];
    let mut wrong = Vec::new();
    for &(scene_name, before, step, key, height) in cases {
        let mut rt = runtime(scene_name, (1280.0, height));
        for &b in before {
            apply(&mut rt, b, scene_name);
            settle(&mut rt);
        }
        let name = case_name(scene_name, step);
        apply(&mut rt, step, &name);
        let pose = |rt: &Runtime<State>| {
            rt.elements()
                .into_iter()
                .find(|e| !e.exiting && (e.path.ends_with(key) || e.key.as_deref().is_some_and(|k| k.ends_with(key))))
                .map(|e| (e.rect, e.opacity))
        };
        let mut last = pose(&rt);
        let mut moving = Vec::new();
        for n in 0..40 {
            rt.frame(1.0 / 60.0);
            let now = pose(&rt);
            if let (Some((r0, o0)), Some((r1, o1))) = (last, now)
                && ((o1 - o0).abs() > 0.004 || r0.iter().zip(r1).any(|(a, b)| (a - b).abs() > 0.1))
            {
                moving.push(n);
            }
            last = now;
        }
        eprintln!("motion: {name}: {key} moved on frames {moving:?}");
        if moving.len() < 3 || moving.last().is_some_and(|&n| n >= 20) {
            wrong.push(format!("{name}: {key} moved on frames {moving:?}"));
        }
    }
    assert!(wrong.is_empty(), "expected motion is missing or long:\n{}", wrong.join("\n"));
}

/// A pressed block sinks while the press is held (`motion::sinks`): it is drawn at 97 percent
/// about its centre while everything else stays where it is, and the window rests within 40
/// frames of the release. Under reduced motion, from the system or Settings, it keeps its size.
#[test]
fn pressed_blocks_sink_unless_motion_is_reduced() {
    let _globals = crate::ui::test_globals();
    let key = "launch-vanilla";
    for reduced in [Reduced::No, Reduced::System, Reduced::Setting] {
        let mut rt = runtime("demo-installed", (1280.0, 800.0));
        match reduced {
            Reduced::No => {}
            Reduced::System => rt.set_system_reduced_motion(true),
            Reduced::Setting => rt.update(|s, _| s.prefs.reduce_motion = true),
        }
        settle(&mut rt);
        let (x, y) = centre_of(&rt, key).expect("the vanilla launch button");
        rt.pointer_move(x, y);
        settle(&mut rt);
        let others = |rt: &Runtime<State>| -> Vec<(String, [i32; 4])> { rects(rt).into_iter().filter(|(k, _)| k != key).collect() };
        let width = |rt: &Runtime<State>| rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key)).map_or(0.0, |e| e.rect[2]);
        let (before, full) = (others(&rt), width(&rt));
        rt.pointer_down(x, y);
        let mut least = full;
        for _ in 0..12 {
            rt.frame(1.0 / 60.0);
            assert_eq!(others(&rt), before, "a held press moved something else");
            least = least.min(width(&rt));
        }
        let sank = 1.0 - least / full;
        match reduced {
            Reduced::No => assert!(sank > 0.02, "the pressed block did not sink ({sank:.3})"),
            _ => assert!(sank < 0.001, "reduced motion, the pressed block still sank ({sank:.3})"),
        }
        // Leave before letting go, so the press is cancelled and nothing launches.
        rt.pointer_leave();
        let rest = (1..=60).find(|_| !rt.frame(1.0 / 60.0)).unwrap_or(60);
        assert!(rest <= 40, "the released block was still drawing after {rest} frames");
    }
}

/// A menu opened by a button grows out of the edge that faces its anchor (`motion::pop`): while
/// it comes in, its top edge stays within the 4 point rise of where it lands and it is drawn
/// smaller than its box, so it unfolds from the button rather than from its own centre.
#[test]
fn menus_grow_from_their_anchor_edge() {
    let _globals = crate::ui::test_globals();
    let mut rt = runtime("demo-installed", (1280.0, 800.0));
    apply(&mut rt, Step::Press("installed-more-03"), "more");
    let rect = |rt: &Runtime<State>| rt.elements().into_iter().find(|e| !e.exiting && e.key.as_deref() == Some("installed-menu")).map(|e| e.rect);
    let mut frames = Vec::new();
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
        frames.extend(rect(&rt));
    }
    let last = *frames.last().expect("the menu opened");
    let first = frames[0];
    assert!(first[3] < last[3] - 0.5, "the menu did not grow: {first:?} to {last:?}");
    for f in &frames {
        assert!((f[1] - last[1]).abs() <= crate::motion::RISE + 1.0, "the menu's top left its anchor: {f:?} lands {last:?}");
    }
}

/// A sidebar press leaves one page mounted: the frame after it, nothing of the old page is
/// drawn, not even fading out, while the new page fades in. A shelf's old page fades out in
/// place under the new one, which paints last.
#[test]
fn page_switch_leaves_one_page() {
    let _globals = crate::ui::test_globals();
    let mut rt = runtime("demo-installed", (1280.0, 800.0));
    apply(&mut rt, Step::Press("nav-browse"), "nav-browse");
    rt.frame(1.0 / 60.0);
    let old: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| e.path.split('/').any(|seg| seg == "page-installed"))
        .take(3)
        .map(|e| e.path)
        .collect();
    assert!(old.is_empty(), "the old page is still drawn after the switch: {old:?}");
    let new = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("page-browse")).map(|e| e.opacity);
    assert!(new.is_some_and(|o| o > 0.0 && o < 1.0), "the new page should be fading in, at {new:?}");

}

/// A row page comes in 32 points from the side it pages from while fading in, and the old
/// page fades out in place; the row, its header and everything around it stay where they are.
#[test]
fn row_paging_slides_the_page_only() {
    let _globals = crate::ui::test_globals();
    let mut rt = runtime("browse-dashboard", (1280.0, 800.0));
    // The page, its tiles and the row's own arrows (the back arrow appears once off page 1).
    let moving = |k: &str| k.contains("-page-") || k == "top-row-0-prev" || k == "top-row-0-next" || ["top-0-", "top-art-0-", "top-hover-0-", "top-thumb-0-", "top-install-0-", "top-star-0-", "top-show-0-", "top-less-0-"].iter().any(|p| k.starts_with(p));
    let still = |rt: &Runtime<State>| -> Vec<(String, [i32; 4])> { rects(rt).into_iter().filter(|(k, _)| !moving(k)).collect() };
    let before = still(&rt);
    apply(&mut rt, Step::Press("top-row-0-next"), "row next");
    let mut xs = Vec::new();
    let mut both = false;
    for n in 0..40 {
        rt.frame(1.0 / 60.0);
        let pages: Vec<(String, bool, f32)> = rt
            .elements()
            .into_iter()
            .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("top-row-0-page-")))
            .map(|e| (e.key.unwrap_or_default(), e.exiting, e.rect[0]))
            .collect();
        both |= pages.len() == 2;
        if let Some(p) = pages.iter().find(|p| p.0 == "top-row-0-page-1") {
            xs.push(p.2);
        }
        let now = still(&rt);
        let moved: Vec<_> = now.iter().filter(|r| !before.contains(r)).chain(before.iter().filter(|r| !now.contains(r))).take(6).collect();
        assert!(moved.is_empty(), "frame {n}: the landing around the page moved: {moved:?}");
    }
    assert!(both, "the old page should fade out while the new one comes in");
    let first = xs.first().copied().unwrap_or(0.0);
    let last = xs.last().copied().unwrap_or(0.0);
    assert!(first > last + 8.0, "page 2 should come in from the right: x {first} to {last}");
}

/// Motion is written in `motion.rs` only: no other desktop source builds a spring, a tween, a
/// transition or reaches for Rune's motion tokens, so every duration has one home and reduced
/// motion reaches all of it. (The agent's "Working for" pulse is a `Cycle`, which is allowed.)
#[test]
fn motion_literals_live_in_motion_rs() {
    let banned = [
        ["Spring::", "new("].concat(),
        ["Spring::", "from_motion("].concat(),
        ["Curve::", "tween("].concat(),
        ["tok::", "motion::"].concat(),
        ["Transition", "::"].concat(),
    ];
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut stack = vec![root.clone()];
    let mut found = Vec::new();
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("read src") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().is_none_or(|e| e != "rs") || path.ends_with("motion.rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            for (n, line) in text.lines().enumerate() {
                if banned.iter().any(|b| line.contains(b.as_str())) {
                    found.push(format!("{}:{}: {}", path.strip_prefix(&root).unwrap_or(&path).display(), n + 1, line.trim()));
                }
            }
        }
    }
    assert!(found.is_empty(), "motion written outside motion.rs:\n{}", found.join("\n"));
}

/// What one mod toggle costs at 300 mods, timed: the press, its commit and the frame after.
/// A measurement, not a guard (timing on a shared machine is noisy): run it by name with
/// `--ignored --nocapture` and compare medians before and after a change.
#[test]
#[ignore]
fn measure_toggle_cost_at_300_mods() {
    let _globals = crate::ui::test_globals();
    let mut s = crate::data::init_state();
    crate::bench_scenes::installed_stress_of(&mut s, 300);
    let mut rt = Runtime::new(s, app::view, (1280.0, 800.0), Env::new(true, 1.0));
    rt.check_live_only(false);
    settle(&mut rt);
    let key = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.key.as_deref().is_some_and(|k| k.starts_with("toggle-")))
        .find_map(|e| e.key.clone())
        .expect("a toggle");
    let mut times = Vec::new();
    let mut downs = Vec::new();
    let mut commit_counts = Vec::new();
    for _ in 0..30 {
        let (x, y) = centre_of(&rt, &key).expect("toggle on screen");
        rt.pointer_move(x, y);
        settle(&mut rt);
        let commits = rt.stats.commits;
        let start = std::time::Instant::now();
        rt.pointer_down(x, y);
        rt.frame(1.0 / 60.0);
        let pressed = start.elapsed().as_secs_f64() * 1000.0;
        let on_down = rt.stats.commits - commits;
        let enabled_after_down = rt.state.addons.addons.iter().find(|a| format!("toggle-{:02}", a.slot) == key).map(|a| a.enabled);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
        downs.push(pressed);
        commit_counts.push((on_down, rt.stats.commits - commits, enabled_after_down));
        settle(&mut rt);
    }
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    downs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    eprintln!("jank: press frame median {:.2} ms, commits per toggle {:?}", downs[downs.len() / 2], &commit_counts[..3]);
    eprintln!(
        "jank: toggle at 300 mods ({key}): median {:.2} ms, p90 {:.2} ms, {} layout nodes",
        times[times.len() / 2],
        times[times.len() * 9 / 10],
        rt.stats.layout_nodes
    );
}

/// The billboard's interval is two commits: one that starts the bar filling on a single even
/// curve, and one that steps. Between them the app commits nothing: the bar is drawn by the
/// renderer alone, and a pause empties it at once.
#[test]
fn billboard_fills_on_one_curve_and_commits_nothing_between() {
    let _globals = crate::ui::test_globals();
    let mut rt = runtime("browse-dashboard", (1280.0, 800.0));
    // The test runtime runs the view, not `app::poll`, so the poll's step is run by hand.
    rt.update(|s, tx| {
        s.prefs.browse_auto_advance = true;
        s.browse_view.shelves.last_input = Some(std::time::Instant::now());
        crate::screens::browse::top::tick(s, tx);
    });
    assert!(
        rt.state.browse_view.shelves.due.is_some() && rt.state.browse_view.shelves.running,
        "the landing starts the billboard's interval (paused: {:?})",
        crate::screens::browse::top::paused(&rt.state, None)
    );
    let fill = |rt: &Runtime<State>| {
        rt.elements().into_iter().filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("bb-fill-"))).map(|e| e.rect[2]).fold(0.0f32, f32::max)
    };
    // The start commit lands with the first frame; from then on nothing may commit.
    rt.frame(1.0 / 60.0);
    let commits = rt.stats.commits;
    let mut widths = Vec::new();
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
        widths.push(fill(&rt));
    }
    assert_eq!(rt.stats.commits, commits, "a commit while the bar filled");
    // One second in: partly filled, growing every frame by an even amount.
    assert!(widths[59] > widths[5] && widths[59] < 31.0, "the bar should be part way after a second: {widths:?}");
    assert!(widths.windows(2).all(|w| w[1] >= w[0]), "the bar only grows: {widths:?}");
    let steps: Vec<f32> = widths.windows(2).skip(5).map(|w| w[1] - w[0]).collect();
    let (lo, hi) = steps.iter().fold((f32::MAX, f32::MIN), |(lo, hi), s| (lo.min(*s), hi.max(*s)));
    assert!(hi - lo < 0.2, "the bar moves evenly, frame to frame: {lo}..{hi}");
    // A pause empties it in one commit, with no slide back.
    rt.update(|s, tx| {
        s.browse_view.shelves.hovered = true;
        crate::screens::browse::top::tick(s, tx);
    });
    rt.frame(1.0 / 60.0);
    assert_eq!(fill(&rt), 0.0, "a paused bar is empty at once");
    assert!(!rt.state.browse_view.shelves.running && rt.state.browse_view.shelves.due.is_none());
}

/// A press anywhere on a landing tile opens that mod: the hover layer that covers the tile must
/// not swallow it. The billboard's pager and the rows' step buttons keep to their own corners.
#[test]
fn a_landing_tile_opens_its_mod_when_pressed() {
    let _globals = crate::ui::test_globals();
    let mut rt = runtime("browse-dashboard", (1280.0, 800.0));
    settle(&mut rt);
    // As in the real app: the catalog page below does not hold the mods of the top rows, so a
    // tile cannot rely on finding its mod there.
    rt.update(|s, _tx| {
        if let Some(page) = s.browse.page.as_mut() {
            for card in &mut page.mods {
                card.id += 9_000_000;
            }
        }
    });
    settle(&mut rt);
    assert!(rt.state.browse_view.details.is_none());
    let key = rt
        .elements()
        .into_iter()
        .filter_map(|e| e.key.clone())
        .find(|k| k.starts_with("top-0-"))
        .expect("a Top 10 tile");
    let tile_id: u64 = key.rsplit('-').next().and_then(|id| id.parse().ok()).expect("the tile's mod id");
    assert!(
        rt.state.browse.page.as_ref().is_none_or(|page| page.mods.iter().all(|m| m.id != tile_id)),
        "the test must press a mod that is not on the catalog page"
    );
    let (x, y) = centre_of(&rt, &key).expect("tile on screen");
    // Hover first, as a player does: the hover layer is then on top.
    rt.pointer_move(x, y);
    settle(&mut rt);
    rt.pointer_down(x, y - 20.0);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y - 20.0);
    settle(&mut rt);
    assert!(rt.state.browse_view.details.is_some(), "pressing a tile must open its details");
}

/// Two minutes without input stops the billboard: no deadline, no frame; the next input arms
/// it again.
#[test]
fn billboard_stops_when_idle() {
    let _globals = crate::ui::test_globals();
    let mut rt = runtime("browse-dashboard", (1280.0, 800.0));
    rt.update(|s, tx| {
        s.prefs.browse_auto_advance = true;
        s.browse_view.shelves.last_input = Some(std::time::Instant::now() - crate::screens::browse::top::IDLE - std::time::Duration::from_secs(1));
        s.browse_view.shelves.due = Some(std::time::Instant::now());
        crate::screens::browse::top::tick(s, tx);
    });
    settle(&mut rt);
    assert!(rt.state.browse_view.shelves.due.is_none(), "an idle window must not arm the billboard");
    for n in 0..30 {
        assert!(!rt.frame(1.0 / 60.0), "frame {n}: an idle window drew");
    }
    // A pointer move over Browse counts as input; the poll then arms a full interval.
    rt.pointer_move(700.0, 620.0);
    settle(&mut rt);
    assert!(
        rt.state.browse_view.shelves.last_input.is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(5)),
        "a pointer move over Browse counts as input"
    );
    rt.update(|s, tx| {
        crate::screens::browse::top::tick(s, tx);
    });
    assert!(rt.state.browse_view.shelves.due.is_some(), "input arms it again");
}

/// The sidebar's brand on collapse and expand (owner, 0.1.38): the lockup keeps its size on
/// every frame (no scaling, wrapping or re-layout), fades on a motion token rather than
/// Rune's default, never draws past the brand row it is clipped to, and the collapsed rail
/// has no brand element at all.
#[test]
fn sidebar_brand_keeps_its_size_and_leaves_the_rail() {
    let _globals = crate::ui::test_globals();
    let mut rt = runtime("demo-installed", (1280.0, 800.0));
    let brand = |rt: &Runtime<State>| -> Vec<(String, bool, [f32; 4], f32)> {
        rt.elements()
            .into_iter()
            .filter(|e| matches!(e.key.as_deref(), Some("brand-mark") | Some("brand-word") | Some("brand-lockup")))
            .map(|e| (e.key.unwrap_or_default(), e.exiting, e.rect, e.opacity))
            .collect()
    };
    let size_of = |key: &str| -> (f32, f32) {
        match key {
            "brand-lockup" => crate::brand::LOCKUP,
            "brand-mark" => (24.0, 24.0),
            _ => (crate::brand::LOCKUP.0 - 30.0, 18.0),
        }
    };
    let open = brand(&rt);
    assert!(open.iter().any(|b| b.0 == "brand-lockup"), "the open sidebar shows the lockup");
    let mut wrong = Vec::new();
    for (step, label) in [("sidebar-collapse", "collapse"), ("sidebar-collapse", "expand")] {
        apply(&mut rt, Step::Press(step), label);
        let mut fading = 0;
        for n in 0..40 {
            rt.frame(1.0 / 60.0);
            for (key, exiting, rect, opacity) in brand(&rt) {
                let (w, h) = size_of(&key);
                if (rect[2] - w).abs() > 0.5 || (rect[3] - h).abs() > 0.5 {
                    wrong.push(format!("{label} frame {n}: {key} is {}x{}", rect[2], rect[3]));
                }
                if rect[0] < 13.5 || rect[0] > 26.5 && key != "brand-word" {
                    wrong.push(format!("{label} frame {n}: {key} moved to x {}", rect[0]));
                }
                if opacity > 0.01 && opacity < 0.99 {
                    fading = fading.max(n + 1);
                }
                if label == "collapse" && !exiting {
                    wrong.push(format!("collapse frame {n}: {key} is in the rail"));
                }
            }
        }
        if fading == 0 || fading > 24 {
            wrong.push(format!("{label}: the lockup faded over {fading} frames"));
        }
        if label == "collapse" {
            let sidebar = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("sidebar")).map(|e| e.rect[2]);
            assert!(sidebar.is_some_and(|w| w < 64.0), "collapsed: {sidebar:?}");
            assert!(brand(&rt).is_empty(), "the collapsed rail has no brand: {:?}", brand(&rt));
        }
    }
    assert!(brand(&rt).iter().any(|b| b.0 == "brand-lockup" && !b.1 && (b.3 - 1.0).abs() < 0.01), "expanded again: {:?}", brand(&rt));
    assert!(wrong.is_empty(), "the sidebar brand jumps:\n{}", wrong.join("\n"));
}

/// A game folder with `mods` real VPK files, for a toggle that renames a real file and reads
/// the addon folder back: each mod ships `files` files of its own, and every tenth also ships
/// one shared file (an overlap, as real libraries have); every fifth slot is off.
fn real_game(name: &str, mods: u16, files: usize) -> std::path::PathBuf {
    use deadlock_core::addons::{DISABLED_SUFFIX, slot_path};
    let root = std::env::temp_dir().join(format!("sigil-jank-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let addons = deadlock_core::deploy::addons_dir(&root);
    std::fs::create_dir_all(&addons).expect("addons folder");
    let packs = root.join("packs");
    for slot in 1..=mods {
        let staging = root.join("staging").join(slot.to_string());
        let folder = staging.join("models").join("heroes_wip").join(format!("hero{slot}")).join("materials");
        std::fs::create_dir_all(&folder).expect("staging");
        for f in 0..files {
            std::fs::write(folder.join(format!("part{f}.vmat_c")), format!("{slot}-{f}")).expect("staging file");
        }
        if slot % 10 == 0 {
            let shared = staging.join("models").join("shared");
            std::fs::create_dir_all(&shared).expect("staging");
            std::fs::write(shared.join("common.vmat_c"), slot.to_string()).expect("staging file");
        }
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

/// The 300-mod stress library over a real game folder: the rows come from disk, and the library
/// and notes entries take the sizes on disk so cards keep their names, art and marks.
fn real_stress(name: &str, mods: u16, files: usize) -> (Runtime<State>, std::path::PathBuf) {
    let root = real_game(name, mods, files);
    let mut s = crate::data::init_state();
    crate::bench_scenes::installed_stress_of(&mut s, mods);
    s.demo = false;
    s.game_root = Some(root.clone());
    crate::data::scan_addons_now(&mut s);
    let sizes: std::collections::HashMap<u16, u64> = s.addons.addons.iter().map(|a| (a.slot, a.size_bytes)).collect();
    for m in &mut s.installed.library.mods {
        if let Some(size) = sizes.get(&m.slot) {
            m.size_bytes = *size;
        }
    }
    for e in &mut s.installed.notes.extras.mods {
        if let Some(size) = sizes.get(&e.slot) {
            e.size_bytes = *size;
        }
    }
    s.prefs.reduce_motion = false;
    let mut rt = Runtime::new(s, app::view, (1280.0, 800.0), Env::new(true, 1.0));
    rt.check_live_only(false);
    settle(&mut rt);
    (rt, root)
}

/// The first switch inside the window, its key and centre.
fn visible_toggle(rt: &Runtime<State>) -> (String, f32, f32) {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting && e.key.as_deref().is_some_and(|k| k.starts_with("toggle-") && k[7..].chars().all(|c| c.is_ascii_digit())))
        .map(|e| (e.key.unwrap_or_default(), e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0))
        .find(|(_, x, y)| *x > 0.0 && *y > 120.0 && *x < 1280.0 && *y < 780.0)
        .expect("a switch on screen")
}

/// What the app's poll does with the addon scan worker, for a runtime that runs only the view.
fn take_addon_scan(rt: &mut Runtime<State>) -> bool {
    rt.update_if(|s, _tx| crate::data::take_addon_scan(s))
}

/// One toggle over real files at 300 mods, timed from the press to the switch drawn flipped,
/// then on until the background read has landed. A measurement: run it by name with
/// `--ignored --nocapture`.
#[test]
#[ignore]
fn measure_real_toggle_at_300_mods() {
    let _globals = crate::ui::test_globals();
    let (mut rt, root) = real_stress("measure", 300, 150);
    let mut flips = Vec::new();
    let mut presses = Vec::new();
    let mut commits = Vec::new();
    for _ in 0..20 {
        let (key, x, y) = visible_toggle(&rt);
        let slot: u16 = key.trim_start_matches("toggle-").parse().expect("slot");
        rt.pointer_move(x, y);
        settle(&mut rt);
        let before = rt.state.addons.addons.iter().find(|a| a.slot == slot).map(|a| a.enabled);
        let c0 = rt.stats.commits;
        let start = std::time::Instant::now();
        rt.pointer_down(x, y);
        rt.frame(1.0 / 60.0);
        let c_down = rt.stats.commits - c0;
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        presses.push(start.elapsed().as_secs_f64() * 1000.0);
        let c_up = rt.stats.commits - c0 - c_down;
        let flipped = rt.state.addons.addons.iter().find(|a| a.slot == slot).map(|a| a.enabled) != before;
        // The background read, as the app's poll takes it.
        let wait = std::time::Instant::now();
        while wait.elapsed() < std::time::Duration::from_secs(10) {
            take_addon_scan(&mut rt);
            rt.frame(1.0 / 60.0);
            if !rt.state.addon_job.is_running() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        take_addon_scan(&mut rt);
        rt.frame(1.0 / 60.0);
        let c_land = rt.stats.commits - c0 - c_down - c_up;
        settle(&mut rt);
        flips.push(flipped);
        commits.push((c_down, c_up, c_land, rt.stats.commits - c0 - c_down - c_up - c_land));
    }
    let _ = std::fs::remove_dir_all(&root);
    presses.sort_by(|a, b| a.partial_cmp(b).unwrap());
    eprintln!(
        "jank: real toggle at 300 mods: press to drawn median {:.2} ms, p90 {:.2} ms; flipped at the press {:?}; commits per toggle (down, up, worker landed, after) {:?}",
        presses[presses.len() / 2],
        presses[presses.len() * 9 / 10],
        &flips[..3],
        &commits[..6]
    );
}

/// One toggle at 300 mods is one commit: the switch flips in the press's own commit (the row is
/// set from the rename), the press takes no focus commit of its own, and the read of every
/// enabled mod's directory runs on the scan worker and commits nothing when it comes back the
/// same. Before: a focus commit on the press, the folder read on the UI thread inside the
/// press, then the worker's second read committing again.
#[test]
fn one_toggle_at_300_mods_is_one_commit() {
    let _globals = crate::ui::test_globals();
    let (mut rt, root) = real_stress("guard", 300, 8);
    // A mod with no overlap, so the read that lands has nothing new to show.
    let (key, x, y) = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.key.as_deref().is_some_and(|k| k.starts_with("toggle-") && k[7..].parse::<u16>().is_ok_and(|n| n % 10 != 0)))
        .map(|e| (e.key.unwrap_or_default(), e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0))
        .find(|(_, x, y)| *x > 0.0 && *y > 120.0 && *x < 1280.0 && *y < 780.0)
        .expect("a switch on screen");
    let slot: u16 = key[7..].parse().expect("slot");
    let on = |rt: &Runtime<State>| rt.state.addons.addons.iter().find(|a| a.slot == slot).map(|a| a.enabled);
    assert_eq!(on(&rt), Some(true));
    rt.pointer_move(x, y);
    settle(&mut rt);
    let before = rt.stats.commits;
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.stats.commits, before, "pressing the switch committed before it was released");
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.stats.commits - before, 1, "the toggle's press");
    assert_eq!(on(&rt), Some(false), "the switch flips in the press's own commit");
    let off = deadlock_core::addons::slot_path(&deadlock_core::deploy::addons_dir(&root), slot, "_dir.vpk.disabled");
    assert!(off.is_file(), "the rename happened");
    // The worker's read of the folder lands and shows nothing new.
    assert!(rt.state.addon_job.is_running(), "the folder is read again on the worker");
    let wait = std::time::Instant::now();
    let mut changed = false;
    while rt.state.addon_job.is_running() && wait.elapsed() < std::time::Duration::from_secs(30) {
        std::thread::sleep(std::time::Duration::from_millis(5));
        changed |= take_addon_scan(&mut rt);
    }
    assert!(!rt.state.addon_job.is_running(), "the folder read never finished");
    assert!(!changed, "the folder read came back different from the flipped row");
    settle(&mut rt);
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(rt.stats.commits - before, 1, "one toggle, one commit");
}

/// A pick in a segmented selector (`ui::Segmented`): the selection box slides under labels
/// that never disappear. On every frame of the glide each part's label and count keeps its key,
/// stays at full opacity and is the topmost element at its own centre (nothing, the box
/// included, paints over it), and the press costs one commit. The box used to be a matched
/// flight, which Rune paints above the whole window: Installed's opaque box hid All, Enabled
/// and Disabled with their counts until it landed.
#[test]
fn segmented_labels_stay_over_the_sliding_box() {
    let _globals = crate::ui::test_globals();
    let cases: &[(&str, &str, &[&str], f32)] = &[
        (
            "demo-installed",
            "installed-show-Enabled",
            &[
                "installed-show-All-label",
                "installed-show-All-count",
                "installed-show-Enabled-label",
                "installed-show-Enabled-count",
                "installed-show-Disabled-label",
                "installed-show-Disabled-count",
            ],
            800.0,
        ),
        ("browse", "browse-tab-sounds", &["browse-tab-all-label", "browse-tab-mods-label", "browse-tab-sounds-label"], 800.0),
        ("crosshair", "crosshair-groups-1", &["crosshair-groups-0-label", "crosshair-groups-1-label", "crosshair-groups-2-label"], 1400.0),
        // The Settings section list: its box slides down a vertical list the same way.
        (
            "settings-general",
            "settings-tab-appearance",
            &[
                "settings-tab-general-label",
                "settings-tab-general-icon",
                "settings-tab-appearance-label",
                "settings-tab-appearance-icon",
                "settings-tab-mods-label",
            ],
            1400.0,
        ),
        // The Discord lines dialog's phases (three strips of the shared selector).
        (
            "parity-templates",
            "settings-presence-tab-menu",
            &["settings-presence-tab-sigil-label", "settings-presence-tab-menu-label", "settings-presence-tab-hideout-label"],
            1400.0,
        ),
    ];
    let mut wrong = Vec::new();
    for &(scene_name, press, labels, height) in cases {
        let mut rt = runtime(scene_name, (1280.0, height));
        settle(&mut rt);
        let before = rt.stats.commits;
        apply(&mut rt, Step::Press(press), scene_name);
        for n in 0..40 {
            rt.frame(1.0 / 60.0);
            let elements = rt.elements();
            for &label in labels {
                let Some(e) = elements.iter().find(|e| !e.exiting && e.key.as_deref() == Some(label)) else {
                    wrong.push(format!("{scene_name} frame {n}: {label} is gone"));
                    continue;
                };
                if e.opacity < 0.999 {
                    wrong.push(format!("{scene_name} frame {n}: {label} at opacity {}", e.opacity));
                }
                let (x, y) = (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0);
                let top = rt.element_at(x, y).and_then(|p| p.key().map(str::to_string));
                // A rolling count (`Ui::count`) is drawn by its own glyphs, keyed `label.N`.
                let own = top.as_deref().is_some_and(|t| t == label || t.strip_prefix(label).is_some_and(|r| r.starts_with('.')));
                if !own {
                    wrong.push(format!("{scene_name} frame {n}: {top:?} paints over {label}"));
                }
            }
        }
        let commits = rt.stats.commits - before;
        if commits != 1 {
            wrong.push(format!("{scene_name}: the press cost {commits} commits"));
        }
    }
    wrong.truncate(12);
    assert!(wrong.is_empty(), "segmented labels are covered or remounted:\n{}", wrong.join("\n"));
}

/// A card picture decodes only when drawn and can be evicted from the GPU atlas while off
/// screen. Until its pixels are ready the card shows its placeholder in the same box, and the
/// picture then takes that box: nothing else on the page moves.
#[test]
fn a_card_picture_replaces_its_placeholder_in_the_same_box() {
    let _globals = crate::ui::test_globals();
    let size = (1280.0, 800.0);
    let mut rt = runtime("browse-fixture", size);
    let (id, url) = rt
        .state
        .browse
        .page
        .as_ref()
        .and_then(|page| page.mods.iter().find_map(|c| c.thumbnail_url.clone().map(|u| (c.id, u))))
        .expect("a card with a picture");
    let dir = std::env::temp_dir().join(format!("sigil-jank-picture-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("thumb.png");
    let picture = image::RgbaImage::from_pixel(530, 298, image::Rgba([40, 80, 120, 255]));
    picture.save(&file).unwrap();
    let cache = rune::ImageCache::new(std::sync::Arc::new(|| {})).decode_when_drawn(true);
    let image = cache.file_fit(&file, rune::Fit::Cover(256, 0));
    // The header is read: the size is known, no pixel is decoded.
    while !image.is_ready() {
        std::thread::yield_now();
    }
    rt.state.thumbnails.insert(url, image.pixels().clone());
    rt.invalidate();
    settle(&mut rt);
    let before = rects(&rt);
    let placeholder = format!("thumb-{id}-missing");
    let shown = before.iter().find(|(k, _)| *k == placeholder).map(|(_, r)| *r);
    assert!(shown.is_some(), "the placeholder shows until the pixels are ready");
    // Building the card asked for the decode; wait for it, then build again.
    image.wait().unwrap();
    rt.invalidate();
    settle(&mut rt);
    let after = rects(&rt);
    let picture = after.iter().find(|(k, _)| *k == format!("thumb-{id}")).map(|(_, r)| *r);
    assert_eq!(picture, shown, "the picture takes the placeholder's box");
    // Everything else is where it was (keys repeat, so compare the sorted lists whole).
    let rest = |all: &[(String, [i32; 4])]| -> Vec<(String, [i32; 4])> {
        all.iter().filter(|(k, _)| !k.starts_with(&format!("thumb-{id}"))).cloned().collect()
    };
    let (was, now) = (rest(&before), rest(&after));
    let moved: Vec<_> = now.iter().filter(|e| !was.contains(e)).collect();
    assert!(moved.is_empty(), "these moved when the picture arrived: {moved:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
