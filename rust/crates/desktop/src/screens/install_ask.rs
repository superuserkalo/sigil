//! The question an install asks before a mod that replaces a hero's skeleton or ships gameplay
//! data goes in.
//!
//! The core refuses such a mod with [`deadlock_core::install::ASKS_BEFORE_INSTALL`] unless the
//! player agreed (`PlanOptions::allow_risky_once`, `ApplyContext::allow_risky`) or Settings >
//! Preferences > Allow script mods is on. Every player install path (Browse's one-press installs
//! and packs, the install dialog and its several-files picker, updates and drag-in) hands that
//! refusal here instead of showing it as a failure: the dialog says in plain words what the mod
//! changes and what can break, then Install anyway (this once), Always install these (turns the
//! setting on) or Cancel. Deadlock Mod Manager and Grimoire install these mods without asking;
//! Sigil asks once so the player knows why another skin's animations may look wrong. Installs
//! still land switched off, and agent tools keep refusing (their staging check is strict).

use deadlock_core::import::{ImportPlan, PlannedImport};
use deadlock_core::install::InstallAsk;
use rune::{El, Key, KeyEvent, Tx, col, row, spacer, text};

use crate::app::State;
use crate::screens::settings::i18n::{fill, tr};
use crate::ui::{ActionKind, BODY, H1, Ui};

/// What runs again once the player agrees.
#[derive(Clone, Debug)]
pub enum Retry {
    /// A one-press Browse install or a pack's mod, by GameBanana id (`browse::quick`).
    Quick(u64),
    /// The install dialog's plan (`data::start_install_plan`).
    Dialog,
    /// The install dialog's several-files picker, for the files not yet installed.
    Multi,
    /// An update of an installed slot, from this target.
    Update { slot: u16, target: Option<String> },
    /// Dropped or imported mods that asked, as one plan.
    Import(ImportPlan),
}

/// The open question.
#[derive(Clone, Debug)]
pub struct Pending {
    pub name: String,
    pub ask: InstallAsk,
    pub retry: Retry,
}

/// The refusal in `error` asks first: open the question and return true. False for any other
/// error, which the caller shows as before.
pub fn offer(st: &mut State, name: &str, error: &str, retry: Retry) -> bool {
    let Some(ask) = deadlock_core::install::install_ask(error) else {
        return false;
    };
    // One question at a time: a second one (a pack of several) waits as a plain failure
    // line, and its Retry asks again.
    if st.install_ask.is_some() {
        return false;
    }
    crate::screens::settings::log::info(format!("Install asks before {name}: {}", ask_kinds(&ask)));
    st.install_ask = Some(Pending { name: name.to_string(), ask, retry });
    true
}

/// True when `error` is the question rather than a failure.
pub fn install_ask_of(error: &str) -> bool {
    deadlock_core::install::install_ask(error).is_some()
}

fn ask_kinds(ask: &InstallAsk) -> String {
    let mut kinds = Vec::new();
    if ask.skeleton {
        kinds.push("skeleton");
    }
    if ask.gameplay {
        kinds.push("gameplay data");
    }
    kinds.join(", ")
}

/// The sentences the dialog shows: what the mod changes and what can break, one per kind.
pub fn sentences(ask: &InstallAsk) -> Vec<String> {
    let mut out = Vec::new();
    if ask.skeleton {
        out.push(match ask.heroes.as_slice() {
            [] => tr("This mod replaces a hero's skeleton. Other mods' animations for this hero may break while it is on.").to_string(),
            [hero] => fill(tr("This mod replaces {}'s skeleton. Other mods' animations for this hero may break while it is on."), &[hero]),
            many => fill(
                tr("This mod replaces the skeletons of {}. Other mods' animations for these heroes may break while it is on."),
                &[&many.join(", ")],
            ),
        });
    }
    if ask.gameplay {
        out.push(
            tr("This mod changes gameplay data (hero or item values). It can stop working or break matches after a game update until its author updates it.")
                .to_string(),
        );
    }
    out
}

/// The answer. `always` turns on Settings > Preferences > Allow script mods first.
fn agree(st: &mut State, always: bool) {
    let Some(pending) = st.install_ask.take() else { return };
    if always {
        crate::screens::settings::options::edit(st, |o| o.allow_scripts = true);
        crate::screens::settings::pages::apply();
    }
    crate::screens::settings::log::info(format!(
        "Install {} for {}",
        if always { "always allowed" } else { "allowed once" },
        pending.name
    ));
    match pending.retry {
        Retry::Quick(id) => crate::screens::browse::quick::retry_allowed(st, id),
        Retry::Dialog => {
            st.install.allow_risky_once = true;
            crate::data::start_install_plan(st);
        }
        Retry::Multi => {
            st.install.allow_risky_once = true;
            crate::screens::browse::multi::start(st);
        }
        Retry::Update { slot, target } => crate::screens::installed::retry_update_allowed(st, slot, target),
        Retry::Import(plan) => crate::screens::import::apply_allowed(st, plan),
    }
}

