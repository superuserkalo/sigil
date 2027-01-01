//! The archive picker for an archive that holds several `pakNN_dir.vpk` files (a model and its
//! voice pack, a HUD in parts), Grimoire's multi-file install (MIT).
//!
//! The parts of one mod are all checked by default; the player unchecks what they do not want and
//! sets the order with the arrows. An archive that holds versions of one mod (four cuts of the same
//! map, two looks of one jacket) lists them under Version, one picked, with everything else off
//! under Extras: installing all of them put copies of the same files on top of each other
//! (`deadlock_core::install::start_unchecked`). The press on Install is the approval: core's `install_vpks` plans and
//! writes each checked file in that order, the first into the lowest free slot, so it wins where
//! two of them change the same file. It stops at the first failure and keeps what went in. Each
//! installed slot gets a library entry, as a single-file install does, so Installed groups them
//! into one card whose files can be on together.

use std::collections::BTreeSet;
use std::path::PathBuf;

use rune::{Color, El, col, row, spacer, text};

use super::*;
use crate::screens::settings::i18n::{fill, tr};

/// The tallest the file list gets before it scrolls: the dialog then fits the smallest window.
const LIST_H: f32 = 400.0;
/// How many files fit in it without a scroll bar.
const FITS: usize = 6;

/// What the multi-file worker reports.
pub struct Done {
    /// Slots that were to land on but stayed off for the mod safety gate, with its findings.
    pub gated: Vec<(u16, Vec<String>)>,
    pub slots: Vec<u16>,
    pub error: Option<String>,
}

/// The paths to install, in order: the archive's list without the unchecked ones.
pub fn chosen(vpks: &[VpkChoice], unchecked: &BTreeSet<String>) -> Vec<String> {
    vpks.iter().filter(|c| !unchecked.contains(&c.path)).map(|c| c.path.clone()).collect()
}

/// `vpks` with the file at `index` one place up or down. Unchanged at either end.
pub fn nudge(vpks: &mut [VpkChoice], index: usize, up: bool) {
    let to = if up { index.checked_sub(1) } else { Some(index + 1) };
    if let Some(to) = to
        && to < vpks.len()
        && index < vpks.len()
    {
        vpks.swap(index, to);
    }
}

/// Press a file: a part or an extra goes on or off; a version takes the place of the other
/// versions, and a second press leaves them all off (for the extras alone).
pub fn toggle(vpks: &[VpkChoice], unchecked: &mut BTreeSet<String>, path: &str) {
    if !unchecked.remove(path) {
        unchecked.insert(path.to_string());
        return;
    }
    let Some(group) = vpks.iter().find(|c| c.path == path).and_then(|c| c.version_of) else { return };
    unchecked.extend(vpks.iter().filter(|c| c.version_of == Some(group) && c.path != path).map(|c| c.path.clone()));
}

/// The round mark of a version row.
fn version_mark(u: &Ui, on: bool) -> El {
    let ring = el().w(16.0).h(16.0).radius(8.0).center().border(1.5, if on { u.accent } else { u.hair_strong });
    if on { ring.child(el().w(8.0).h(8.0).radius(4.0).fill(u.accent)) } else { ring }
}

