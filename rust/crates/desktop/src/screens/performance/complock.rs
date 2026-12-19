//! CompLock on the Performance page: jcStani and HoppCX's pack, set up natively.
//!
//! The list shows CompLock as one card above the community configs. Its page lists every part
//! with CompLock's own one-line description and measured FPS numbers, a switch per part, the
//! variants and the field of view; Apply installs the picked mods and writes CompLock's
//! `gameinfo.gi` lines, Update takes a newer CompLock, Turn off takes it all out again
//! (`deadlock_core::complock`).
//!
//! deadlockconfig.com is asked only when the page opens, on Check again, and on Apply or Update
//! (ADR 0020). Reading what is installed and the last list Sigil saw is disk only. Every read,
//! fetch and write runs on a worker; Apply and Turn off are game writes behind a confirm.

use deadlock_core::complock::{self as core, Fov, Installed, Manifest, Part, Selection};
use deadlock_core::performance::Applied;
use rune::{El, col, el, icon, row, spacer, text};

use crate::app::State;
use crate::icons;
use crate::jobs::Job;
use crate::screens::settings::i18n::fill;
use crate::ui::{ActionKind, BODY, BODY_MED, H1, H2, LABEL, SMALL, Ui};

use super::{data_dir, open_url, page, simulated, tr};

/// What the disk says: the record of the last apply, the last checked list, where each mod is.
#[derive(Debug, Clone, Default)]
pub struct Disk {
    pub state: Option<Installed>,
    pub cached: Option<Manifest>,
    pub placed: Vec<(String, Option<u16>)>,
    /// The stock `gameinfo.gi` CompLock's lines are diffed against, for "what changed".
    pub stock: Option<String>,
    /// CompLock's lines are in the install's `gameinfo.gi` now.
    pub gameinfo_on: bool,
}

/// The confirm open on CompLock's page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    Apply,
    TurnOff,
}

#[derive(Default)]
pub struct Page {
    /// CompLock's page is the one showing.
    pub open: bool,
    pub disk: Option<Disk>,
    pub read_job: Job<Disk>,
    /// The newest list from deadlockconfig.com this session.
    pub fresh: Option<Manifest>,
    pub fetch_job: Job<Manifest>,
    /// Why the last check failed, when it did.
    pub fetch_error: Option<String>,
    /// The parts the player set on the page, not yet applied.
    pub pick: Option<Selection>,
    pub ask: Option<Ask>,
    pub write_job: Job<String>,
    /// One line after a write: the outcome, and whether it is an error.
    pub message: Option<(String, bool)>,
    /// What CompLock changed since the player's apply, by part.
    pub changes: Vec<String>,
}

impl Page {
    /// The list to show: this session's, else the last one Sigil checked.
    pub fn manifest(&self) -> Option<&Manifest> {
        self.fresh.as_ref().or(self.disk.as_ref().and_then(|d| d.cached.as_ref()))
    }

    pub fn state(&self) -> Option<&Installed> {
        self.disk.as_ref().and_then(|d| d.state.as_ref())
    }

    /// The parts as the page shows them: the player's edits, else what is applied, else
    /// CompLock's own default pack.
    pub fn selection(&self) -> Option<Selection> {
        let manifest = self.manifest()?;
        Some(match (&self.pick, self.state()) {
            (Some(pick), _) => pick.fit(manifest),
            (None, Some(state)) => state.selection.fit(manifest),
            (None, None) => manifest.default_selection(),
        })
    }

    /// CompLock published something the player's setup does not have.
    pub fn update(&self) -> bool {
        match (self.manifest(), self.state()) {
            (Some(m), Some(state)) => m.revision > state.revision && !self.changes.is_empty(),
            _ => false,
        }
    }

    /// The picked parts differ from what is applied.
    pub fn edited(&self) -> bool {
        match (self.selection(), self.state(), self.manifest()) {
            (Some(pick), Some(state), Some(m)) => pick != state.selection.fit(m),
            _ => false,
        }
    }

    fn busy(&self) -> bool {
        self.write_job.is_running()
    }
}

// --- jobs -------------------------------------------------------------------------

/// Read what is installed and the last checked list. Disk only, so the Performance list runs
/// it too, for its CompLock card.
pub fn start_read(st: &mut State) {
    if st.performance.complock.read_job.is_running() {
        return;
    }
    if simulated(st) {
        if st.performance.complock.disk.is_none() {
            st.performance.complock.disk = Some(Disk { cached: Some(demo::manifest()), ..Disk::default() });
        }
        return;
    }
    let root = st.game_root.clone();
    let wake = st.wake.clone();
    st.performance.complock.read_job.start(wake, move || {
        let data = data_dir();
        let state = core::read_state(&data);
        let cached = core::fetch::cached(&data);
        let (placed, stock, gameinfo_on) = match &root {
            Some(root) => (
                state.as_ref().map(|s| core::placed(root, &data, s)).unwrap_or_default(),
                core::stock_text(&data, root).ok(),
                core::gameinfo_is_complock(root),
            ),
            None => (Vec::new(), None, false),
        };
        Ok(Disk { state, cached, placed, stock, gameinfo_on })
    });
}

/// Ask deadlockconfig.com for CompLock's newest list. Network.
pub fn start_fetch(st: &mut State) {
    let page = &mut st.performance.complock;
    if page.fetch_job.is_running() {
        return;
    }
    if simulated(st) {
        return;
    }
    let wake = st.wake.clone();
    st.performance.complock.fetch_job.start(wake, || {
        core::fetch::fetch_manifest(&core::Http, &data_dir()).map_err(|e| e.to_string())
    });
}

