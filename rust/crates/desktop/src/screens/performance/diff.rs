//! A diff of settings, file by file: a header with the file's name and `+N -M`, then one
//! monospace line per setting, `-` old in red and `+` new in green. "What this config changed"
//! and Compare both draw with it. Hovering a line shows what the setting is for, from Valve's own
//! description (`ConvarInfo::tooltip`) or, for video.txt, the settings menu's name for it.

use deadlock_core::performance::in_file::{self, DiffLine};
use rune::{El, col, row, text};

use crate::ui::{MONO, SMALL_NUM, Ui, switch_green};

/// One file's lines and, per line, its tooltip.
pub struct File {
    pub name: &'static str,
    pub lines: Vec<(DiffLine, Option<String>)>,
}

/// The setting a diff line names: the text before its value.
pub fn setting(line: &DiffLine) -> &str {
    let (DiffLine::Removed(t) | DiffLine::Added(t)) = line;
    t.split_once(' ').map_or(t.as_str(), |(name, _)| name)
}

pub fn view(u: &Ui, key: &str, files: &[File]) -> El {
    let mut out = col().key(key.to_string()).w_full().gap(16.0);
    for file in files.iter().filter(|file| !file.lines.is_empty()) {
        let plain: Vec<DiffLine> = file.lines.iter().map(|(line, _)| line.clone()).collect();
        let (plus, minus) = in_file::stat(&plain);
        let mut lines = col().w_full().py(4.0);
        for (index, (line, tip)) in file.lines.iter().enumerate() {
            let (mark, words, color, tint) = match line {
                DiffLine::Removed(t) => ("-", t, u.rose, u.rose.alpha(0.08)),
                DiffLine::Added(t) => ("+", t, switch_green(), switch_green().alpha(0.08)),
            };
            let mut r = row()
                .key(format!("{key}-{}-{index}", file.name))
                .w_full()
                .h(22.0)
                .px(12.0)
                .gap(8.0)
                .center_y()
                .fill(tint)
                .child(text(mark).font(MONO).color(color).w(10.0))
                .child(text(words.clone()).font(MONO).color(color).grow(1.0).min_w(0.0).truncate());
            if let Some(tip) = tip {
                r = r.help(tip.clone());
            }
            lines = lines.child(r);
        }
        out = out.child(
            col()
                .w_full()
                .border(1.0, u.hair)
                .child(
                    row()
                        .w_full()
                        .h(32.0)
                        .px(12.0)
                        .gap(12.0)
                        .center_y()
                        .fill(u.raised)
                        .border_sides([0.0, 0.0, 1.0, 0.0], u.hair)
                        .child(text(file.name).font(MONO).color(u.ink))
                        .child(text(format!("+{plus}")).font(SMALL_NUM).color(switch_green()))
                        .child(text(format!("-{minus}")).font(SMALL_NUM).color(u.rose)),
                )
                .child(lines),
        );
    }
    out
}