/// The picker inside the install dialog. `None` unless the archive holds several files.
pub fn picker(s: &State, u: &Ui) -> Option<El> {
    let v = &s.install;
    if v.vpks.len() < 2 {
        return None;
    }
    // Versions first, then what can go beside them. Without versions the archive is one list.
    let versions = v.vpks.iter().any(|c| c.version_of.is_some());
    let mut order: Vec<usize> = (0..v.vpks.len()).collect();
    order.sort_by_key(|&index| v.vpks[index].version_of.unwrap_or(usize::MAX));
    let labels = deadlock_core::install::choice_labels(&v.vpks);
    let heading = |words: &'static str, hint: Option<&'static str>, first: bool| {
        let r = row().w_full().center_y().mb(4.0).mt(if first { 0.0 } else { 12.0 }).child(label(u, words)).child(spacer());
        r.children(hint.map(|hint| text(hint).font(SMALL).color(u.faint)))
    };
    let mut c = col().w_full().gap(4.0);
    let mut shown: Option<Option<usize>> = None;
    let count = v.vpks.len();
    for index in order {
        let choice = &v.vpks[index];
        if shown != Some(choice.version_of) {
            let first = shown.is_none();
            c = c.child(match choice.version_of {
                Some(_) => heading(tr("Version"), None, first),
                None if versions => heading(tr("Extras"), None, first),
                None => heading(tr("Files in this archive"), Some(tr("Higher in the list wins")), first),
            });
            shown = Some(choice.version_of);
        }
        let path = choice.path.clone();
        let on = !v.unchecked.contains(&path);
        let version = choice.version_of.is_some();
        let pressed = path.clone();
        let mut detail = crate::model::format_size(choice.bytes);
        if choice.chunks > 0 {
            detail = format!("{detail} · {}", plural(choice.chunks, "chunk", "chunks"));
        }
        let mut line = row()
            .key(format!("vpk-choice-{}", choice.name()))
            .w_full()
            .min_h(44.0)
            .px(10.0)
            .py(6.0)
            .gap(10.0)
            .center_y()
            .radius(crate::ui::r(8.0))
            .fill(if on { u.accent.alpha(0.06) } else { Color::WHITE.alpha(0.02) })
            .border(1.0, if on { u.accent.alpha(0.4) } else { u.hair_strong })
            .child(
                row()
                    .key(format!("vpk-check-{}", choice.name()))
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(10.0)
                    .center_y()
                    .focusable(true)
                    .role(if version { "radio" } else { "checkbox" })
                    .checked(on)
                    .label(fill(tr("Install {}"), &[&labels[index]]))
                    .cursor(rune::Cursor::Pointer)
                    .on_press(move |st: &mut State| {
                        let install = &mut st.install;
                        toggle(&install.vpks, &mut install.unchecked, &pressed);
                    })
                    .child(if version { version_mark(u, on) } else { crate::screens::installed::check_box_el(u, on) })
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(2.0)
                            .child(text(labels[index].clone()).font(BODY).color(if on { u.ink } else { u.muted }).truncate())
                            .child(text(detail).font(SMALL).color(u.muted)),
                    ),
            );
        // With versions the author's numbers are the order.
        for (up, glyph, words) in [(true, &icons::ARROW_UP, tr("Load earlier")), (false, &ARROW_DOWN, tr("Load later"))].into_iter().filter(|_| !versions) {
            let end = if up { index == 0 } else { index + 1 == count };
            let mut b = u
                .icon_button(glyph, words)
                .key(format!("vpk-{}-{}", if up { "up" } else { "down" }, choice.name()));
            b = if end {
                u.off(b, true)
            } else {
                b.cursor(rune::Cursor::Pointer).on_press(move |st: &mut State| nudge(&mut st.install.vpks, index, up))
            };
            line = line.child(b);
        }
        c = c.child(line);
    }
    // A long list scrolls inside the dialog, so its title and Install stay on screen.
    let gutter = if count > FITS { crate::ui::SCROLL_GUTTER } else { 0.0 };
    Some(u.scroll_area(col().key("vpk-list").w_full().max_h(LIST_H).pr(gutter).scroll(ScrollSpec { stick_bottom: false }).child(c)))
}

/// The dialog's one action while files are picked.
pub fn install_button(s: &State, u: &Ui) -> El {
    let v = &s.install;
    let busy = v.multi.is_running();
    let picked = chosen(&v.vpks, &v.unchecked).len();
    let ready = picked > 0 && !busy && s.game_detected;
    let words = if busy {
        tr("Installing").to_string()
    } else if picked == 1 {
        tr("Install 1 file").to_string()
    } else {
        fill(tr("Install {} files"), &[&picked.to_string()])
    };
    u.off(u.icon_action(&icons::DOWNLOAD, &words, ActionKind::Primary).key("vpk-install").cursor(rune::Cursor::Pointer), !ready).on_press(start)
}