/// Open CompLock's page: read the disk, and check deadlockconfig.com once a session.
pub fn open(st: &mut State) {
    st.performance.complock.open = true;
    st.performance.complock.message = None;
    start_read(st);
    if st.performance.complock.fresh.is_none() {
        start_fetch(st);
    }
}

fn close(st: &mut State) {
    st.performance.complock.open = false;
    st.performance.complock.ask = None;
}

/// Work out what CompLock changed since the player applied it.
fn recompute(st: &mut State) {
    let page = &st.performance.complock;
    let changes = match (page.manifest(), page.state(), page.disk.as_ref().and_then(|d| d.stock.as_ref())) {
        (Some(m), Some(state), Some(stock)) => core::changes(m, state, stock),
        _ => Vec::new(),
    };
    st.performance.complock.changes = changes;
}

pub fn poll(st: &mut State) -> bool {
    let mut changed = false;
    if let Some(result) = st.performance.complock.read_job.try_take() {
        if let Ok(disk) = result {
            st.performance.complock.disk = Some(disk);
        }
        recompute(st);
        changed = true;
    }
    if let Some(result) = st.performance.complock.fetch_job.try_take() {
        match result {
            Ok(manifest) => {
                st.performance.complock.fresh = Some(manifest);
                st.performance.complock.fetch_error = None;
            }
            Err(error) => st.performance.complock.fetch_error = Some(error),
        }
        recompute(st);
        changed = true;
    }
    if let Some(result) = st.performance.complock.write_job.try_take() {
        let ok = result.is_ok();
        st.performance.complock.message = Some(match result {
            Ok(line) => (line, false),
            Err(error) => (error, true),
        });
        if ok {
            st.performance.complock.pick = None;
            crate::notify::push(st, crate::notify::Notice::success(tr("CompLock is set up")));
        }
        // Installed and the Performance list show the new slots and gameinfo.gi now.
        crate::data::scan_addons_now(st);
        crate::data::start_addon_scan(st);
        st.installed.library =
            deadlock_core::import::read_library(&deadlock_core::import::library_path(&data_dir())).unwrap_or_default();
        st.installed.library_sig = None;
        start_read(st);
        super::start_read(st);
        changed = true;
    }
    changed
}

// --- the player's pick ------------------------------------------------------------

fn edit(st: &mut State, change: impl FnOnce(&mut Selection, &Manifest)) {
    let page = &st.performance.complock;
    let (Some(mut pick), Some(manifest)) = (page.selection(), page.manifest().cloned()) else {
        return;
    };
    change(&mut pick, &manifest);
    st.performance.complock.pick = Some(pick);
    st.performance.complock.message = None;
}

fn toggle(st: &mut State, part: &str) {
    edit(st, |pick, _| {
        let on = pick.is_on(part);
        pick.set(part, !on);
    });
}

fn choose(st: &mut State, part: &str, choice: &str) {
    edit(st, |pick, _| {
        pick.choices.insert(part.to_string(), choice.to_string());
    });
}

/// One step narrower (-1) or wider (+1) through the values CompLock offers.
fn step_fov(st: &mut State, by: i32) {
    edit(st, |pick, manifest| {
        let Some(fov) = manifest.fov() else { return };
        let values = fov.values();
        let now = pick.fov.clone().unwrap_or_else(|| fov.default.clone());
        let at = values.iter().position(|v| *v == now).unwrap_or(0) as i32;
        let next = (at + by).clamp(0, values.len() as i32 - 1) as usize;
        pick.fov = Some(values[next].clone());
    });
}

fn reset_pick(st: &mut State) {
    let Some(m) = st.performance.complock.manifest().cloned() else { return };
    st.performance.complock.pick = Some(m.default_selection());
}

// --- writes -----------------------------------------------------------------------

fn ask(st: &mut State, ask: Ask) {
    if st.performance.complock.busy() {
        return;
    }
    st.performance.complock.ask = Some(ask);
}

fn start_apply(st: &mut State) {
    st.performance.complock.ask = None;
    if st.performance.complock.busy() || crate::screens::settings::watch::refuse_while_running(st) {
        return;
    }
    let page = &st.performance.complock;
    let (Some(manifest), Some(pick)) = (page.manifest().cloned(), page.selection()) else {
        return;
    };
    let Some(root) = st.game_root.clone() else {
        st.performance.complock.message = Some((tr("Set the game folder in Settings first.").to_string(), true));
        return;
    };
    if simulated(st) {
        let plan = core::plan(&manifest, &pick);
        let paks = plan
            .paks
            .iter()
            .enumerate()
            .map(|(i, p)| core::InstalledPak {
                part: p.part.clone(),
                key: p.file.key.clone(),
                label: p.label.clone(),
                sha256: p.file.sha(),
                size: p.file.size(),
                slot: if p.file.num > 0 { p.file.num } else { i as u16 + 1 },
            })
            .collect::<Vec<_>>();
        let placed = paks.iter().map(|p| (p.part.clone(), Some(p.slot))).collect();
        st.performance.complock.disk = Some(Disk {
            state: Some(Installed {
                revision: manifest.revision,
                version: manifest.version(),
                game: manifest.game.clone(),
                selection: pick,
                paks,
                gameinfo: String::new(),
                at: String::new(),
            }),
            cached: Some(manifest),
            placed,
            stock: None,
            gameinfo_on: plan.writes_gameinfo(),
        });
        st.performance.complock.pick = None;
        st.performance.complock.message = Some((tr("Demo data: nothing was changed.").to_string(), false));
        return;
    }
    let wake = st.wake.clone();
    st.performance.complock.write_job.start(wake, move || {
        let data = data_dir();
        let work = crate::data::workspace_dir();
        let now = deadlock_core::util::now_iso();
        let target = core::Target { game_root: &root, data_dir: &data, workspace: &work, now: &now };
        let report = core::apply(&core::Http, &target, &manifest, &pick).map_err(|e| e.to_string())?;
        Ok(format!("{} {}", report.line(), tr("Takes effect the next time you start the game.")))
    });
}

