//! "What Sigil sends": every field each data-sharing switch sends, in one dialog. The switches
//! in Settings > Privacy and the setup's privacy step keep one line each and open this.
//!
//! Each line here describes a payload built elsewhere; keep them in step with the code:
//! - Usage events, crash reports, the unknown-mod lookup and diagnostics:
//!   `deadlock_core::telemetry` (`flush_batches`, `contribute_hash_at`, `identify_at`,
//!   `send_diagnostics_at`) and `deadlock_core::telemetry_crash` (`body`).
//! - Help build Sigil: `deadlock_core::product_data` (`Record`, the batch envelope) and
//!   `settings/product.rs` (what records when).
//! - Match data: `deadlock_core::salts`. Player stats, crosshair codes and the live lookup:
//!   `deadlock_core::stats`, `crosshair`, `stats::live`.
//!
//! `docs/privacy.md` holds the same facts at full length.

use rune::{El, Key, KeyEvent, Tx, col, row, spacer, text};

use super::i18n::tr;
use crate::app::State;
use crate::ui::{ActionKind, BODY, H1, SMALL, Ui};

/// One kind of data: its name, where it goes, and its fields as (label, what it holds).
struct Kind {
    title: &'static str,
    to: &'static str,
    fields: &'static [(&'static str, &'static str)],
}

const KINDS: [Kind; 9] = [
    Kind {
        title: "Usage events",
        to: "Sigil's server",
        fields: &[
            ("Event", "A page opened or a main action, from a fixed list"),
            ("Page", "The page it happened on"),
            ("System", "Sigil's version, and Windows, macOS or Linux"),
            ("Install id", "A random id made on this PC. The server keeps only its hash."),
            ("Time", "When it happened. Checked, not stored."),
        ],
    },
    Kind {
        title: "Crash reports",
        to: "Sigil's server",
        fields: &[
            ("Error", "The message and where in Sigil it happened"),
            ("Backtrace", "Sigil's call stack at the crash"),
            ("Log", "The last 150 lines of Sigil's log, the thread's name and when the session started"),
            ("System", "Sigil's version, the system and the kind of crash"),
            ("Install id", "Checked, not stored"),
            ("Scrubbed", "User names in paths, Steam ids, emails, keys and tokens, on this PC"),
            ("Kept", "90 days"),
        ],
    },
    Kind {
        title: "Unknown-mod lookup",
        to: "Sigil's server",
        fields: &[
            ("Lookup", "The file's SHA-256 hash and size"),
            ("After an install", "A GameBanana file's hash, size, mod id and file id, with the install id. The server keeps a hash of the id."),
        ],
    },
    Kind {
        title: "Send diagnostics",
        to: "Sigil's server, when you press Send",
        fields: &[
            ("Contents", "The summary and log you see before sending, scrubbed, and screenshots you attach"),
            ("Install id", "Checked, not stored"),
            ("Kept", "30 days"),
        ],
    },
    Kind {
        title: super::product::TITLE,
        to: "Sigil's server",
        fields: &[
            ("Mods", "GameBanana mod ids when you install, remove, turn on or off, update, open, save, unsave or hide one. How long a mod stayed, in ranges. The mods that are on, with their slots. The file you pick. The mods a shared pack installs."),
            ("Mod health", "Install results with a reason code, overlaps and conflicts between two mods, compatibility findings and repairs with the game build, mods turned off after a crash, a crash's suspect mod"),
            ("Browse", "Filters, sort, result count, your search text (short, lower case; emails, paths, links and long numbers are dropped), and suggestions shown, opened or installed"),
            ("Play", "Your 10 most played heroes in playtime ranges, and your rank tier (0 to 11)"),
            ("Performance", "Configs you apply and their version. Benchmark average and 1% low FPS, map, resolution and config. GPU and CPU model, RAM rounded to 4 GB, screen size."),
            ("App use", "Pages opened, theme, density, language, whether mature mods show, modded or vanilla launches, how long Sigil stays open in ranges"),
            ("Every batch", "A random id (the server keeps a salted hash), Sigil's version, the system and its build, the game build"),
            ("Kept", "Until you press Delete my data. After 24 months with nothing new, it is cut loose from the id."),
        ],
    },
    Kind {
        title: "Share match data",
        to: "api.deadlock-api.com",
        fields: &[
            ("Each match", "The match id, the replay server number and the metadata or replay key, from Steam's cache"),
            ("Submitter", "Sigil"),
        ],
    },
    Kind {
        title: "Player stats",
        to: "api.deadlock-api.com",
        fields: &[
            ("Stats", "The account ids you enter or pick, with the filters you chose"),
            ("Live match", "With Look up players on: the account ids the versus screen shows, once per match"),
            ("Server regions", "With a Stats account set: its id, when Servers > Regions opens"),
            ("Images", "Rank badges and item icons from deadlock-api, Steam avatars from Steam, asked for by address only"),
        ],
    },
    Kind {
        title: "Crosshair share codes",
        to: "api.deadlock-api.com",
        fields: &[("Copy code", "The crosshair's values"), ("Import", "The code you paste")],
    },
    Kind {
        title: "Update check",
        to: "GitHub",
        fields: &[("Request", "Which release is newest. No id.")],
    },
];

/// Everything the opt-in data leaves out.
const NOT_SENT: &str = "Not sent: your Steam login or name, friends, chat, file names, mod files, keys or tokens. Sigil's server stores no IP address.";
/// [`NOT_SENT`] in a build with the agent.
const NOT_SENT_AGENT: &str = "Not sent: your Steam login or name, friends, chat, file names, mod files, keys or tokens, or anything from the AI agent. Sigil's server stores no IP address.";

