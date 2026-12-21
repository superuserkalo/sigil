//! The looks to frames scale: the shared stepped slider over the config tiers, lighter on the
//! left, with each stop's name under its mark.
//!
//! The first stop is "All", then one stop per tier that has configs. The thumb always sits on
//! a real stop, so it never suggests a filter that is not on. Dragging moves it live (from
//! `drag_tier`) and filters the list once, on release; a click jumps to the nearest stop.
//! Arrow keys step, Home and End jump to the ends, Escape goes back to "All". Every part has a
//! fixed size: nothing moves while dragging but the thumb and the readout text.

use deadlock_core::performance::Tier;
use rune::{Drag, El, Key, KeyEvent, Phase, Tx, col, el, row, text};

use crate::ui::parts::SLIDER_H;

use crate::app::State;
use crate::ui::{BODY_MED, LABEL, SMALL, SMALL_NUM, Ui, switch_green};

use super::{fill, tr};

/// The whole control's height; the track line is centred at `LINE_Y` (the shared slider's
/// middle) and the stop names start at `LABEL_Y`.
const H: f32 = 48.0;
const LINE_Y: f32 = SLIDER_H / 2.0;
const LABEL_Y: f32 = 28.0;
/// The slider's width, its knob's width (`Ui::slider`) and the box a stop's name centres in.
const TRACK_W: f32 = 360.0;
const KNOB_W: f32 = 12.0;
const LABEL_W: f32 = 88.0;

/// The stop nearest to a point `x` on a track `width` wide with `n` evenly spaced stops.
fn nearest(x: f32, width: f32, n: usize) -> usize {
    if n <= 1 {
        return 0;
    }
    let frac = (x / width.max(1.0)).clamp(0.0, 1.0);
    ((frac * (n - 1) as f32).round() as usize).min(n - 1)
}

/// The tiers that have configs, lighter first, with their counts.
pub fn tiers(rows: &[super::RowSummary]) -> Vec<(Tier, usize)> {
    Tier::ALL
        .into_iter()
        .map(|tier| (tier, rows.iter().filter(|r| r.tier == tier).count()))
        .filter(|(_, n)| *n > 0)
        .collect()
}