fn start_turn_off(st: &mut State) {
    st.performance.complock.ask = None;
    if st.performance.complock.busy() || crate::screens::settings::watch::refuse_while_running(st) {
        return;
    }
    let Some(root) = st.game_root.clone() else { return };
    if simulated(st) {
        if let Some(disk) = st.performance.complock.disk.as_mut() {
            disk.state = None;
            disk.placed.clear();
            disk.gameinfo_on = false;
        }
        st.performance.complock.message = Some((tr("Demo data: nothing was changed.").to_string(), false));
        return;
    }
    let wake = st.wake.clone();
    st.performance.complock.write_job.start(wake, move || {
        let data = data_dir();
        let work = crate::data::workspace_dir();
        let now = deadlock_core::util::now_iso();
        let target = core::Target { game_root: &root, data_dir: &data, workspace: &work, now: &now };
        let report = core::turn_off(&target).map_err(|e| e.to_string())?;
        Ok(fill(
            tr("CompLock is off. {} mods moved to the trash, gameinfo.gi back to stock."),
            &[&report.removed.len().to_string()],
        ))
    });
}

// --- the list card ----------------------------------------------------------------

/// CompLock's card on the Performance list, above the community configs.
pub fn card(s: &State, u: &Ui) -> El {
    let page = &s.performance.complock;
    let state = page.state();
    let on = state.is_some();
    let update = page.update();
    let mut name = row()
        .h(20.0)
        .gap(8.0)
        .center_y()
        .child(text(core::NAME).font(BODY_MED).color(u.ink))
        .child(super::chip(u, tr("Pack")));
    if on {
        name = name.child(
            row()
                .gap(6.0)
                .center_y()
                .child(
                    el().size(8.0, 8.0)
                        .radius(1.0)
                        .fill(if update { u.amber } else { crate::ui::switch_green() })
                        .a11y_hidden(),
                )
                .child(
                    text(if update { tr("Update available") } else { tr("Applied") })
                        .font(LABEL)
                        .color(u.ink),
                ),
        );
    }
    let line = match state {
        Some(state) => fill(
            tr("{} mods and the gameinfo.gi settings, version {}."),
            &[&state.paks.len().to_string(), &state.version],
        ),
        None => tr("Engine settings plus optional mods: HUD++, Particle Pruning, Sound cap and more. Pick the parts you want.").to_string(),
    };
    let action = u
        .action_m(
            if update {
                tr("Update")
            } else if on {
                tr("Open")
            } else {
                tr("Set up")
            },
            if update { ActionKind::Primary } else { ActionKind::Secondary },
        )
        .key("perf-complock-open")
        .cursor(rune::Cursor::Pointer)
        .on_press(open);
    u.pressable(
        row()
            .key("perf-complock-card")
            .w_full()
            .min_h(72.0)
            .px(12.0)
            .py(12.0)
            .gap(16.0)
            .center_y()
            .radius(crate::ui::r(4.0))
            .fill(u.raised)
            .border(1.0, u.hair)
            .focusable(true)
            .role("button")
            .label(tr("CompLock, a performance and competitive pack")),
    )
    .on_press(open)
    .child(
        col()
            .grow(1.0)
            .min_w(0.0)
            .gap(2.0)
            .child(name)
            .child(text(fill(tr("By {}. Files come from deadlockconfig.com."), &[core::AUTHORS])).font(SMALL).color(u.muted).truncate())
            .child(text(line).font(BODY).color(u.prose).truncate()),
    )
    .child(action)
}

// --- the page ---------------------------------------------------------------------

fn back(u: &Ui) -> El {
    row().w_full().h(32.0).center_y().child(
        row()
            .key("perf-complock-back")
            .h(28.0)
            .pl(6.0)
            .pr(8.0)
            .ml(-6.0)
            .gap(6.0)
            .center_y()
            .radius(crate::ui::r(4.0))
            .hover(u.hover)
            .press(u.press_fill())
            .focusable(true)
            .role("button")
            .label(tr("Back to Performance"))
            .cursor(rune::Cursor::Pointer)
            .on_press(close)
            .child(icon(&icons::ARROW_LEFT, 14.0).color(u.muted).a11y_hidden())
            .child(text(tr("Performance")).font(BODY).color(u.muted).a11y_hidden()),
    )
}

fn link(u: &Ui, key: &str, label: &str, url: &'static str) -> El {
    u.action(label, ActionKind::Ghost)
        .key(key.to_string())
        .cursor(rune::Cursor::Pointer)
        .on_press(move |_: &mut State| open_url(url))
}