/// Install the checked files on a worker. The press is the approval.
pub fn start(st: &mut State) {
    if st.install.multi.is_running() {
        return;
    }
    if crate::screens::settings::watch::refuse_while_running(st) {
        return;
    }
    let paths = chosen(&st.install.vpks, &st.install.unchecked);
    if paths.is_empty() {
        return;
    }
    let Some(game_root) = st.game_root.clone() else {
        st.install.log = Some(tr("Set the game folder in Settings to install.").to_string());
        st.install.tone = Tone::Bad;
        return;
    };
    let card = card_by_id(st, st.install.mod_id);
    let work = Work {
        target: st.install.target.trim().to_string(),
        one_click: st.install.one_click,
        mod_id: st.install.mod_id,
        name: st.install.label.trim().to_string(),
        author: card.map(|c| c.author.clone()).filter(|a| !a.is_empty()),
        thumbnail: card.and_then(|c| c.thumbnail_url.clone()),
        game_root,
        workspace: crate::data::workspace_dir(),
        library: deadlock_core::import::library_path(&crate::data::data_dir()),
        land_disabled: st.prefs.land_disabled,
        paths,
        allow_risky_once: st.install.allow_risky_once,
    };
    st.install.log = None;
    st.install.multi.start(st.wake.clone(), move || Ok(install(work)));
}

struct Work {
    target: String,
    one_click: bool,
    mod_id: u64,
    name: String,
    author: Option<String>,
    thumbnail: Option<String>,
    game_root: PathBuf,
    workspace: PathBuf,
    library: PathBuf,
    land_disabled: bool,
    paths: Vec<String>,
    allow_risky_once: bool,
}

fn install(work: Work) -> Done {
    use deadlock_core::install::{ApplyOptions, InstallRequest, PlanOptions, install_vpks};
    let request = match InstallRequest::new(work.target.clone(), work.workspace.clone()) {
        Ok(request) => request.with_one_click(work.one_click),
        Err(error) => return Done { slots: Vec::new(), gated: Vec::new(), error: Some(error.to_string()) },
    };
    let options = PlanOptions {
        game_root: Some(work.game_root.clone()),
        allow_risky_once: work.allow_risky_once,
        ..Default::default()
    };
    // Written switched off; those that should land on go on once the safety scan passes.
    let result = install_vpks(&request, &work.paths, &options, ApplyOptions { land_disabled: true }, true);
    let mut slots = Vec::new();
    let mut gated = Vec::new();
    for (plan, record) in &result.installed {
        slots.push(plan.slot);
        let size_bytes = std::fs::metadata(&record.target).map(|m| m.len()).unwrap_or(0);
        if !work.land_disabled
            && let Some(findings) = crate::screens::installed::safety_gate::land_checked(
                &work.game_root,
                plan.slot,
                &record.target,
                (work.mod_id > 0).then_some(work.mod_id),
            )
        {
            gated.push((plan.slot, findings));
        }
        let meta = deadlock_core::import::ModMeta {
            slot: plan.slot,
            size_bytes,
            name: work.name.clone(),
            author: work.author.clone(),
            thumbnail_url: work.thumbnail.clone(),
            gamebanana_id: (work.mod_id > 0).then_some(work.mod_id),
            source: "browse".to_string(),
            recorded_at: String::new(),
        };
        if !work.name.is_empty() {
            let _ = deadlock_core::import::record_meta(&work.library, meta.clone());
            let _ = deadlock_core::import::remember_in_archive(
                &work.library,
                &[deadlock_core::import::ArchivedMeta::from_meta(
                    meta.clone(),
                    Some(record.entry.vpk_sha256.clone()),
                )],
            );
        }
        crate::screens::settings::tools::imprint_after_install(&work.game_root, plan.slot, &meta);
    }
    Done { slots, gated, error: result.error.map(|e| e.to_string()) }
}

