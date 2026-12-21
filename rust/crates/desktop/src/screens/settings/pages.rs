//! Preferences that change other pages (Grimoire's Preferences section, MIT): the Locker,
//! Installed, Profiles, Overlap, installs and updates, plus script mods. Each value is read
//! by the page it changes through a getter in `options`.

use rune::{El, text};

use super::i18n::tr;
use super::options;
use super::{section, toggle_row};
use crate::app::State;
use crate::ui::{BODY, Ui};

/// Apply what the core reads from these options. At startup and on change.
pub fn apply() {
    deadlock_core::payload::set_allow_scripts(options::get().allow_scripts);
}

/// Every switch, in a fixed order the groups below pick from.
fn all_rows(u: &Ui) -> Vec<Option<El>> {
    let o = options::get();
    let rows: Vec<El> = vec![
            toggle_row(
                u,
                "settings-pref-locker",
                "Expand Locker cards",
                "",
                o.locker_expanded,
                |st| options::edit(st, |o| o.locker_expanded = !o.locker_expanded),
            ),
            toggle_row(
                u,
                "settings-pref-open-page",
                "Open the mod page for multi-file mods",
                "",
                o.installed_open_page,
                |st| options::edit(st, |o| o.installed_open_page = !o.installed_open_page),
            ),
            toggle_row(
                u,
                "settings-pref-profile-confirm",
                "Confirm before updating a profile",
                "",
                o.confirm_profile_update,
                |st| options::edit(st, |o| o.confirm_profile_update = !o.confirm_profile_update),
            ),
            toggle_row(
                u,
                "settings-pref-requirements",
                "Show what a mod needs",
                "",
                o.prompt_requirements,
                |st| options::edit(st, |o| o.prompt_requirements = !o.prompt_requirements),
            ),
            toggle_row(
                u,
                "settings-pref-overlap",
                "Ignore overlap by default",
                "",
                o.ignore_overlap_default,
                |st| options::edit(st, |o| o.ignore_overlap_default = !o.ignore_overlap_default),
            ),
            toggle_row(
                u,
                "settings-pref-variants",
                "Switch variants",
                "",
                o.switch_variants,
                |st| options::edit(st, |o| o.switch_variants = !o.switch_variants),
            ),
            toggle_row(
                u,
                "settings-pref-hero",
                "Warn about a second mod for one hero",
                "",
                o.hero_conflict_warning,
                |st| options::edit(st, |o| o.hero_conflict_warning = !o.hero_conflict_warning),
            ),
            toggle_row(
                u,
                "settings-pref-map-mods",
                "Warn about map mods at launch",
                "",
                o.map_mod_warning,
                |st| options::edit(st, |o| o.map_mod_warning = !o.map_mod_warning),
            ),
            toggle_row(
                u,
                "settings-pref-repair-launch",
                "Fix mods automatically before launch",
                "",
                o.repair_before_launch,
                |st| options::edit(st, |o| o.repair_before_launch = !o.repair_before_launch),
            ),
            toggle_row(
                u,
                "settings-pref-match-files",
                "Match remaining update files",
                "",
                o.match_update_files,
                |st| options::edit(st, |o| o.match_update_files = !o.match_update_files),
            ),
            toggle_row(
                u,
                "settings-pref-swap",
                "Replace first",
                "",
                o.swap_install_replace,
                |st| options::edit(st, |o| o.swap_install_replace = !o.swap_install_replace),
            ),
            toggle_row(
                u,
                "settings-pref-skip-confirm",
                "Replace without asking",
                "",
                o.skip_replace_confirm,
                |st| options::edit(st, |o| o.skip_replace_confirm = !o.skip_replace_confirm),
            ),
            toggle_row(
                u,
                "settings-pref-scripts",
                "Allow script mods",
                "Skeleton and gameplay mods install without asking",
                o.allow_scripts,
                |st| {
                    if options::get().allow_scripts {
                        options::edit(st, |o| o.allow_scripts = false);
                        apply();
                    } else {
                        st.settings.extra.dialog = Some(super::extra::Dialog::AllowScripts);
                    }
                },
            ),
        ];
    rows.into_iter().map(Some).collect()
}

fn pick(u: &Ui, picks: &[usize]) -> Vec<El> {
    let mut rows = all_rows(u);
    picks.iter().filter_map(|i| rows[*i].take()).collect()
}

/// What an install does; Mods' Installing section shows these after its own two.
pub fn installing_rows(_s: &State, u: &Ui) -> Vec<El> {
    pick(u, &[5, 3, 12, 1, 0])
}

/// How updates go, then what Sigil warns about.
pub fn section_el(_s: &State, u: &Ui) -> El {
    rune::col()
        .w_full()
        .gap(super::LIST_GAP_PUB)
        .child(section(u, "Updates", pick(u, &[9, 10, 11, 2])))
        .child(section(u, "Warnings", pick(u, &[6, 7, 4, 8])))
}

pub fn scripts_dialog(u: &Ui) -> El {
    super::extra::shell(u, "settings-scripts-dialog", tr("Allow script mods"))
        .child(
            text(tr("Skeleton mods can break other animations; gameplay mods can break after an update."))
                .font(BODY)
                .color(u.muted)
                .wrap()
                .w_full(),
        )
        .child(super::extra::buttons(u, "Allow", true, |st: &mut State| {
            options::edit(st, |o| o.allow_scripts = true);
            apply();
            super::extra::close(st);
        }))
}