pub fn view(s: &State, u: &Ui) -> El {
    let page = &s.performance.complock;
    let checking = page.fetch_job.is_running();
    let refresh = u
        .icon_button(&icons::REFRESH_CW, tr("Check deadlockconfig.com for a new version"))
        .key("perf-complock-refresh")
        .opacity(if checking { 0.4 } else { 1.0 })
        .cursor(rune::Cursor::Pointer)
        .on_press(|st: &mut State| {
            start_fetch(st);
            start_read(st);
        });
    let actions = row()
        .gap(8.0)
        .center_y()
        .child(link(u, "perf-complock-site", tr("Website"), core::SITE))
        .child(
            u.icon_action(&icons::HEART, tr("Support on Ko-fi"), ActionKind::Secondary)
                .key("perf-complock-kofi")
                .cursor(rune::Cursor::Pointer)
                .on_press(|_: &mut State| open_url(core::KOFI)),
        )
        .child(refresh);
    let mut out = page_head(u, actions);

    out = out.child(status(s, u));
    let Some(manifest) = page.manifest() else {
        return out.child(match &page.fetch_error {
            Some(error) => u.empty_state(
                "",
                tr("Could not reach deadlockconfig.com"),
                error,
                Some(
                    u.action(tr("Try again"), ActionKind::Secondary)
                        .key("perf-complock-retry")
                        .cursor(rune::Cursor::Pointer)
                        .on_press(start_fetch),
                ),
            ),
            None => u.empty_state(
                "",
                tr("Getting CompLock's list"),
                tr("Sigil asks deadlockconfig.com for the parts. The files download only when you apply."),
                None,
            ),
        });
    };
    let pick = page.selection().unwrap_or_default();
    out = out.child(apply_bar(s, u, manifest, &pick));
    out = out.child(parts(s, u, manifest, &pick));
    out.child(credits(u))
}

fn page_head(u: &Ui, actions: El) -> El {
    page("perf-complock-page").child(
        col()
            .w_full()
            .gap(4.0)
            .child(back(u))
            .child(
                row()
                    .w_full()
                    .gap(16.0)
                    .items_end()
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(4.0)
                            .child(text(core::NAME).font(H1).color(u.ink))
                            .child(
                                text(fill(tr("A performance and competitive pack by {}."), &[core::AUTHORS]))
                                    .font(BODY)
                                    .color(u.muted)
                                    .truncate(),
                            ),
                    )
                    .child(actions),
            ),
    )
}

/// What is set up now, what changed upstream, and the last check.
fn status(s: &State, u: &Ui) -> El {
    let page = &s.performance.complock;
    let disk = page.disk.as_ref();
    let mut lines: Vec<(String, bool)> = Vec::new();
    let (title, dot) = match page.state() {
        None => {
            lines.push((
                tr("Pick the parts below, then Apply. Sigil downloads them from deadlockconfig.com only then.").to_string(),
                false,
            ));
            (tr("Not set up").to_string(), None)
        }
        Some(state) => {
            let mut numbers: Vec<u16> =
                disk.map(|d| d.placed.iter().filter_map(|(_, slot)| *slot).collect()).unwrap_or_default();
            numbers.sort_unstable();
            let slots: Vec<String> = numbers.iter().map(|n| format!("{n:02}")).collect();
            let mut facts = vec![fill(tr("Version {}"), &[&state.version])];
            if !slots.is_empty() {
                facts.push(fill(tr("mods in slots {}"), &[&slots.join(", ")]));
            }
            if disk.is_some_and(|d| d.gameinfo_on) {
                facts.push(tr("gameinfo.gi settings on").to_string());
            }
            lines.push((super::dots(&facts), false));
            let missing = disk.map(|d| d.placed.iter().filter(|(_, slot)| slot.is_none()).count()).unwrap_or(0);
            if missing > 0 {
                lines.push((
                    fill(tr("{} CompLock mods are no longer in the addon folder. Apply puts them back."), &[&missing.to_string()]),
                    true,
                ));
            }
            if !state.gameinfo.is_empty() && disk.is_some_and(|d| !d.gameinfo_on) {
                let other = match super::applied(s) {
                    Some(Applied::Config { id, .. }) if id != core::ID => deadlock_core::performance::catalog::config(id).map(|d| d.name),
                    _ => None,
                };
                lines.push((
                    match other {
                        Some(name) => fill(tr("{} replaced CompLock's gameinfo.gi settings. Apply puts CompLock's back."), &[name]),
                        None => tr("CompLock's gameinfo.gi settings are not in the file. A game update may have reset it; Apply puts them back.").to_string(),
                    },
                    true,
                ));
            }
            if page.update() {
                lines.push((fill(tr("CompLock has a new version: {}."), &[&page.changes.join(", ")]), true));
            }
            (tr("CompLock is on").to_string(), Some(if page.update() { u.amber } else { crate::ui::switch_green() }))
        }
    };
    if page.fetch_job.is_running() {
        lines.push((tr("Checking deadlockconfig.com for a new version.").to_string(), false));
    } else if let Some(error) = &page.fetch_error {
        let shown = page.manifest().map(|m| m.version()).unwrap_or_default();
        lines.push((
            if shown.is_empty() {
                error.clone()
            } else {
                fill(tr("Could not reach deadlockconfig.com ({}). Showing the list from {}."), &[error, &shown])
            },
            true,
        ));
    }
    if page.write_job.is_running() {
        lines.push((tr("Downloading and checking CompLock's files, then writing them.").to_string(), false));
    }
    if let Some((line, error)) = &page.message {
        lines.push((line.clone(), *error));
    }
    let mark = match dot {
        Some(color) => el().size(8.0, 8.0).radius(1.0).fill(color).a11y_hidden(),
        None => el().size(8.0, 8.0).radius(1.0).border(1.0, u.muted).a11y_hidden(),
    };
    let mut text_col = col().grow(1.0).min_w(0.0).gap(2.0).child(
        row().h(20.0).gap(10.0).center_y().child(mark).child(text(title).font(BODY_MED).color(u.ink)),
    );
    for (line, warn) in lines {
        text_col = text_col.child(
            row()
                .pl(18.0)
                .child(text(line).font(SMALL).color(if warn { u.amber } else { u.muted }).wrap().grow(1.0).min_w(0.0)),
        );
    }
    row()
        .key("perf-complock-status")
        .w_full()
        .min_h(56.0)
        .px(12.0)
        .py(10.0)
        .gap(12.0)
        .center_y()
        .radius(crate::ui::r(4.0))
        .fill(u.raised)
        .border(1.0, u.hair)
        .child(text_col)
}