fn cancel(st: &mut State) {
    let Some(pending) = st.install_ask.take() else { return };
    match pending.retry {
        Retry::Quick(id) => crate::screens::browse::quick::declined(st, id),
        Retry::Dialog | Retry::Multi => {
            st.install.log = Some(tr("Not installed. Nothing was written.").to_string());
            st.install.tone = crate::ui::Tone::Quiet;
            st.install.auto = false;
        }
        Retry::Update { .. } | Retry::Import(_) => {}
    }
    st.status = fill(tr("{} was not installed"), &[&pending.name]);
}

/// The items of an import whose failure asked first, as a plan of their own.
pub fn asked_items(plan: &ImportPlan, failed: &[(String, String)]) -> Option<(ImportPlan, String)> {
    let asked: Vec<&(String, String)> = failed
        .iter()
        .filter(|(_, why)| deadlock_core::install::install_ask(why).is_some())
        .collect();
    let first = asked.first()?;
    let items: Vec<PlannedImport> = plan
        .items
        .iter()
        .filter(|item| asked.iter().any(|(name, _)| *name == item.source.name))
        .cloned()
        .collect();
    if items.is_empty() {
        return None;
    }
    Some((ImportPlan { kind: plan.kind, addons_dir: plan.addons_dir.clone(), items }, first.1.clone()))
}

pub fn dialog(s: &State, u: &Ui) -> Option<El> {
    let pending = s.install_ask.as_ref()?;
    let title = tr("Install this mod?");
    let mut body = col().w_full().gap(8.0);
    for line in sentences(&pending.ask) {
        body = body.child(text(line).font(BODY).color(u.muted).wrap().w_full());
    }
    body = body.child(
        text(tr("Install anyway installs it this once. Always install these turns on Settings > Preferences > Allow script mods, so mods like this install without asking. It lands switched off either way."))
            .font(BODY)
            .color(u.faint)
            .wrap()
            .w_full(),
    );
    Some(
        u.dialog_shell()
            .key("install-ask-dialog")
            .role("dialog")
            .label(title)
            .w(480.0)
            .padding(24.0)
            .gap(16.0)
            .modal(true, cancel)
            .on_key(|st: &mut State, ev: &KeyEvent, _tx: &mut Tx| {
                if ev.key == Key::Escape {
                    cancel(st);
                    true
                } else {
                    false
                }
            })
            .child(text(title).font(H1).color(u.ink))
            .child(text(pending.name.clone()).font(BODY).color(u.ink).truncate())
            .child(body)
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .center_y()
                    .child(spacer())
                    .child(
                        u.action(tr("Cancel"), ActionKind::Ghost)
                            .key("install-ask-cancel")
                            .cursor(rune::Cursor::Pointer)
                            .on_press(cancel),
                    )
                    .child(
                        u.action(tr("Always install these"), ActionKind::Secondary)
                            .key("install-ask-always")
                            .cursor(rune::Cursor::Pointer)
                            .on_press(|st: &mut State| agree(st, true)),
                    )
                    .child(
                        u.action(tr("Install anyway"), ActionKind::Primary)
                            .key("install-ask-once")
                            .cursor(rune::Cursor::Pointer)
                            .on_press(|st: &mut State| agree(st, false)),
                    ),
            ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(error: &str) -> InstallAsk {
        deadlock_core::install::install_ask(error).unwrap()
    }

    #[test]
    fn the_dialog_names_a_skeleton_and_gameplay_data_in_plain_words() {
        let skeleton = ask(&format!("{} x\nAsks: skeleton(Yamato)\nPaths: a", deadlock_core::install::ASKS_BEFORE_INSTALL));
        assert_eq!(
            sentences(&skeleton),
            vec!["This mod replaces Yamato's skeleton. Other mods' animations for this hero may break while it is on.".to_string()]
        );
        let unnamed = ask(&format!("{} x\nAsks: skeleton()\nPaths: a", deadlock_core::install::ASKS_BEFORE_INSTALL));
        assert!(sentences(&unnamed)[0].starts_with("This mod replaces a hero's skeleton."));
        let gameplay = ask(&format!("{} x\nAsks: gameplay\nPaths: a", deadlock_core::install::ASKS_BEFORE_INSTALL));
        let text = sentences(&gameplay).join(" ");
        assert!(text.contains("gameplay data") && !text.contains("skeleton"));
        for line in sentences(&skeleton).iter().chain(sentences(&gameplay).iter()) {
            assert!(!line.to_lowercase().contains("script"), "{line}");
        }
        // A plain refusal (a program in the mod) is not a question.
        assert!(deadlock_core::install::install_ask("Payload rejected: the archive ships files a Deadlock mod may not contain.").is_none());
    }

    #[test]
    fn only_one_question_opens_and_a_plain_error_is_left_to_the_caller() {
        let mut st = State::default();
        let error = format!("{} x\nAsks: skeleton(Paige)\nPaths: a", deadlock_core::install::ASKS_BEFORE_INSTALL);
        assert!(!offer(&mut st, "Bookworm", "Download failed: timed out", Retry::Dialog));
        assert!(st.install_ask.is_none());
        assert!(offer(&mut st, "Bookworm", &error, Retry::Dialog));
        assert!(!offer(&mut st, "Other", &error, Retry::Dialog), "a second question waits");
        assert_eq!(st.install_ask.as_ref().unwrap().name, "Bookworm");
        cancel(&mut st);
        assert!(st.install_ask.is_none());
        assert!(!st.install.allow_risky_once);
    }
}
