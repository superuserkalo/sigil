//! Proof the config is in effect, for the player: what the config changed, read from
//! `gameinfo.gi` (stock value, new value, grouped by area), and a few settings to look up in the
//! game's console with the value to expect.
//!
//! Sigil cannot see inside the running game. It could read `console.log` (written with
//! `-condebug`), but the game prints a convar's value there only when someone types its name, so
//! an automatic check would need Sigil to add lines to `autoexec.cfg` and to trust a console
//! output format no one has checked on a real install. It is left out until that is checked.

use deadlock_core::performance::in_file::{Area, Check, FileChange};
use rune::{El, col, icon, row, text};

use crate::app::State;
use crate::icons;
use crate::screens::settings::i18n::fill;
use crate::ui::{BODY, BODY_MED, H2, MONO, SMALL, SMALL_NUM, Ui};

use super::tr;

/// "Check in game": how to open the console and what to type. Empty when no setting qualifies.
pub fn check_in_game(u: &Ui, checks: &[Check]) -> Option<El> {
    if checks.is_empty() {
        return None;
    }
    let mut lines = col().w_full().border_sides([1.0, 0.0, 0.0, 0.0], u.hair);
    for check in checks {
        lines = lines.child(
            row()
                .key(format!("perf-check-{}", check.key))
                .w_full()
                .h(36.0)
                .gap(16.0)
                .center_y()
                .border_sides([0.0, 0.0, 1.0, 0.0], u.hair)
                .child(text(check.key.clone()).font(MONO).color(u.ink).w(320.0).truncate())
                .child(
                    text(fill(tr("should print {}"), &[&check.expected]))
                        .font(SMALL)
                        .color(u.muted)
                        .truncate(),
                ),
        );
    }
    Some(
        col()
            .key("perf-check-in-game")
            .w_full()
            .gap(8.0)
            .child(text(tr("Check in game")).font(H2).color(u.ink))
            .child(
                text(tr("Start Deadlock after applying. Turn on the console in Settings > Gameplay (Enable Console), press F7, type each name below and press Enter. The game prints the value it is using. A number may show with decimals: 6000.000000 is 6000."))
                    .font(BODY)
                    .color(u.prose)
                    .wrap()
                    .max_w(640.0),
            )
            .child(lines)
            .child(
                text(tr("These are settings the in-game menu does not also set and the game does not save itself, so the value comes from gameinfo.gi alone. A different value means the game did not read the config: it was not restarted, or a game update put Valve's file back."))
                    .font(SMALL)
                    .color(u.muted)
                    .wrap()
                    .max_w(640.0),
            ),
    )
}

/// "What this config changed": every setting in the file, grouped by area, each area opening on
/// a press.
pub fn changes(s: &State, u: &Ui, changes: &[FileChange]) -> Option<El> {
    if changes.is_empty() {
        return None;
    }
    let mut out = col()
        .key("perf-changes")
        .w_full()
        .gap(8.0)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(text(tr("What this config changed")).font(H2).color(u.ink))
                .child(text(changes.len().to_string()).font(SMALL_NUM).color(u.muted)),
        )
        .child(
            text(tr("Read from gameinfo.gi: the value before the config, then the value now."))
                .font(SMALL)
                .color(u.muted),
        );
    let mut list = col().w_full().border_sides([1.0, 0.0, 0.0, 0.0], u.hair);
    for area in Area::ALL {
        let rows: Vec<&FileChange> = changes.iter().filter(|c| c.area == area).collect();
        if rows.is_empty() {
            continue;
        }
        let label = area.label();
        let open = s.performance.open_areas.contains(label);
        list = list.child(
            row()
                .key(format!("perf-area-{label}"))
                .w_full()
                .h(36.0)
                .gap(8.0)
                .center_y()
                .border_sides([0.0, 0.0, 1.0, 0.0], u.hair)
                .hover(u.hover)
                .focusable(true)
                .role("button")
                .label(format!("{} {}", tr(label), rows.len()))
                .cursor(rune::Cursor::Pointer)
                .on_press(move |st: &mut State| {
                    if !st.performance.open_areas.remove(label) {
                        st.performance.open_areas.insert(label);
                    }
                })
                .child(
                    icon(if open { &icons::CHEVRON_DOWN } else { &icons::CHEVRON_RIGHT }, 14.0)
                        .color(u.muted)
                        .a11y_hidden(),
                )
                .child(text(tr(label)).font(BODY_MED).color(u.ink))
                .child(text(rows.len().to_string()).font(SMALL_NUM).color(u.muted)),
        );
        if open {
            for change in rows {
                list = list.child(change_row(u, change));
            }
        }
    }
    out = out.child(list);
    Some(out)
}

fn change_row(u: &Ui, change: &FileChange) -> El {
    let stock = change.stock.clone().unwrap_or_else(|| tr("not set").to_string());
    let now = change.now.clone().unwrap_or_else(|| tr("commented out").to_string());
    let name = if change.section == "ConVars" {
        change.key.clone()
    } else {
        format!("{}/{}", change.section, change.key)
    };
    let note = if let Some(kept) = change.clamped {
        fill(tr("The game keeps it at {}."), &[&kept.to_string()])
    } else if change.menu {
        tr("The settings menu sets this too; its value in video.txt is read later and may win.").to_string()
    } else {
        String::new()
    };
    let mut values = row()
        .gap(8.0)
        .center_y()
        .child(text(stock).font(MONO).color(u.muted).truncate())
        .child(icon(&icons::CHEVRON_RIGHT, 12.0).color(u.muted).a11y_hidden())
        .child(text(now).font(MONO).color(u.ink).truncate());
    if !note.is_empty() {
        values = values.child(text(note).font(SMALL).color(u.amber).truncate());
    }
    row()
        .key(format!("perf-change-{}-{}", change.section, change.key))
        .w_full()
        .h(32.0)
        .pl(22.0)
        .gap(16.0)
        .center_y()
        .border_sides([0.0, 0.0, 1.0, 0.0], u.hair)
        .child(text(name).font(MONO).color(u.prose).w(360.0).truncate())
        .child(values.grow(1.0).min_w(0.0))
}