/// The parts, CompLock's base parts first, then its options by group.
fn parts(s: &State, u: &Ui, manifest: &Manifest, pick: &Selection) -> El {
    let mut out = col().w_full().gap(16.0);
    let mut groups: Vec<(String, String, Vec<&Part>)> =
        vec![(tr("Core").to_string(), tr("HUD++ and CompLock's engine settings.").to_string(), Vec::new())];
    for part in &manifest.parts {
        if part.base {
            groups[0].2.push(part);
            continue;
        }
        let id = part.group.clone().unwrap_or_default();
        let (title, blurb) = manifest
            .group(&id)
            .map(|g| (g.title.clone(), g.text.clone()))
            .unwrap_or_else(|| (tr("More").to_string(), String::new()));
        match groups.iter_mut().find(|g| g.0 == title) {
            Some(group) => group.2.push(part),
            None => groups.push((title, blurb, vec![part])),
        }
    }
    for (title, blurb, list) in groups {
        if list.is_empty() {
            continue;
        }
        let mut rows = col().w_full();
        for part in list {
            rows = rows.child(part_row(s, u, manifest, part, pick));
        }
        out = out.child(
            col()
                .w_full()
                .child(
                    row()
                        .w_full()
                        .h(32.0)
                        .gap(12.0)
                        .center_y()
                        .border_sides([0.0, 0.0, 1.0, 0.0], u.hair)
                        .child(text(title).font(BODY_MED).color(u.ink))
                        .child(text(blurb).font(SMALL).color(u.muted).truncate()),
                )
                .child(rows),
        );
    }
    out
}

fn part_row(s: &State, u: &Ui, manifest: &Manifest, part: &Part, pick: &Selection) -> El {
    let on = pick.is_on(&part.id);
    let busy = s.performance.complock.busy();
    let id = part.id.clone();
    let choice = part.choice(pick.choices.get(&part.id).map(String::as_str));
    let fps = &part.fps;
    let mut words = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(text(part.title.clone()).font(BODY_MED).color(u.ink))
                .child(text(part.by.clone().unwrap_or_default()).font(SMALL).color(u.muted).truncate()),
        );
    if !part.text.is_empty() {
        words = words.child(text(part.text.clone()).font(BODY).color(u.prose).wrap().max_lines(2));
    }
    if !fps.is_empty() {
        let vs = fps.vs.clone().map(|vs| format!(" {vs}")).unwrap_or_default();
        words = words.child(
            text(fill(tr("{}{}, measured by CompLock"), &[&fps.line(), &vs]))
                .font(SMALL)
                .color(u.muted)
                .truncate(),
        );
    }
    if let Some(warn) = &part.warn {
        words = words.child(text(warn.clone()).font(SMALL).color(u.amber).wrap());
    }
    if on && part.choices.len() > 1 {
        let mut strip = crate::ui::Segmented::new(
            format!("perf-complock-choice-{}", part.id),
            part.choice_label.clone().unwrap_or_else(|| part.title.clone()),
        )
        .size(crate::ui::SegSize::M);
        for c in &part.choices {
            let (pid, cid) = (part.id.clone(), c.id.clone());
            strip = strip.part(
                crate::ui::SegPart::new(format!("perf-complock-choice-{}-{}", part.id, c.id), c.title.clone())
                    .on(choice.is_some_and(|picked| picked.id == c.id))
                    .with(move |e| e.on_press(move |st: &mut State| choose(st, &pid, &cid))),
            );
        }
        let mut variant = row().gap(12.0).center_y().pt(6.0);
        if let Some(label) = &part.choice_label {
            variant = variant.child(text(label.clone()).font(SMALL).color(u.muted));
        }
        words = words.child(variant.child(strip.build(u)));
        // The variant's own numbers, when CompLock measured it apart from the part.
        if let Some(c) = choice {
            let mut about = Vec::new();
            if !c.text.is_empty() {
                about.push(c.text.clone());
            }
            if !c.fps.is_empty() && c.fps != part.fps {
                about.push(fill(tr("{}: {}, measured by CompLock."), &[&c.title, &c.fps.line()]));
            }
            if !about.is_empty() {
                words = words.child(text(about.join(" ")).font(SMALL).color(u.muted).wrap());
            }
        }
    }
    if on && let Some(fov) = &part.fov {
        words = words.child(fov_row(u, fov, pick));
    }
    let toggle = u
        .toggle(on)
        .key(format!("perf-complock-toggle-{}", part.id))
        .label(part.title.clone())
        .disabled(busy)
        .on_press(move |st: &mut State| toggle(st, &id));
    let mut updated = col().w(88.0).gap(2.0).items_end();
    if let Some(date) = &part.updated {
        updated = updated.child(text(super::short_date(date)).font(SMALL).color(u.muted));
    }
    let _ = manifest;
    row()
        .key(format!("perf-complock-part-{}", part.id))
        .w_full()
        .py(12.0)
        .gap(12.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], u.hair)
        .child(col().pt(2.0).child(toggle))
        .child(words)
        .child(updated)
}

fn fov_label(value: &str) -> String {
    let degrees = Fov::degrees(value).map(|d| format!("{d}\u{b0}")).unwrap_or_default();
    if value == core::FOV_STOCK {
        fill(tr("Stock ({})"), &[&degrees])
    } else {
        format!("{degrees} ({value})")
    }
}

