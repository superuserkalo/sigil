//! Compare a config with another, with what is on now, or with stock, as a diff from the first
//! to the second (the same view as "What this config changed"). A row's Compare picks the first;
//! a short list picks the second.

use deadlock_core::performance::in_file::{self, DiffLine, FileChange};
use deadlock_core::performance::video;
use rune::{El, col, row, text};

use crate::app::State;
use crate::icons;
use crate::screens::settings::i18n::fill;
use crate::ui::{ActionKind, BODY, H1, H2, Ui};

use super::{Applied, Status, applied, catalog, config, diff, options_for, status, tr};

/// The other side of a comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Side {
    Config(String),
    /// What the files hold now.
    Applied,
    /// Valve's files: nothing set.
    Stock,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compare {
    pub a: String,
    /// `None` while the second side is being picked.
    pub b: Option<Side>,
}

/// Start a comparison from config `id`: the picker opens.
pub fn pick(st: &mut State, id: &str) {
    st.performance.compare = Some(Compare { a: id.to_string(), b: None });
}

fn choose(st: &mut State, side: Side) {
    if let Some(compare) = st.performance.compare.as_mut() {
        compare.b = Some(side);
    }
}

fn name(s: &State, side: &Side) -> String {
    match side {
        Side::Config(id) => config(s, id).map(|c| c.name().to_string()).unwrap_or_else(|| id.clone()),
        Side::Applied => match applied(s) {
            Some(Applied::Config { id, .. }) => fill(
                tr("On now ({})"),
                &[catalog::config(id).map(|d| d.name).unwrap_or(id.as_str())],
            ),
            _ => tr("On now").to_string(),
        },
        Side::Stock => tr("Stock").to_string(),
    }
}

/// Every gameinfo.gi setting a side writes, as the file would hold it, and its video.txt
/// settings (`setting.<key>`).
pub fn changes(s: &State, side: &Side) -> (Vec<FileChange>, Vec<FileChange>) {
    let setting = |key: &str, now: &str| FileChange {
        section: "ConVars".into(),
        key: format!("setting.{key}"),
        stock: None,
        now: Some(now.to_string()),
    };
    match side {
        Side::Config(id) => {
            let Some(config) = config(s, id) else {
                return (Vec::new(), Vec::new());
            };
            let stock = status(s)
                .filter(|status| status.applied == Applied::None)
                .map(|status| &status.values);
            let game = s.performance.catalog.as_ref().and_then(|c| c.game.as_deref());
            let options = options_for(s, config);
            let videos = config
                .video(options.video.as_deref())
                .map(|set| set.settings.iter().map(|(k, v)| setting(k, v)).collect())
                .unwrap_or_default();
            (in_file::preview(config, &options, stock, game), videos)
        }
        Side::Applied => match status(s) {
            Some(status) => (
                status.changes.clone(),
                status
                    .video
                    .iter()
                    .flat_map(|record| record.written.iter().map(|(k, v)| setting(k, v)))
                    .collect(),
            ),
            None => (Vec::new(), Vec::new()),
        },
        Side::Stock => (Vec::new(), Vec::new()),
    }
}

/// A diff's lines with their tooltips: Valve's description for a gameinfo.gi convar, the
/// settings menu's name for a video.txt setting, nothing otherwise.
fn tipped(s: &State, lines: Vec<DiffLine>, video_file: bool) -> Vec<(DiffLine, Option<String>)> {
    let game = s.performance.catalog.as_ref().and_then(|c| c.game.as_deref());
    lines
        .into_iter()
        .map(|line| {
            let name = diff::setting(&line).to_string();
            let tip = if video_file {
                video::label(name.trim_start_matches("setting.")).map(str::to_string)
            } else {
                game.and_then(|g| g.info(&name)).and_then(|info| info.tooltip())
            };
            (line, tip)
        })
        .collect()
}

/// "What this config changed": the files on disk against stock, as a diff.
pub fn applied_diff(s: &State, u: &Ui, status: &Status) -> El {
    let gameinfo = in_file::diff(&status.changes);
    let mut video_lines = Vec::new();
    if let Some(record) = &status.video {
        for (key, new) in &record.written {
            if let Some(Some(old)) = record.original.get(key) {
                video_lines.push(DiffLine::Removed(format!("setting.{key} {old}")));
            }
            video_lines.push(DiffLine::Added(format!("setting.{key} {new}")));
        }
    }
    col()
        .w_full()
        .gap(8.0)
        .child(text(tr("What this config changed")).font(H2).color(u.ink))
        .child(diff::view(
            u,
            "perf-changes",
            &[
                diff::File { name: "gameinfo.gi", lines: tipped(s, gameinfo, false) },
                diff::File { name: "video.txt", lines: tipped(s, video_lines, true) },
            ],
        ))
}

