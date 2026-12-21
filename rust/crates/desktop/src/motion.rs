//! Sigil's motion tokens: the only place a spring, a tween or a transition is written.
//!
//! Motion is short, paint only where it can be, and never runs at rest. Layout of anything in
//! page flow lands at once: the root of the view sets `Spring::NONE`, and a control opts in on
//! the smallest element that moves (a knob, a thumb) or with `colors`, which eases its fill
//! and text while its box still lands at once. Every token is a function so Settings >
//! Appearance > Reduce motion (or the system setting) can make all of them instant: durations
//! become zero, not shorter.
//!
//! Measured in Rune (`motion_tests`): a spring on an element eases that element's own place in
//! its parent, so `.motion(fast())` on a row in a list would slide it when a row above it
//! grows. `colors` adds `instant_changes`, which lands the box and keeps the colour spring.
//!
//! The feel tokens every page shares (`.scratch/design/app-feel/spec.md` 4.1):
//! - `sinks` (0.97) on a block up to 200 points wide, `sinks_card` (0.985) on a wider card or
//!   tile: the press. Full width rows never sink. `Ui::off` turns it off with the dimmed look.
//! - `slide` (160 ms, a small overshoot): a block in its slot (switch knob, segmented and select
//!   thumbs, checkbox tick).
//! - `lift` for dialogs and sheets, `pop(above)` for button menus, `context_pop` for right click
//!   menus (whole at once, out on `exit_fast`).
//! - `page_enter` on every keyed tab and subpage body; `drill(dir)` on a page that opens over its
//!   parent with a Back link (its key holds `-page-`), forward from the right, Back from the left.
//! - `row_in` for a row the player adds; a removed row is gone the same frame.
//! - `rolls` for counts (`Ui::count`), `busy(delay)` for the busy mark (`Ui::busy`, mounted only
//!   while work runs), `tick_in`, `image_in` for late pictures.
//! - A change a key caused is instant (`tx.instant()`), except a slider's key step and a
//!   segmented arrow pick. A commit the player did not cause animates nothing.

use std::cell::Cell;

use rune::{Anim, Curve, Easing, El, LoopSpec, Spring, SpringPair, Transition, Vec2};

thread_local! {
    // Thread local, not process wide: the view and every element are built on the UI thread,
    // and tests that run views in parallel must not switch each other's motion.
    static REDUCED: Cell<bool> = const { Cell::new(false) };
}

/// Set once per view run from the system preference and Settings > Appearance > Reduce motion.
pub fn set_reduced(on: bool) {
    REDUCED.with(|r| r.set(on));
}

pub fn reduced() -> bool {
    REDUCED.with(|r| r.get())
}

fn spring(visual: f32) -> Spring {
    if reduced() { Spring::NONE } else { Spring::from_motion(visual, 0.0) }
}

fn tween(seconds: f32) -> Anim {
    if reduced() { Anim::INSTANT } else { Curve::tween(seconds, Easing::EASE_OUT).into() }
}

/// The pointer arrives: hover and press fills light at once. Measured: a 70 ms ease in with
/// a 140 ms fade out (the spec's first values) drew 20 to 45 percent more frames in a pointer
/// sweep than Rune's own default (at once in, 100 ms out), with no commit either way, so the
/// tokens keep that cost: the hover answers in the frame the pointer arrives.
pub fn hover_in() -> Anim {
    Anim::INSTANT
}

/// The pointer leaves: hover fills fade over 100 ms.
pub fn hover_out() -> Anim {
    tween(0.10)
}

/// The Browse billboard's pager bar: one even, unbroken fill over the whole interval, drawn
/// by the renderer. Instant under Reduce motion (the billboard does not advance then anyway).
pub fn countdown(seconds: f32) -> Anim {
    if reduced() { Anim::INSTANT } else { Curve::tween(seconds, Easing::LINEAR).into() }
}