fn fov_row(u: &Ui, fov: &Fov, pick: &Selection) -> El {
    let value = pick.fov.clone().unwrap_or_else(|| fov.default.clone());
    let values = fov.values();
    let at = values.iter().position(|v| *v == value).unwrap_or(0);
    let mut line = row()
        .key("perf-complock-fov")
        .gap(8.0)
        .pt(6.0)
        .center_y()
        .child(text(tr("Field of view")).font(SMALL).color(u.muted))
        .child(
            u.icon_button(&icons::MINUS, tr("Narrower"))
                .key("perf-complock-fov-less")
                .size(crate::ui::CONTROL_M, crate::ui::CONTROL_M)
                .disabled(at == 0)
                .opacity(if at == 0 { 0.4 } else { 1.0 })
                .on_press(|st: &mut State| step_fov(st, -1)),
        )
        .child(row().w(112.0).center().child(text(fov_label(&value)).font(BODY_MED).color(u.ink)))
        .child(
            u.icon_button(&icons::PLUS, tr("Wider"))
                .key("perf-complock-fov-more")
                .size(crate::ui::CONTROL_M, crate::ui::CONTROL_M)
                .disabled(at + 1 >= values.len())
                .opacity(if at + 1 >= values.len() { 0.4 } else { 1.0 })
                .on_press(|st: &mut State| step_fov(st, 1)),
        );
    if value == fov.default {
        line = line.child(text(tr("CompLock's pick")).font(SMALL).color(u.muted));
    }
    line
}

/// Apply, Update and Turn off, with what they download.
fn apply_bar(s: &State, u: &Ui, manifest: &Manifest, pick: &Selection) -> El {
    let page = &s.performance.complock;
    let state = page.state();
    let busy = page.busy() || s.game_root.is_none();
    let plan = core::plan(manifest, pick);
    let (label, enabled) = match state {
        None => (tr("Apply CompLock"), !pick.is_empty()),
        Some(_) if page.edited() => (tr("Apply changes"), true),
        Some(_) if page.update() => (tr("Update"), true),
        Some(_) => (tr("Applied"), false),
    };
    let enabled = enabled && !busy && !pick.is_empty();
    let apply = u
        .action(label, ActionKind::Primary)
        .key("perf-complock-apply")
        .disabled(!enabled)
        .opacity(if enabled { 1.0 } else { 0.45 })
        .cursor(rune::Cursor::Pointer)
        .on_press(|st: &mut State| ask(st, Ask::Apply));
    let mut actions = row().gap(8.0).center_y().child(spacer());
    actions = actions.child(
        u.action(tr("CompLock's defaults"), ActionKind::Ghost)
            .key("perf-complock-defaults")
            .cursor(rune::Cursor::Pointer)
            .on_press(reset_pick),
    );
    if state.is_some() {
        actions = actions.child(
            u.icon_action(&icons::POWER, tr("Turn off"), ActionKind::Secondary)
                .key("perf-complock-off")
                .disabled(page.busy())
                .cursor(rune::Cursor::Pointer)
                .on_press(|st: &mut State| ask(st, Ask::TurnOff)),
        );
    }
    actions = actions.child(apply);
    let mods = plan.paks.len();
    let summary = if pick.is_empty() {
        tr("Turn on at least one part, or use Turn off.").to_string()
    } else {
        fill(
            tr("{} mods, {} download from deadlockconfig.com, and {}."),
            &[
                &mods.to_string(),
                &megabytes(plan.download_size()),
                if plan.writes_gameinfo() { tr("gameinfo.gi settings") } else { tr("no gameinfo.gi change") },
            ],
        )
    };
    row()
        .key("perf-complock-bar")
        .w_full()
        .gap(12.0)
        .center_y()
        .child(text(summary).font(SMALL).color(u.muted).grow(1.0).min_w(0.0).wrap())
        .child(actions)
}

fn megabytes(bytes: u64) -> String {
    let mb = bytes as f64 / (1024.0 * 1024.0);
    if mb < 0.1 && bytes > 0 { "0.1 MB".to_string() } else { format!("{mb:.1} MB") }
}

fn credits(u: &Ui) -> El {
    col()
        .key("perf-complock-credits")
        .w_full()
        .gap(8.0)
        .child(text(tr("About CompLock")).font(H2).color(u.ink))
        .child(
            text(fill(
                tr("CompLock is made by {}. Sigil downloads its files from deadlockconfig.com when you apply or update, checks each one against CompLock's signed list, and never bundles or hosts them. The FPS numbers are CompLock's own measurements, not Sigil's."),
                &[core::AUTHORS],
            ))
            .font(BODY)
            .color(u.prose)
            .wrap(),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(link(u, "perf-complock-credit-site", "deadlockconfig.com", core::SITE))
                .child(link(u, "perf-complock-credit-kofi", tr("Ko-fi"), core::KOFI))
                .child(link(u, "perf-complock-changelog", tr("Changelog"), core::CHANGELOG))
                .child(link(u, "perf-complock-benchmarks", tr("Benchmarks"), core::BENCHMARKS)),
        )
}

// --- the confirm ------------------------------------------------------------------