pub fn open(st: &mut State) {
    st.settings.telemetry.sends = true;
}

fn close(st: &mut State) {
    st.settings.telemetry.sends = false;
}

/// The "What Sigil sends" link: a Ghost button that opens the dialog.
pub fn link(u: &Ui, key: &str) -> El {
    u.action(tr("What Sigil sends"), ActionKind::Ghost)
        .key(key.to_string())
        .cursor(rune::Cursor::Pointer)
        .on_press(open)
}

/// The dialog, while open. It sits over the Settings sheet, the setup and the consent question.
pub fn dialog(s: &State, u: &Ui) -> Option<El> {
    if !s.settings.telemetry.sends {
        return None;
    }
    let mut list = col().w_full().gap(20.0);
    for (index, kind) in KINDS.iter().enumerate() {
        let mut fields = col().w_full();
        for (label, what) in kind.fields {
            fields = fields.child(
                row()
                    .w_full()
                    .gap(16.0)
                    .py(4.0)
                    .items_start()
                    .child(text(tr(label).to_string()).font(BODY).color(u.muted).w(120.0))
                    .child(text(tr(what).to_string()).font(BODY).color(u.prose).wrap().grow(1.0).min_w(0.0)),
            );
        }
        list = list.child(
            col()
                .key(format!("privacy-sends-{index}"))
                .w_full()
                .gap(4.0)
                .child(u.section_head(tr(kind.title), None, Some(text(tr(kind.to).to_string()).font(SMALL).color(u.faint))))
                .child(fields),
        );
    }
    list = list.child(
        text(tr(if crate::prefs::AGENT { NOT_SENT_AGENT } else { NOT_SENT }).to_string())
            .font(SMALL)
            .color(u.muted)
            .wrap()
            .w_full(),
    );
    let window = f32::from_bits(super::product::window_h_bits());
    let window = if window > 0.0 { window } else { 800.0 };
    Some(
        u.dialog_shell()
            .key("privacy-sends")
            .role("dialog")
            .label(tr("What Sigil sends"))
            .w(620.0)
            .padding(24.0)
            .gap(16.0)
            .modal(true, close)
            .on_key(|st: &mut State, ev: &KeyEvent, tx: &mut Tx| {
                if ev.key == Key::Escape {
                    tx.instant();
                    close(st);
                    true
                } else {
                    false
                }
            })
            .child(text(tr("What Sigil sends")).font(H1).color(u.ink))
            .child(u.scroll_area(
                col()
                    .key("privacy-sends-list")
                    .w_full()
                    .max_h((window - 220.0).clamp(200.0, 560.0))
                    .scroll(rune::ScrollSpec { stick_bottom: false })
                    .child(list),
            ))
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .center_y()
                    .child(
                        u.action(tr("Privacy page"), ActionKind::Ghost)
                            .key("privacy-sends-doc")
                            .role("link")
                            .cursor(rune::Cursor::Pointer)
                            .on_press_tx(|st: &mut State, tx: &mut Tx| super::tabs::open_url(st, tx, super::telemetry::PRIVACY_DOC)),
                    )
                    .child(spacer())
                    .child(
                        u.action(tr("Close"), ActionKind::Secondary)
                            .key("privacy-sends-close")
                            .cursor(rune::Cursor::Pointer)
                            .on_press(close),
                    ),
            ),
    )
}

/// Scene: Settings > Privacy with the dialog open.
pub fn scene(st: &mut State) {
    super::scene_tab(st, super::Tab::Privacy);
    st.settings.telemetry.loaded = true;
    st.settings.telemetry.sends = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every kind of Help build Sigil record has its words in the dialog: a new record kind
    /// fails here until the dialog says what it sends.
    #[test]
    fn the_dialog_names_every_product_record() {
        let product = KINDS.iter().find(|k| k.title == super::super::product::TITLE).expect("product");
        let words: String = product.fields.iter().map(|(_, w)| w.to_lowercase()).collect::<Vec<_>>().join(" ");
        let expected: &[(&str, &str)] = &[
            ("mod_action", "turn on or off"),
            ("mod_kept", "how long a mod stayed"),
            ("enabled_set", "with their slots"),
            ("variant_chosen", "the file you pick"),
            ("pack_install", "shared pack"),
            ("install_result", "install results"),
            ("mod_pair", "overlaps and conflicts"),
            ("compat_finding", "compatibility findings"),
            ("repair_result", "repairs"),
            ("off_after_crash", "turned off after a crash"),
            ("crash_suspect", "suspect"),
            ("rec_shown", "suggestions shown"),
            ("browse_query", "search text"),
            ("top_heroes", "most played heroes"),
            ("rank_tier", "rank tier"),
            ("perf_config", "configs you apply"),
            ("benchmark", "benchmark"),
            ("hardware", "gpu and cpu"),
            ("feature_use", "pages opened"),
            ("settings", "density"),
            ("launch", "vanilla launches"),
            ("session", "how long sigil stays open"),
        ];
        let kinds: Vec<&str> = expected.iter().map(|(k, _)| *k).collect();
        assert_eq!(kinds, deadlock_core::product_data::KINDS, "a record kind without words in the dialog");
        for (kind, phrase) in expected {
            assert!(words.contains(phrase), "{kind}: the dialog does not say {phrase:?}");
        }
    }

    #[test]
    fn no_line_has_an_em_dash() {
        for kind in &KINDS {
            for (label, what) in kind.fields {
                assert!(!label.contains('\u{2014}') && !what.contains('\u{2014}'));
            }
        }
    }
}