/// 90 ms: fills, colours, the switch track, a slider settling, a drag dim.
pub fn fast() -> Spring {
    spring(0.09)
}

/// 160 ms with a small overshoot (bounce 0.18): a block sliding in its slot. The switch knob,
/// a segmented thumb, a select thumb (the sidebar, Settings' sections), a checkbox's tick.
/// Measured: visible motion ends by frame 14 and the window rests by frame 31 at 60 Hz.
pub fn slide() -> Spring {
    if reduced() { Spring::NONE } else { Spring::from_motion(0.16, 0.18) }
}

/// How far a pressed block sinks, and a card or tile wider than 200 points.
pub const SINK: f32 = 0.97;
pub const SINK_CARD: f32 = 0.985;

/// A pressed block (a button, a chip, a select box, a small tile) sinks to 97 percent while
/// the press is held and springs back on release (Rune's own 250 ms, bounce 0.15). Paint only:
/// layout and hit testing keep the resting box, nothing commits. Not for full width rows.
pub fn sinks(e: El) -> El {
    if reduced() { e } else { e.press_scale(SINK) }
}

/// `sinks` for a card or tile wider than 200 points: 98.5 percent, so its edges travel about
/// as far as a button's.
pub fn sinks_card(e: El) -> El {
    if reduced() { e } else { e.press_scale(SINK_CARD) }
}

/// 140 ms: a sliding selection, a tab underline, toasts closing a gap.
pub fn base() -> Spring {
    spring(0.14)
}

/// 180 ms: overlays arriving, a shelf page coming in. The longest token.
pub fn enter() -> Spring {
    spring(0.18)
}

/// 110 ms: overlays leaving, a shelf page going.
pub fn exit() -> Spring {
    spring(0.11)
}

/// 80 ms: menus and popovers leaving.
pub fn exit_fast() -> Spring {
    spring(0.08)
}

/// 120 ms: a new page fading in after a sidebar press.
pub fn page() -> Spring {
    spring(0.12)
}

/// Menu and popover travel toward their anchor.
pub const RISE: f32 = 4.0;
/// Dialog and selection bar travel.
pub const LIFT: f32 = 8.0;
/// Drawer and toast travel.
pub const SLIDE: f32 = 24.0;
/// Shelf and spotlight paging travel.
pub const PAGE: f32 = 32.0;
/// A drill in page's travel (Performance to CompLock, Locker to a hero, Browse to a creator).
pub const DRILL: f32 = 12.0;
/// A menu's size when it starts to grow from its anchor edge.
const POP_SCALE: f32 = 0.96;
/// A dialog's size when it starts to grow.
const LIFT_SCALE: f32 = 0.97;

/// Tooltip fade in and out, seconds.
pub fn tip_fade() -> (f64, f64) {
    if reduced() { (0.0, 0.0) } else { (0.09, 0.06) }
}

fn travel(x: f32, y: f32, springs: SpringPair) -> Transition {
    if reduced() {
        return Transition::none();
    }
    // Exits never travel: a leaving surface fades in place, so it cannot cross an arriving one.
    Transition::asymmetric(
        Transition::offset(x, y).combined(Transition::opacity()),
        Transition::opacity(),
    )
    .springs(springs)
}

/// A menu or popover opened by a button: grows from 96 percent out of the edge that faces its
/// anchor while it moves 4 points toward it and fades in, over `enter`; leaves with a fade in
/// place on `exit_fast`. `above` for a menu that opens above its anchor (it grows up from its
/// bottom edge instead).
pub fn pop(above: bool) -> Transition {
    if reduced() {
        return Transition::none();
    }
    let edge = Vec2::new(0.5, if above { 1.0 } else { 0.0 });
    Transition::asymmetric(
        Transition::scale_anchor(POP_SCALE, edge).combined(Transition::offset(0.0, if above { -RISE } else { RISE })),
        Transition::opacity(),
    )
    .springs(SpringPair::new(enter(), exit_fast()))
}