pub fn dialog(s: &State, u: &Ui) -> Option<El> {
    let page = &s.performance.complock;
    let ask = page.ask.clone()?;
    let (title, lines, confirm): (String, Vec<String>, El) = match ask {
        Ask::Apply => {
            let manifest = page.manifest()?;
            let pick = page.selection()?;
            let plan = core::plan(manifest, &pick);
            let mut lines = vec![fill(
                tr("Downloads {} from deadlockconfig.com, checks every file against CompLock's signed list, and installs {} mods into free addon slots. Your own mods stay where they are."),
                &[&megabytes(plan.download_size()), &plan.paks.len().to_string()],
            )];
            if plan.writes_gameinfo() {
                let replaces = match super::applied(s) {
                    Some(Applied::Config { id, .. }) if id != core::ID => {
                        deadlock_core::performance::catalog::config(id).map(|d| fill(tr(" Replaces {}."), &[d.name]))
                    }
                    _ => None,
                };
                lines.push(format!(
                    "{}{}",
                    tr("Writes CompLock's gameinfo.gi settings. Turn off puts the stock values back."),
                    replaces.unwrap_or_default()
                ));
            }
            if pick.on.iter().filter_map(|id| manifest.part(id)).any(|p| p.warn.is_some()) {
                lines.push(tr("Some parts you picked carry a warning from CompLock; read them on the page.").to_string());
            }
            lines.push(tr("Takes effect the next time you start the game.").to_string());
            (
                if page.state().is_some() { tr("Apply CompLock changes?") } else { tr("Apply CompLock?") }.to_string(),
                lines,
                u.action(tr("Apply"), ActionKind::Primary)
                    .key("perf-complock-confirm-apply")
                    .cursor(rune::Cursor::Pointer)
                    .on_press(start_apply),
            )
        }
        Ask::TurnOff => (
            tr("Turn off CompLock?").to_string(),
            vec![
                tr("Moves every CompLock mod Sigil installed to the trash and puts the stock gameinfo.gi values back.").to_string(),
                tr("Your other mods and settings stay.").to_string(),
            ],
            u.action(tr("Turn off"), ActionKind::Primary)
                .key("perf-complock-confirm-off")
                .cursor(rune::Cursor::Pointer)
                .on_press(start_turn_off),
        ),
    };
    let mut body = col().w_full().gap(8.0).child(text(title.clone()).font(H1).color(u.ink));
    for line in lines {
        body = body.child(text(line).font(BODY).color(u.muted).wrap());
    }
    let dismiss = |st: &mut State| st.performance.complock.ask = None;
    body = body.child(el().h(12.0)).child(
        row()
            .w_full()
            .gap(8.0)
            .child(spacer())
            .child(u.action(tr("Cancel"), ActionKind::Ghost).cursor(rune::Cursor::Pointer).on_press(dismiss))
            .child(confirm),
    );
    Some(
        u.dialog_shell()
            .key("perf-complock-dialog")
            .role("dialog")
            .label(title)
            .w(480.0)
            .padding(24.0)
            .modal(true, dismiss)
            .on_key(move |st: &mut State, ev: &rune::KeyEvent, _| {
                if ev.key == rune::Key::Escape {
                    dismiss(st);
                    true
                } else {
                    false
                }
            })
            .child(body),
    )
}

// --- demo -------------------------------------------------------------------------

pub mod demo {
    //! A stand-in list for the scenes, shaped like CompLock's. The FPS numbers are the ones
    //! CompLock publishes; the files are placeholders and are never downloaded.

    use deadlock_core::complock::Manifest;
    use serde_json::json;

    fn file(num: u16, seed: char) -> serde_json::Value {
        let sha: String = std::iter::repeat_n(seed, 64).collect();
        json!({"num": num, "title": "", "parts": [{
            "name": format!("pak{num:02}_dir.vpk"), "size": 1_000_000 * num as u64, "crc": 1,
            "sha256": sha, "csize": 400_000 * num as u64,
            "url": format!("/dl/pack/demo.{}.z", &sha[..10]),
        }]})
    }