/// `on` is the tier of the applied config, its name marked green like the toggles. `note` is
/// the readout's second line.
pub fn view(s: &State, u: &Ui, rows: &[super::RowSummary], on: Option<Tier>, note: String) -> El {
    let tiers = tiers(rows);
    let total = rows.len();
    // Stop 0 is "All", then the tiers lighter first.
    let stops: Vec<(Option<Tier>, usize)> =
        std::iter::once((None, total)).chain(tiers.iter().map(|(t, n)| (Some(*t), *n))).collect();
    let n = stops.len();
    let index = |t: Option<Tier>| stops.iter().position(|(x, _)| *x == t).unwrap_or(0);
    // What the knob shows: the stop being dragged to, else the filter.
    let shown = s.performance.drag_tier.unwrap_or(s.performance.tier);
    let picked = index(shown);

    // Each stop's name, centred under its mark in the shared stepped slider.
    let last = n.saturating_sub(1).max(1) as f32;
    let mut labels = el().w(TRACK_W).h(16.0).a11y_hidden();
    for (i, (tier, _)) in stops.iter().enumerate() {
        let applied = tier.is_some() && on == *tier;
        let label = match tier {
            Some(tier) => tr(tier.label()),
            None => tr("All"),
        };
        let x = (TRACK_W - KNOB_W) * i as f32 / last + KNOB_W / 2.0;
        labels = labels.child(
            // The applied config's tier carries a small green mark beside its name, like "On" in
            // the list, so it never reads as a second knob on the track.
            row()
                .absolute(x - LABEL_W / 2.0, 0.0)
                .w(LABEL_W)
                .h(16.0)
                .gap(4.0)
                .center()
                .children(applied.then(|| el().size(6.0, 6.0).radius(1.0).fill(switch_green())))
                .child(
                    text(label.to_string())
                        .font(if picked == i { LABEL } else { SMALL })
                        .color(if picked == i { u.ink } else { u.muted })
                        .truncate(),
                ),
        );
    }

    let order: Vec<Option<Tier>> = stops.iter().map(|(t, _)| *t).collect();
    let drag_order = order.clone();
    let key_order = order;
    let slider = u
        .slider_stepped("perf-scale", tr("Looks to frames"), n, picked, TRACK_W)
        .a11y_value(match stops[picked].0 {
            Some(tier) => tr(tier.label()).to_string(),
            None => tr("All tiers").to_string(),
        })
        .on_drag(move |st: &mut State, d: &mut Drag, _tx: &mut Tx| {
            let n = drag_order.len();
            if n == 0 {
                return;
            }
            if d.cancelled() {
                st.performance.drag_tier = None;
                return;
            }
            // The knob's centre runs from half a knob in to half a knob short of the end.
            let i = nearest(d.x - KNOB_W / 2.0, d.w - KNOB_W, n);
            match d.phase {
                Phase::Up => {
                    st.performance.tier = drag_order[i];
                    st.performance.drag_tier = None;
                }
                _ => st.performance.drag_tier = Some(drag_order[i]),
            }
        })
        .on_key(move |st: &mut State, ev: &KeyEvent, _| {
            let len = key_order.len();
            let now = key_order.iter().position(|x| *x == st.performance.tier).unwrap_or(0);
            let next = match ev.key {
                Key::Left | Key::Down => now.saturating_sub(1),
                Key::Right | Key::Up => (now + 1).min(len - 1),
                Key::Home => 0,
                Key::End => len - 1,
                Key::Escape if now > 0 => 0,
                _ => return false,
            };
            st.performance.tier = key_order[next];
            true
        });
    let track = col().w(TRACK_W).h(H).gap(LABEL_Y - SLIDER_H).child(slider).child(labels);

    // Ends sit on the track line.
    let end = |label: &str, w: f32, right: bool| {
        row()
            .w(w)
            .h(H)
            .a11y_hidden()
            .child(
                row().w(w).h(16.0).mt(LINE_Y - 8.0).child(
                    text(tr(label).to_string())
                        .font(LABEL)
                        .color(u.muted)
                        .w(w)
                        .align(if right { rune::Align::End } else { rune::Align::Start }),
                ),
            )
    };

    // The readout: what the thumb points at, in a box the text never sizes. Line 2 is the note
    // (how fresh the configs are); the tier's blurb already heads its group below.
    let (name, count) = match stops[picked] {
        (Some(tier), count) => (tr(tier.label()).to_string(), count),
        (None, count) => (tr("Every tier").to_string(), count),
    };
    // Set to the row's right edge, the edge the list below ends on.
    let readout = col()
        .w(0.0)
        .grow(1.0)
        .min_w(0.0)
        .h(H)
        .pt(LINE_Y - 10.0)
        .items_end()
        .a11y_hidden()
        .child(
            row()
                .w_full()
                .h(20.0)
                .gap(8.0)
                .center_y()
                .justify_end()
                .child(text(name).font(BODY_MED).color(u.ink).truncate())
                .child(
                    text(fill(tr("{} configs"), &[&count.to_string()]))
                        .font(SMALL_NUM)
                        .color(u.muted)
                        .truncate()
                        .min_w(0.0)
                        .shrink(),
                ),
        )
        .child(row().w_full().h(16.0).justify_end().child(text(note).font(SMALL).color(u.muted).truncate().min_w(0.0)));

    row()
        .w_full()
        .min_w(0.0)
        .h(H)
        .child(end("Looks", 44.0, false))
        .child(el().w(8.0))
        .child(track)
        .child(el().w(8.0))
        .child(end("Frames", 56.0, false))
        .child(el().w(16.0))
        .child(readout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snaps_to_the_nearest_stop() {
        assert_eq!(nearest(-20.0, 300.0, 4), 0);
        assert_eq!(nearest(49.0, 300.0, 4), 0);
        assert_eq!(nearest(51.0, 300.0, 4), 1);
        assert_eq!(nearest(160.0, 300.0, 4), 2);
        assert_eq!(nearest(999.0, 300.0, 4), 3);
        assert_eq!(nearest(100.0, 300.0, 1), 0);
    }
}