/// A right click menu: whole the frame it opens (the pointer is already where it appears),
/// a fade on `exit_fast` when it closes.
pub fn context_pop() -> Transition {
    if reduced() {
        return Transition::none();
    }
    Transition::asymmetric(Transition::identity(), Transition::opacity())
        .springs(SpringPair::new(Spring::NONE, exit_fast()))
}

/// A dialog, the Settings sheet or the selection bar: grows from 97 percent while it rises 8
/// points and fades in, with a small overshoot (180 ms, bounce 0.12); fades out in place on
/// `exit`. Measured: still by frame 14, at rest by 31.
pub fn lift() -> Transition {
    if reduced() {
        return Transition::none();
    }
    Transition::asymmetric(
        Transition::scale(LIFT_SCALE).combined(Transition::offset(0.0, LIFT)),
        Transition::opacity(),
    )
    .springs(SpringPair::new(Spring::from_motion(0.18, 0.12), exit()))
}

/// A drawer or toast: 24 points in from the right and a fade, a fade out.
pub fn from_right() -> Transition {
    travel(SLIDE, 0.0, SpringPair::new(enter(), exit()))
}

/// A fade in and out, no travel (dialog scrims).
pub fn fade() -> Transition {
    if reduced() {
        return Transition::none();
    }
    Transition::opacity().springs(SpringPair::new(enter(), exit()))
}

/// An image leaf arriving over its placeholder fill: it fades in over `base` (140 ms) and is gone
/// at once when it leaves, so a picture never crossfades with another. Only in a commit the
/// landing images alone cause (`app::poll`), so it never runs at rest.
pub fn image_in() -> Transition {
    if reduced() {
        return Transition::none();
    }
    Transition::opacity().springs(SpringPair::new(base(), Spring::NONE))
}

/// The 3D viewer's capture flash: Rune's own fade (0.3 s in, 0.24 s out), as it always was.
pub fn flash() -> Transition {
    if reduced() {
        return Transition::none();
    }
    Transition::opacity()
}

/// A shelf or spotlight page: in from 32 points on the side it comes from (`dir` 1 from the
/// right, -1 from the left) while fading in; the old page fades out in place.
pub fn paged(dir: i8) -> Transition {
    travel(f32::from(dir.signum()) * PAGE, 0.0, SpringPair::new(enter(), exit()))
}

/// A page that opens over its parent and has a back link (Performance to CompLock, Locker to a
/// hero, Browse to a creator): `paged` with 12 points of travel, forward (`dir` 1) from the
/// right, back (-1) from the left. In page flow, so the body's key must contain `-page-`.
pub fn drill(dir: i8) -> Transition {
    travel(f32::from(dir.signum()) * DRILL, 0.0, SpringPair::new(enter(), exit()))
}

/// A row the player's own press adds to a list: fades in on `base` with no travel. A removed
/// row is gone the same frame, so no ghost fades over its neighbours, which land at once.
pub fn row_in() -> Transition {
    if reduced() {
        return Transition::none();
    }
    Transition::opacity().springs(SpringPair::new(base(), Spring::NONE))
}

/// A checkbox's tick arriving: grows from 80 percent and fades in on `slide`; gone the same
/// frame it is unticked.
pub fn tick_in() -> Transition {
    if reduced() {
        return Transition::none();
    }
    Transition::asymmetric(Transition::scale(0.8), Transition::identity()).springs(SpringPair::new(slide(), Spring::NONE))
}

/// The roll of a count that changes in an input commit (`Ui::count`): 90 ms. A count that
/// changes in a poll lands, as every commit the player did not cause does.
pub fn rolls() -> Spring {
    fast()
}

/// One block of the busy mark (`Ui::busy`): a 0.72 s opacity pulse between 30 and 100 percent,
/// started `delay` seconds late so the three blocks run in a wave. None under reduced motion,
/// where the mark stands still. It draws frames while mounted, so it is mounted only while a
/// job runs.
pub fn busy(delay: f64) -> Option<LoopSpec> {
    if reduced() { None } else { Some(LoopSpec::opacity(0.72, delay, 0.3, 1.0)) }
}