/// The picker for the second side, as a dialog.
pub fn dialog(s: &State, u: &Ui) -> Option<El> {
    let compare = s.performance.compare.as_ref().filter(|c| c.b.is_none())?;
    let first = name(s, &Side::Config(compare.a.clone()));
    let mut options: Vec<(String, String, String, Side)> = Vec::new();
    let on = match applied(s) {
        Some(Applied::Config { id, .. }) => Some(id.clone()),
        _ => None,
    };
    if on.as_deref().is_some_and(|id| id != compare.a) {
        options.push((
            "perf-compare-applied".into(),
            name(s, &Side::Applied),
            tr("What gameinfo.gi holds now").into(),
            Side::Applied,
        ));
    }
    options.push((
        "perf-compare-stock".into(),
        tr("Stock").into(),
        tr("The game as Valve ships it").into(),
        Side::Stock,
    ));
    if let Some(catalog) = &s.performance.catalog {
        for other in catalog.configs.iter().filter(|c| c.id() != compare.a) {
            options.push((
                format!("perf-compare-{}", other.id()),
                other.name().to_string(),
                format!("{} · {}", tr(other.tier().label()), other.quality().line()),
                Side::Config(other.id().to_string()),
            ));
        }
    }
    let mut list = col().w_full();
    for (key, title, line, side) in options {
        list = list.child(
            u.option_row(&key, &title, &line)
                .on_press(move |st: &mut State| choose(st, side.clone())),
        );
    }
    let close = |st: &mut State| st.performance.compare = None;
    Some(
        u.dialog_shell()
            .key("perf-compare-pick")
            .role("dialog")
            .label(tr("Compare with"))
            .w(520.0)
            .padding(24.0)
            .modal(true, close)
            .child(
                col()
                    .w_full()
                    .gap(8.0)
                    .child(text(fill(tr("Compare {} with"), &[&first])).font(H1).color(u.ink))
                    .child(
                        u.scroll_area(
                            col()
                                .key("perf-compare-pick-scroll")
                                .w_full()
                                .max_h(420.0)
                                .scroll(rune::ScrollSpec { stick_bottom: false })
                                .child(list),
                        ),
                    )
                    .child(
                        row().w_full().pt(8.0).justify_end().child(
                            u.action(tr("Cancel"), ActionKind::Ghost)
                                .cursor(rune::Cursor::Pointer)
                                .on_press(close),
                        ),
                    ),
            ),
    )
}

/// The comparison page: a diff from the first side to the second.
pub fn view(s: &State, u: &Ui, compare: &Compare, b: &Side) -> El {
    let a_side = Side::Config(compare.a.clone());
    let (a_name, b_name) = (name(s, &a_side), name(s, b));
    let (a_game, a_video) = changes(s, &a_side);
    let (b_game, b_video) = changes(s, b);
    let back = row().w_full().h(32.0).center_y().child(
        u.pressable_block(
            row()
                .key("perf-compare-back")
                .h(28.0)
                .pl(6.0)
                .pr(8.0)
                .ml(-6.0)
                .gap(6.0)
                .center_y()
                .radius(crate::ui::r(4.0))
                .focusable(true)
                .role("button")
                .label(tr("Back to Performance")),
        )
        .on_press(|st: &mut State| st.performance.compare = None)
        .child(rune::icon(&icons::ARROW_LEFT, 14.0).color(u.muted).a11y_hidden())
        .child(text(tr("Performance")).font(BODY).color(u.muted).a11y_hidden()),
    );
    let files = [
        diff::File { name: "gameinfo.gi", lines: tipped(s, in_file::compare(&a_game, &b_game), false) },
        diff::File { name: "video.txt", lines: tipped(s, in_file::compare(&a_video, &b_video), true) },
    ];
    let mut page = super::page("perf-compare-page").child(
        col()
            .w_full()
            .gap(4.0)
            .child(back)
            .child(text(fill(tr("{} to {}"), &[&a_name, &b_name])).font(H1).color(u.ink)),
    );
    if files.iter().all(|file| file.lines.is_empty()) {
        page = page.child(text(tr("No differences.")).font(BODY).color(u.muted));
    } else {
        page = page.child(diff::view(u, "perf-compare-diff", &files));
    }
    page
}