/// Take the worker's result: say what went in, rescan, and carry on with a collection.
pub fn poll(st: &mut State) -> bool {
    let Some(result) = st.install.multi.try_take() else {
        return false;
    };
    let done = result.unwrap_or_else(|error| Done { slots: Vec::new(), gated: Vec::new(), error: Some(error) });
    let name = st.install.label.clone();
    crate::screens::settings::product::install_done(st, Some(st.install.mod_id), done.error.as_deref().filter(|_| done.slots.is_empty()));
    if !done.slots.is_empty() {
        st.installed.library = deadlock_core::import::read_library(&deadlock_core::import::library_path(
            &crate::data::data_dir(),
        ))
        .unwrap_or_default();
        st.installed.library_sig = None;
        crate::data::scan_addons_now(st);
        super::quick::refresh_owned(st);
    }
    for (slot, findings) in done.gated.clone() {
        crate::screens::installed::safety_gate::landed_off(st, slot, &name, findings);
    }
    let slots = done.slots.iter().map(|s| format!("{s:02}")).collect::<Vec<_>>().join(", ");
    match done.error {
        None => {
            st.install.open = false;
            crate::notify::push(
                st,
                crate::notify::Notice::success(fill(tr("Installed {} files of {}"), &[&done.slots.len().to_string(), &name]))
                    .detail(fill(tr("Slots {}."), &[&slots]))
                    .action(tr("Open Installed"), |st: &mut State| st.go(Screen::Installed)),
            );
            after_install(st, false, true, false);
        }
        // A skeleton or gameplay data stopped it: the files already in stay in, and the
        // answer installs the rest.
        Some(error) if crate::screens::install_ask::install_ask_of(&error) && st.install_ask.is_none() => {
            let installed: Vec<String> = chosen(&st.install.vpks, &st.install.unchecked).into_iter().take(done.slots.len()).collect();
            st.install.unchecked.extend(installed);
            crate::screens::install_ask::offer(st, &name, &error, crate::screens::install_ask::Retry::Multi);
        }
        Some(error) => {
            st.install.log = Some(if done.slots.is_empty() {
                error.clone()
            } else {
                fill(tr("Installed {} files, then stopped: {}"), &[&done.slots.len().to_string(), &error])
            });
            st.install.tone = Tone::Bad;
            crate::notify::push(st, crate::notify::Notice::warning(fill(tr("{} was not installed"), &[&name])).detail(error));
        }
    }
    true
}

/// Lucide arrow-down (ISC), drawn like `icons.rs`.
static ARROW_DOWN: rune::Icon = rune::Icon {
    name: "sigil-vpk-arrow-down",
    view: 24.0,
    body: r#"<g fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14"/><path d="m19 12-7 7-7-7"/></g>"#,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(path: &str) -> VpkChoice {
        VpkChoice { path: path.to_string(), bytes: 1, ..Default::default() }
    }

    #[test]
    fn every_file_is_checked_until_unchecked() {
        let vpks = vec![choice("a/pak01_dir.vpk"), choice("b/pak01_dir.vpk"), choice("pak02_dir.vpk")];
        assert_eq!(chosen(&vpks, &BTreeSet::new()).len(), 3);
        let unchecked: BTreeSet<String> = ["b/pak01_dir.vpk".to_string()].into_iter().collect();
        assert_eq!(chosen(&vpks, &unchecked), vec!["a/pak01_dir.vpk".to_string(), "pak02_dir.vpk".to_string()]);
    }

    #[test]
    fn a_version_takes_the_place_of_the_other_and_extras_go_on_by_themselves() {
        let mut vpks = vec![choice("main/pak01_dir.vpk"), choice("lite/pak01_dir.vpk"), choice("sky/pak04_dir.vpk")];
        vpks[0].version_of = Some(0);
        vpks[1].version_of = Some(0);
        let mut off = deadlock_core::install::start_unchecked(&vpks);
        assert_eq!(chosen(&vpks, &off), vec!["main/pak01_dir.vpk"], "one press installs one working version");
        toggle(&vpks, &mut off, "lite/pak01_dir.vpk");
        assert_eq!(chosen(&vpks, &off), vec!["lite/pak01_dir.vpk"]);
        toggle(&vpks, &mut off, "sky/pak04_dir.vpk");
        assert_eq!(chosen(&vpks, &off), vec!["lite/pak01_dir.vpk", "sky/pak04_dir.vpk"]);
        toggle(&vpks, &mut off, "lite/pak01_dir.vpk");
        assert_eq!(chosen(&vpks, &off), vec!["sky/pak04_dir.vpk"], "the extras alone");
    }

    #[test]
    fn the_order_is_the_install_order() {
        let mut vpks = vec![choice("one"), choice("two"), choice("three")];
        nudge(&mut vpks, 2, true);
        assert_eq!(chosen(&vpks, &BTreeSet::new()), vec!["one", "three", "two"]);
        nudge(&mut vpks, 0, true);
        assert_eq!(vpks[0].path, "one", "the first cannot go up");
        nudge(&mut vpks, 2, false);
        assert_eq!(vpks[2].path, "two", "the last cannot go down");
    }
}