/// A page body after a sidebar press, or a tab body after a tab press: the new one fades in over
/// 120 ms with no travel, and the old one is gone the same frame (its exit spring is none), so
/// one body is ever mounted. Its children do not fade on their own under it.
pub fn page_enter() -> Transition {
    if reduced() {
        return Transition::none();
    }
    Transition::opacity().springs(SpringPair::new(page(), Spring::NONE))
}

/// A full-window layer holding a scrim and a surface (a dialog, a menu with its scrim): no
/// entrance of its own, so its scrim and surface play theirs, and on close the whole layer
/// fades out in 110 ms in place. A removed element takes its children with it, so the layer's
/// exit is the only one that shows.
pub fn layer() -> Transition {
    if reduced() {
        return Transition::none();
    }
    Transition::asymmetric(Transition::identity(), Transition::opacity())
        .springs(SpringPair::new(Spring::NONE, exit()))
}

/// No entrance or exit of its own: shows whole the frame it mounts and is gone the frame it
/// leaves. Measured in Rune: its children still fade in on their own default (0.3 s) when it
/// mounts, so a new page or tab body takes `page_enter`, whose fade covers them.
pub fn cut() -> Transition {
    Transition::none()
}

/// The root of the view: layout and colour land at once unless a control below opts in, and
/// every hover and press fill follows the hover curves, anchored overlays included. Under
/// reduced motion the whole window lands every change at once, entrances and exits included:
/// a subtree whose root has `Transition::none()` still lets its children fade in on their
/// own, so cutting each transition alone would not be enough.
pub fn root(e: El) -> El {
    let e = e.motion(Spring::NONE).hover_motion_within(hover_in(), hover_out());
    if reduced() { e.instant_changes() } else { e }
}

/// A control whose fill, border and text colour ease on `fast` (selected, on, a state) while
/// its box lands at once wherever the layout puts it. For leaf controls: it also lands every
/// change inside it, so never wrap a switch or a slider with it.
pub fn colors(e: El) -> El {
    e.motion(fast()).instant_changes()
}

/// An absolutely placed part that slides inside a fixed box (a selection thumb, a knob).
pub fn slides(e: El, spring: Spring) -> El {
    e.motion(spring)
}

/// The sidebar on collapse and expand: its width glides on `base` (140 ms, ease out) and
/// clips what it holds, which is laid out at the width it lands at.
pub fn sidebar_glide(e: El) -> El {
    e.motion(base()).clip_rounded(0.0)
}

/// The page beside the sidebar: laid out once, at the width it lands at, and slid there as one
/// on `base` with the sidebar's edge, so no text wraps again and nothing lays out again while
/// it moves (Rune's `hold_landing_width`).
pub fn page_glide(e: El) -> El {
    e.hold_landing_width().motion(base())
}

/// The contents of a gliding part (`sidebar_glide`, `page_glide`): their layout lands at once
/// as the root's does, so only the part's own edge moves. Fades keep their tokens.
pub fn still(e: El) -> El {
    e.motion(Spring::NONE)
}

/// A control that dims when it is unavailable: its opacity eases on `fast`.
pub fn dims(e: El) -> El {
    e.opacity_motion(fast())
}

/// A strip whose parts come and go with the page (the status bar): everything in it lands at
/// once, mounts and unmounts included. Colours keep their own easing.
pub fn lands(e: El) -> El {
    e.instant_changes()
}

/// A mark that is rebuilt in a new place when it moves (a slider thumb drawn in its stop's
/// cell): Rune flies it from where it was on `fast`. Under reduced motion nothing is matched,
/// so it lands.
pub fn follows(e: El, id: &str) -> El {
    if reduced() { e } else { e.matched(id.to_string()).motion(fast()) }
}