    pub fn manifest() -> Manifest {
        let value = json!({
            "game": "6860",
            "revision": 1,
            "group": [
                {"id": "engine", "title": "Engine fixes", "text": "Less work per frame."},
                {"id": "effects", "title": "Effects and map", "text": "Less to draw."},
                {"id": "physics", "title": "Physics", "text": "Less to simulate."},
                {"id": "visibility", "title": "Visibility", "text": "Easier to read in a fight."}
            ],
            "base": [
                {"id": "hud", "title": "HUD++", "avg": "+7.9%", "low": "+8.1%", "vs": "over the stock HUD",
                 "text": "A lighter HUD with cooldowns in seconds, team souls and boss timers.",
                 "by": "By HoppCX and jcStani", "pak": "hud.vpk", "choice_label": "Damage numbers",
                 "variants": {"nodamage": "hud_nodamage.vpk"},
                 "choice": [
                    {"id": "vanilla", "title": "Vanilla"},
                    {"id": "cumulative", "title": "Cumulative", "avg": "+1.8%", "low": "+3.0%", "default": true},
                    {"id": "hidden", "title": "Hidden", "avg": "+2.8%", "low": "+5.4%", "flag": "nodamage"}
                 ], "updated": {"date": "2026-12-10"}},
                {"id": "gameinfo", "title": "gameinfo.gi", "avg": "+16.3%", "low": "+14.3%",
                 "vs": "over the stock gameinfo.gi", "text": "CompLock's engine settings.", "by": "By HoppCX",
                 "fov": {"cvar": "r_aspectratio", "default": "2.15", "from": 1.85, "to": 2.6, "by": 0.05},
                 "updated": {"date": "2026-11-19"}}
            ],
            "option": [
                {"id": "soundcap", "group": "engine", "title": "Sound stack update cap", "avg": "+9.7%", "low": "+11.1%",
                 "by": "By HoppCX", "pak": "soundcap.vpk", "on": true,
                 "text": "Sounds update about 60 times a second instead of every frame.", "updated": {"date": "2026-11-08"}},
                {"id": "particles", "group": "effects", "title": "Particle Pruning", "by": "By HoppCX and jcStani", "on": true,
                 "text": "Effects keep their shapes and warnings, without glow, smoke and sparks.",
                 "choice": [
                    {"id": "stock", "title": "Stock tracers", "avg": "+7.7%", "low": "+5.1%", "pak": "pp_stock.vpk", "default": true},
                    {"id": "reduced", "title": "Reduced tracers", "avg": "+9.3%", "low": "+6.3%", "pak": "pp.vpk"}
                 ], "updated": {"date": "2026-11-23"}},
                {"id": "lowdetailmap", "group": "effects", "title": "Low detail map", "avg": "+3.8%", "low": "\u{b1}0%",
                 "by": "By jcStani", "pak": "ldm.vpk", "text": "Map textures and materials swapped for low-detail versions.",
                 "updated": {"date": "2026-12-11"}},
                {"id": "cloth", "group": "physics", "title": "Cloth simulation off", "avg": "+2.8%", "low": "+3.4%",
                 "by": "By HoppCX", "pak": "cloth.vpk", "text": "Coats, capes and skirts removed from the heroes that have them.",
                 "warn": "Not compatible with other mods that replace hero models.", "updated": {"date": "2026-12-11"}},
                {"id": "ragdolls", "group": "physics", "title": "Ragdolls off", "avg": "+2.6%", "low": "\u{b1}0%",
                 "text": "Heroes and troopers do not ragdoll when they die.", "gameinfo": {"cl_disable_ragdolls": "true"},
                 "updated": {"date": "2026-11-22"}},
                {"id": "hpbars", "group": "visibility", "title": "jcStani's HP Bars", "by": "By jcStani", "pak": "hp.vpk",
                 "text": "Flat hero health bars, blue for allies and yellow for enemies.", "updated": {"date": "2026-11-26"}}
            ],
            "files": {
                "hud.vpk": file(1, 'a'), "hud_nodamage.vpk": file(1, 'b'), "pp_stock.vpk": file(2, 'c'),
                "pp.vpk": file(2, 'd'), "soundcap.vpk": file(3, 'e'), "ldm.vpk": file(6, 'f'),
                "cloth.vpk": file(7, '1'), "hp.vpk": file(5, '2')
            }
        });
        Manifest::parse(&serde_json::to_vec(&value).expect("demo list")).expect("demo list parses")
    }
}

/// Scene setup: CompLock's page, optionally applied with an update waiting.
pub fn scene(s: &mut State, name: &str) {
    let manifest = demo::manifest();
    s.performance.complock.disk = Some(Disk { cached: Some(manifest.clone()), ..Disk::default() });
    match name {
        "performance-complock" => s.performance.complock.open = true,
        "performance-complock-on" | "performance-complock-card" => {
            let mut pick = manifest.default_selection();
            pick.set("cloth", true);
            pick.choices.insert("particles".into(), "reduced".into());
            s.performance.complock.pick = Some(pick);
            start_apply(s);
            s.performance.complock.message = None;
            if let Some(disk) = s.performance.complock.disk.as_mut()
                && let Some(state) = disk.state.as_mut()
            {
                // An older revision with a different HUD++: an update is waiting.
                state.revision = 0;
                state.version = "2026-12-04".into();
                if let Some(hud) = state.paks.iter_mut().find(|p| p.part == "hud") {
                    hud.sha256 = "0".repeat(64);
                }
            }
            s.performance.complock.changes = vec!["HUD++".into()];
            s.performance.complock.open = name == "performance-complock-on";
        }
        "performance-complock-apply" => {
            s.performance.complock.open = true;
            s.performance.complock.ask = Some(Ask::Apply);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st() -> State {
        let mut s = State::default();
        super::super::scene(&mut s, "performance");
        scene(&mut s, "performance-complock");
        s
    }

    #[test]
    fn the_page_starts_from_complocks_own_pack() {
        let s = st();
        let pick = s.performance.complock.selection().unwrap();
        assert!(pick.is_on("hud") && pick.is_on("gameinfo") && pick.is_on("soundcap") && pick.is_on("particles"));
        assert!(!pick.is_on("cloth"));
        assert_eq!(pick.fov.as_deref(), Some("2.15"));
    }

    #[test]
    fn switches_variants_and_the_field_of_view_change_the_pick_only() {
        let mut s = st();
        toggle(&mut s, "cloth");
        choose(&mut s, "hud", "hidden");
        step_fov(&mut s, 1);
        let pick = s.performance.complock.selection().unwrap();
        assert!(pick.is_on("cloth"));
        assert_eq!(pick.choices["hud"], "hidden");
        assert_eq!(pick.fov.as_deref(), Some("2.20"));
        for _ in 0..40 {
            step_fov(&mut s, -1);
        }
        assert_eq!(s.performance.complock.selection().unwrap().fov.as_deref(), Some(core::FOV_STOCK));
        assert!(s.performance.complock.state().is_none(), "nothing applied by picking");
    }

    #[test]
    fn apply_then_edit_then_turn_off_in_the_demo() {
        let mut s = st();
        ask(&mut s, Ask::Apply);
        assert!(dialog(&s, &Ui::new()).is_some());
        start_apply(&mut s);
        let state = s.performance.complock.state().cloned().expect("applied");
        assert_eq!(state.paks.len(), 3);
        assert!(!s.performance.complock.edited());
        toggle(&mut s, "lowdetailmap");
        assert!(s.performance.complock.edited());
        start_turn_off(&mut s);
        assert!(s.performance.complock.state().is_none());
    }

    #[test]
    fn fov_labels_read_as_degrees() {
        assert_eq!(fov_label("2.15"), "116\u{b0} (2.15)");
        assert_eq!(fov_label("0"), "Stock (106\u{b0})");
    }
}
