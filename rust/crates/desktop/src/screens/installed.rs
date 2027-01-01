//! Installed: the addon slots on disk as image cards or rows, grouped into Enabled and Disabled.
//!
//! Slots come from `deadlock_core::addons::read_conflict_report`. Names and previews come from
//! Sigil's library store (`deadlock_core::import`), written when a mod is installed from Browse
//! or imported; a slot without an entry shows a calm placeholder. The switch on a card is the
//! user's explicit action: it renames that one slot file in the addon folder.
//!
//! The page is split into modules beside this file: `notes` (hero, category, tag and list
//! filters, tags, the local mod editor), `layout` (the three looks and variant groups),
//! `search` (solo test, find a broken mod, the bulk recap) and `tools` (safety scan,
//! identification, compatibility review, merge, fonts). This file keeps the page, the cards,
//! the menus and the writes the older rounds built.

pub mod backups;
pub mod checks;
pub mod imprint;
pub mod safety_gate;
pub mod safety_review;
mod selection;
pub mod list_sections;
pub mod locales_ux;
pub mod sound;
mod drag;
pub(crate) mod index;
mod keys;
pub mod enable;
pub mod folder_fix;
mod layout;
pub mod notes;
pub mod order;
pub mod pack_all;
mod overlap;
pub mod repair;
mod req_order;
mod search;
pub mod tools;
pub mod update_match;
pub mod waiting;
pub mod wave_scenes;
pub mod hold;
#[cfg(test)]
mod hold_tests;

use crate::ui::Inset;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::PathBuf;

use deadlock_core::addons::AddonToggleResult;
use deadlock_core::import::{self, Library, ModMeta, SourceKind};
use deadlock_core::install::InstallJournalEntry;
use deadlock_core::load_order::{self, ReorderPlan};
use deadlock_core::mod_updates::{self, RemoteFile, UpdateCache, UpdateState};
use deadlock_core::trash::{self, TrashEntry};
use rune::{Align, Color, El, ScrollSpec, Side, SurfaceFit, TextEdit, Tx, col, el, icon, row, spacer, text};

use crate::app::State;
use crate::data::ThumbCrew;
use crate::icons;
use crate::jobs::Job;
use crate::model::{AddonRow, Screen};
use crate::screens::import as importer;
use crate::screens::settings::i18n::{fill, tr};
use crate::ui::{ActionKind, BODY, BODY_MED, H1, LABEL, MICRO, PAGE_TOP, PAGE_X, SMALL, SMALL_NUM, Ui};

const GRID_GAP: f32 = 12.0;
/// An empty 24 point glyph, so unchecked menu rows keep the checked rows' text edge.
pub(super) static NO_ICON: rune::Icon = rune::Icon {
    name: "sigil-none",
    view: 24.0,
    body: "",
};
pub(super) const CARD_RADIUS: f32 = 8.0;

#[derive(Default)]
pub struct View {
    /// Names and previews per slot, read from the library store.
    pub library: Library,
    /// `(slot, size)` of the scan the library was last read for. `None` forces a reread.
    pub library_sig: Option<Vec<(u16, u64)>>,
    /// The scan the store was last checked against for entries whose files are gone.
    pub pruned_sig: Option<Vec<(u16, u64)>>,
    /// Automatic recovery of unknown slots from Sigil's archive, extras, journal and GameBanana.
    pub recover_job: Job<usize>,
    /// The unknown `(slot, size)` set `recover_job` last ran for.
    pub recover_sig: Option<Vec<(u16, u64)>>,
    pub thumbs: ThumbCrew,
    /// URLs in the current thumbnail batch, and ones that failed (never asked again).
    pub batch: HashSet<String>,
    pub failed: HashSet<String>,
    /// Previews looked up for installs recorded without one: `(slot, size, url)` written back.
    pub preview_fill: crate::jobs::Job<Vec<(u16, u64, String)>>,
    /// GameBanana ids already looked up this run, found or not.
    pub preview_tried: HashSet<u64>,
    pub collapsed_enabled: bool,
    pub collapsed_disabled: bool,
    /// Cards, small cards or a list.
    pub layout: layout::Layout,
    /// The open variant picker, and the label being renamed in it.
    pub variants: layout::Variants,
    /// Hero, category, tag and list filters, tags, pins and the local mod editor.
    pub notes: notes::Notes,
    /// The running solo test.
    pub solo: Option<search::Solo>,
    /// The broken mod search.
    pub search: search::SearchFlow,
    /// The report of the last bulk action.
    pub recap: Option<search::Recap>,
    /// Safety scan, identification, compatibility, merge and fonts.
    pub tools: tools::Tools,
    /// Compatibility repairs: the dry run, the records Revert reads, the work (`repair.rs`).
    pub repairs: repair::Repairs,
    /// The card under the pointer, which shows its "more" button.
    pub hovered: Option<u16>,
    pub menu: Option<Menu>,
    pub import: importer::Flow,
    /// Which group the page shows.
    pub show: Show,
    pub source: Source,
    pub sort: Sort,
    /// A bulk switch waiting for its confirm: `Some(true)` turns every shown mod on.
    pub bulk: Option<bool>,
    /// Files are being dragged over the page.
    pub drop_hover: bool,
    /// Cards picked for a bulk action, by slot, and the last one picked (the shift-click
    /// anchor).
    pub selected: BTreeSet<u16>,
    pub anchor: Option<u16>,
    /// A delete, reorder or update waiting for its confirm.
    pub confirm: Option<Confirm>,
    /// "Don't ask again" is ticked in the open confirm.
    pub dont_ask: bool,
    pub trash: TrashView,
    /// Deletes and switch offs waiting for Deadlock to close (`waiting.rs`).
    pub waiting: waiting::Waiting,
    /// Moving deleted mods to the trash runs on a worker.
    pub trash_job: Job<TrashDone>,
    pub updates: Updates,
    /// The last change that can be put back, for the Undo of a notice.
    pub last_undo: Option<Undo>,
    /// The hero, requirement and dependents questions a switch asks first.
    pub gates: enable::Gates,
    /// Slots whose model another enabled mod hides, from the last scan.
    pub hidden: BTreeSet<u16>,
    /// The preview addresses and what they were worked out from (`keys`).
    pub preview_urls: Option<((u64, u64), Vec<String>)>,
    /// What `req_order::refresh` last worked from.
    pub order_key: Option<(u64, u64, u64, u64, usize)>,
    /// What `overlap::refresh` and `enable::refresh_hidden` last worked from.
    pub overlaps_key: Option<(u64, u64, u64)>,
    pub hidden_key: Option<(u64, u64)>,
    /// A card being dragged to a new load order.
    pub drag: Option<drag::Dragging>,
    /// The section's cards, by slot, as they stood when the drag began (`drag::order`), so a
    /// pointer move and every card's drop mark read it instead of sorting the library again.
    pub drag_order: Vec<u16>,
    /// Enabled slots that share game paths with other enabled mods, from the last scan.
    pub overlaps: overlap::Overlaps,
    /// Mods that load after a mod their GameBanana page requires, so it hides them.
    pub order_problems: Vec<deadlock_core::requirements::OrderProblem>,
    /// Update all's scope (DMM): every mod with an update, only the ones on, or only the off ones.
    pub update_scope: UpdateScope,
    /// Sound samples for sound mods' Play buttons (`sound.rs`).
    pub sounds: sound::Sounds,
    /// View > Sections by list (DMM's groups as sections).
    pub by_list: bool,
    /// Card style options (View): hide the details line, hide the slot chip.
    pub hide_details: bool,
    pub hide_slot: bool,
    /// View imprint (Grimoire's card menu item).
    pub imprint: imprint::Imprint,
    /// Repair the mods folder, and the copies of mods installed twice.
    pub folder_fix: folder_fix::FolderFix,
    /// Analyze addons and the HUD check (C11).
    pub checks: checks::Checks,
    /// The open Backups dialog of one slot (C10).
    pub backups: Option<backups::Dialog>,
    /// Game paths of the mods in an order problem, read on a worker (C6).
    pub order_files: req_order::Files,
    /// The open load order dialog.
    pub order: Option<order::OrderDialog>,
    /// `last_undo` was just set: the next poll turns the status line into a toast with Undo.
    pub undo_fresh: bool,
    /// Switched mods that keep their place until the page shows something else (`hold`).
    pub held: hold::Held,
}

/// Sigil's trash of deleted mods.
#[derive(Default)]
pub struct TrashView {
    pub open: bool,
    pub entries: Vec<TrashEntry>,
    /// "Empty trash" was pressed once and asks again.
    pub confirm_empty: bool,
}

/// Update checks and the update queue.
#[derive(Default)]
pub struct Updates {
    pub cache: UpdateCache,
    pub journal: Vec<InstallJournalEntry>,
    /// Repaired files and the installed file each one replaced (C3), so a repaired mod keeps
    /// its update check.
    pub aliases: Vec<deadlock_core::compat_repair::RepairAlias>,
    /// The cache and the install journal were read from disk.
    pub loaded: bool,
    /// The GameBanana ids of the last check this session (or of a fresh cache).
    pub checked: Option<Vec<u64>>,
    pub check: Job<(UpdateCache, Vec<InstallJournalEntry>)>,
    /// Slots waiting to update, and the one updating now.
    pub queue: Vec<u16>,
    pub running: Option<u16>,
    pub job: Job<UpdateDone>,
    /// Slots queued as a reinstall of the same file, not an update (A4).
    pub reinstall: BTreeSet<u16>,
    /// Reinstalls that clear the slot first ("Delete and reinstall", DMM's nuke): the worker
    /// moves the slot's files to the trash, then installs into the empty slot.
    pub nuke: BTreeSet<u16>,
    /// Cancel for the running update's download and extract (A5); a fresh flag per update.
    pub cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub failed: BTreeMap<u16, String>,
    /// What a queued slot installs from, when it is not the mod's newest file: a file link for
    /// a matched variant, or a downloaded archive for a Replace from Browse.
    pub targets: BTreeMap<u16, String>,
    /// GameBanana changelogs for the update confirm, by mod id.
    pub changelog: BTreeMap<u64, Result<Vec<deadlock_core::gamebanana::ModUpdate>, String>>,
    pub changelog_job: Job<Vec<(u64, Result<Vec<deadlock_core::gamebanana::ModUpdate>, String>)>>,
    /// Slots whose next update may bring a skeleton or gameplay data the installed file did not
    /// have: the player chose Install anyway (`screens::install_ask`).
    pub allow_once: BTreeSet<u16>,
    /// The running update's target, so a question can run the same update again.
    pub running_target: Option<String>,
}

/// What the trash worker made: the entries and the slots that failed.
pub type TrashDone = (Vec<TrashEntry>, Vec<(u16, String)>);

/// Which mods Update all takes (DMM's Only enabled / Only disabled).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UpdateScope {
    #[default]
    All,
    Enabled,
    Disabled,
}

impl UpdateScope {
    pub fn keeps(self, enabled: bool) -> bool {
        match self {
            UpdateScope::All => true,
            UpdateScope::Enabled => enabled,
            UpdateScope::Disabled => !enabled,
        }
    }
}

/// The Update all slots the scope keeps.
fn scoped(s: &State, slots: &[u16]) -> Vec<u16> {
    let scope = s.installed.update_scope;
    slots
        .iter()
        .copied()
        .filter(|slot| s.addons.addons.iter().find(|a| a.slot == *slot).is_some_and(|a| scope.keeps(a.enabled)))
        .collect()
}

/// When the installed file of a mod was archived on GameBanana: the mod's current files, to
/// pick a replacement from (DMM). `None` when the file is not archived or nothing replaces it.
pub fn archived_choices(s: &State, addon: &AddonRow) -> Option<Vec<RemoteFile>> {
    let meta = meta_for(s, addon)?;
    let id = meta.gamebanana_id?;
    let updates = &s.installed.updates;
    let remote = updates.cache.mods.get(&id)?;
    let base = mod_updates::baseline_for_repaired(&updates.journal, &updates.aliases, id, addon.size_bytes, None, &meta.recorded_at);
    let file_id = base.file_id?;
    let archived = remote.files.iter().any(|f| f.file_id == file_id && f.archived);
    let current: Vec<RemoteFile> = remote.files.iter().filter(|f| !f.archived).cloned().collect();
    (archived && !current.is_empty()).then_some(current)
}

/// Install `file` into the slot in place of the archived one, through the update queue.
fn replace_archived(st: &mut State, slot: u16, file_id: u64) {
    st.installed.menu = None;
    st.installed.updates.targets.insert(slot, format!("https://gamebanana.com/dl/{file_id}"));
    queue_updates(st, vec![slot]);
}

/// One finished update, from the worker.
pub struct UpdateDone {
    pub slot: u16,
    pub name: String,
    pub backups: Vec<PathBuf>,
    pub old_meta: Option<ModMeta>,
    pub journal: Vec<InstallJournalEntry>,
}

/// A change that asks first, unless the user ticked "Don't ask again".
#[derive(Clone, Debug)]
pub enum Confirm {
    Delete(Vec<u16>),
    Reorder(ReorderPlan),
    UpdateAll(Vec<u16>),
}

impl Confirm {
    fn id(&self) -> &'static str {
        match self {
            Confirm::Delete(_) => SKIP_DELETE,
            Confirm::Reorder(_) => SKIP_REORDER,
            Confirm::UpdateAll(_) => SKIP_UPDATE_ALL,
        }
    }
}

const SKIP_DELETE: &str = "installed.delete";
const SKIP_REORDER: &str = "installed.reorder";
const SKIP_UPDATE_ALL: &str = "installed.update_all";
const SKIP_BULK: &str = "installed.bulk";

/// What it takes to put a change back. Each arm maps to one core call: see [`apply_undo`].
#[derive(Clone, Debug)]
pub enum Undo {
    /// Trash entries to restore (`deadlock_core::trash::restore`).
    Delete(Vec<PathBuf>),
    /// Switches to rename back (`deadlock_core::addons::revert_toggles`).
    Toggle(Vec<AddonToggleResult>),
    /// The applied plan; its reverse runs (`load_order::reverse_plan`, `apply_reorder`).
    Reorder(ReorderPlan),
    /// The install backups of an update, and the library entry from before it
    /// (`deadlock_core::trash::undo_update`).
    Update {
        slot: u16,
        backups: Vec<PathBuf>,
        meta: Option<ModMeta>,
    },
    /// A merge: its sources go back on and its slot to the trash
    /// (`deadlock_core::mod_merge::unmerge`).
    Unmerge(Box<deadlock_core::mod_merge::MergedMod>),
    /// Fonts Sigil added for a slot (`deadlock_core::fonts::remove_fonts`).
    FontsInstalled(u16),
    /// Fonts Sigil removed from a slot (`deadlock_core::fonts::install_fonts`).
    FontsRemoved(u16),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Show {
    #[default]
    All,
    Enabled,
    Disabled,
}

/// Where a mod came from, as the library store records it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Source {
    #[default]
    Any,
    GameBanana,
    Local,
    Imported,
    Unknown,
}

impl Source {
    const ALL: [Source; 5] = [
        Source::Any,
        Source::GameBanana,
        Source::Local,
        Source::Imported,
        Source::Unknown,
    ];
    fn label(self) -> &'static str {
        match self {
            Source::Any => "Any source",
            Source::GameBanana => "GameBanana",
            Source::Local => "Local files",
            Source::Imported => "Other managers",
            Source::Unknown => "Not recognised",
        }
    }
    fn matches(self, meta: Option<&ModMeta>) -> bool {
        match self {
            Source::Any => true,
            Source::GameBanana => meta.is_some_and(|m| m.gamebanana_id.is_some()),
            Source::Local => meta.is_some_and(|m| m.source == "local"),
            Source::Imported => meta.is_some_and(|m| m.source == "grimoire" || m.source == "dmm"),
            Source::Unknown => meta.is_none(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    /// Slot order: the order the game loads them, lower wins.
    #[default]
    LoadOrder,
    Name,
    Recent,
    Size,
    /// By hero, A to Z, then name (A3); mods without a hero last.
    Hero,
}

impl Sort {
    const ALL: [Sort; 5] = [Sort::LoadOrder, Sort::Name, Sort::Hero, Sort::Recent, Sort::Size];
    fn label(self) -> &'static str {
        match self {
            Sort::LoadOrder => "Load order",
            Sort::Name => "Name",
            Sort::Recent => "Recently added",
            Sort::Size => "Largest first",
            Sort::Hero => "Hero",
        }
    }

    /// The key `options.json` keeps it by.
    pub fn key(self) -> &'static str {
        match self {
            Sort::LoadOrder => "load_order",
            Sort::Name => "name",
            Sort::Recent => "recent",
            Sort::Size => "size",
            Sort::Hero => "hero",
        }
    }

    /// The sort a key names; Load order for anything else.
    pub fn from_key(key: &str) -> Sort {
        Sort::ALL.into_iter().find(|sort| sort.key() == key).unwrap_or_default()
    }

    /// The sort chosen last run.
    pub fn saved() -> Sort {
        Sort::from_key(&crate::screens::settings::options::get().installed_sort)
    }
}

/// Sort the page and remember it for the next run.
pub(super) fn set_sort(st: &mut State, sort: Sort) {
    st.installed.menu = None;
    st.installed.sort = sort;
    crate::screens::settings::options::edit(st, |o| o.installed_sort = sort.key().to_string());
}

/// Back to the Load order sort: the grip's press in another sort, and the status row's chip.
pub(super) fn sort_by_load_order(st: &mut State) {
    set_sort(st, Sort::LoadOrder);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    /// The "more" menu of one card.
    Card(u16),
    /// The Import dropdown in the toolbar: local files and other managers.
    Import,
    /// The "Import from another mod manager" dropdown in the empty state.
    Managers,
    Source,
    Sort,
    /// The look of the page.
    View,
    /// The tools of one card: safety scan, fonts, identification, compatibility.
    Tools(u16),
    /// The less used actions of one card, behind "More actions".
    CardMore(u16),
    Hero,
    Category,
    Tag,
    List,
    /// Bulk actions over the shown mods.
    More,
    /// Who one card overlaps, from its overlap badge.
    Overlap(u16),
    /// Why one card loads too late for the mod it needs, and Fix it.
    Order(u16),
    /// The selection bar's More: group as one mod, add to a Locker category.
    Selection,
    /// The toolbar's Filters: source, hero, category, tag and mod list, each opening its menu.
    Filters,
    /// More's "Troubleshoot" sub panel: the find, review and repair tools.
    Troubleshoot,
    /// All, Enabled, Disabled as a menu when the toolbar is too narrow for the segments.
    Scope,
}

/// The mods the page shows: search, source and group applied, in the chosen order.
fn shown_addons(s: &State) -> Vec<&AddonRow> {
    shown_addons_in(s, &index::Index::new(s))
}

fn shown_addons_in<'a>(s: &'a State, idx: &index::Index) -> Vec<&'a AddonRow> {
    let query = s.installed_query.text.trim().to_lowercase();
    let v = &s.installed;
    let held = hold::active(s);
    let mut shown: Vec<&AddonRow> = s
        .addons
        .addons
        .iter()
        .filter(|addon| matches_query(s, idx, addon, &query))
        .filter(|addon| v.source.matches(idx.meta(s, addon)))
        .filter(|addon| notes::matches_in(s, idx, addon))
        .filter(|addon| match v.show {
            Show::All => true,
            Show::Enabled => hold::group_of(held, addon),
            Show::Disabled => !hold::group_of(held, addon),
        })
        .collect();
    match v.sort {
        Sort::LoadOrder => shown.sort_by_key(|addon| addon.slot),
        Sort::Name => shown.sort_by_cached_key(|addon| display_name_in(s, idx, addon).to_lowercase()),
        Sort::Recent => shown.sort_by(|a, b| {
            let at = |addon: &AddonRow| idx.meta(s, addon).map(|meta| meta.recorded_at.as_str()).unwrap_or_default();
            at(b).cmp(at(a)).then(a.slot.cmp(&b.slot))
        }),
        Sort::Size => shown.sort_by_key(|addon| std::cmp::Reverse(addon.size_bytes)),
        Sort::Hero => shown.sort_by_cached_key(|addon| {
            let hero = idx.extra_ref(s, addon).and_then(|e| e.hero.as_ref()).map(|h| h.to_lowercase());
            (hero.is_none(), hero.unwrap_or_default(), display_name_in(s, idx, addon).to_lowercase())
        }),
    }
    // Pinned mods sit at the top of the disabled group, in the chosen order within it. Saved
    // mods (Grimoire #593) sort first within each group. Not in Load order: there the page is
    // the order the game loads, which a drag reads place by place, so a saved mod lifted to the
    // top showed a priority it did not have and a drop next to it landed somewhere else.
    let lift = v.sort != Sort::LoadOrder;
    shown.sort_by_key(|addon| {
        let extra = idx.extra_ref(s, addon).filter(|_| lift);
        let (pinned, favorite) = extra.map_or((false, false), |e| (e.pinned, e.favorite));
        let group = if hold::group_of(held, addon) {
            0
        } else if pinned {
            1
        } else {
            2
        };
        (group, !favorite)
    });
    shown
}

pub(crate) fn display_name(s: &State, addon: &AddonRow) -> String {
    meta_for(s, addon)
        .map(|meta| meta.name.clone())
        .unwrap_or_else(|| slot_file_name(addon))
}

fn display_name_in(s: &State, idx: &index::Index, addon: &AddonRow) -> String {
    idx.meta(s, addon)
        .map(|meta| meta.name.clone())
        .unwrap_or_else(|| slot_file_name(addon))
}

pub fn view(s: &State, u: &Ui) -> El {
    let idx = std::rc::Rc::new(index::Index::new(s));
    let shown = shown_addons_in(s, &idx);
    let cards = layout::groups_in(s, &idx, &shown);
    // A switched mod keeps its group until the page shows something else (`hold`).
    let held = hold::active(s);
    let in_enabled = |card: &layout::Group| card.addons.iter().any(|a| hold::group_of(held, a));
    let enabled: Vec<&layout::Group> = cards.iter().filter(|card| in_enabled(card)).collect();
    let disabled: Vec<&layout::Group> = cards.iter().filter(|card| !in_enabled(card)).collect();
    let has_mods = s.game_detected && s.addons.scanned && !s.addons.addons.is_empty();

    let body = if !s.game_detected {
        u.empty_state(
            "",
            "Deadlock was not found",
            "Set the game folder in Settings and your mods show up here.",
            Some(
                // The one thing to do on this screen, so it is the solid action.
                u.action("Open Settings", ActionKind::Primary)
                    .cursor(rune::Cursor::Pointer)
                    .on_press(|st: &mut State| st.go(Screen::Settings)),
            ),
        )
    } else if let Some(error) = &s.addons.error {
        u.empty_state(
            "",
            "The addon folder could not be read",
            error,
            Some(crate::notify::feedback::button(u, "installed-error-feedback", "The addon folder could not be read", error)),
        )
    } else if !s.addons.scanned {
        loading(s, u)
    } else if s.addons.addons.is_empty() {
        empty(u)
    } else if shown.is_empty() {
        u.empty_state(
            "",
            "Nothing matches",
            "Try a mod name, an author or a slot number.",
            Some(
                u.action("Clear filters", ActionKind::Secondary)
                    .key("installed-clear")
                    .cursor(rune::Cursor::Pointer)
                    .on_press(|st: &mut State| {
                        st.installed_query = rune::TextEdit::new("");
                        st.installed.show = Show::All;
                        st.installed.source = Source::Any;
                        notes::clear(st);
                    }),
            ),
        )
    } else if s.installed.by_list && !s.installed.notes.extras.lists.is_empty() {
        list_sections::body(s, u, &shown, |members| {
            let groups = layout::groups_in(s, &idx, members);
            let refs: Vec<&layout::Group> = groups.iter().collect();
            let first = refs.first().and_then(|g| g.addons.first()).map(|a| a.slot).unwrap_or(0);
            cards_block(s, u, &idx, &refs, format!("installed-rows-{first:02}"))
        })
    } else {
        // The heads count where the switches are now, held cards or not.
        let live_on = shown.iter().filter(|a| a.enabled).count();
        let mut list = col().w_full().gap(24.0);
        if !enabled.is_empty() {
            list = list.child(section(s, u, &idx, Section::Enabled, &enabled, live_on));
        }
        if !disabled.is_empty() {
            list = list.child(section(s, u, &idx, Section::Disabled, &disabled, shown.len() - live_on));
        }
        list
    };

    // Toolbar and status row stay put; only the body under them scrolls.
    let mut head = col()
        .key("installed-head")
        .w_full()
        .px(PAGE_X)
        .pt(PAGE_TOP)
        .gap(8.0)
        .child(toolbar_line(s, u, has_mods));
    if s.game_detected {
        head = head.child(status_row(s, u, &idx, shown.len()));
    }
    let scroll = u.scroll_area(drag::watch(col()
        .key("installed-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(
            col()
                .key("installed-page")
                .w_full()
                .px(PAGE_X)
                .pt(16.0)
                // Room for the selection bar, always, so the last row never hides under it.
                .pb(72.0)
                .child(body),
        )));

    // Files dropped anywhere on the page open the import review, which asks before writing.
    let mut root = col()
        .key("installed-drop")
        .w_full()
        .h_full()
        .min_h(0.0)
        .on_drop_files(|st: &mut State, files: &[PathBuf], _tx: &mut Tx| {
            st.installed.drop_hover = false;
            let mods: Vec<PathBuf> = files.iter().filter(|path| droppable(path)).cloned().collect();
            if mods.is_empty() {
                st.status = "Drop a .vpk, .zip, .7z or .rar file to import it.".to_string();
                return;
            }
            importer::open_local(st, mods);
        })
        .on_drop_hover(|st: &mut State, over: bool, _tx: &mut Tx| st.installed.drop_hover = over)
        // Ctrl+A (Cmd+A) selects every mod the page shows, as a file manager does; a text field
        // with focus keeps the chord for its own text.
        .on_key(|st: &mut State, ev: &rune::KeyEvent, _tx: &mut Tx| select_all_key(st, ev))
        .child(head)
        .child(scroll);
    if has_mods && !s.installed.selected.is_empty() {
        root = root.child(selection_bar(s, u, &idx));
    }
    if s.installed.drop_hover {
        root = root.child(drop_veil(u));
    }
    root
}

/// Installed's Ctrl+A (every mod the filters show, A3) and Escape (clear). True when used. `app::on_key` can call it too, so the chord
/// works with nothing focused.
pub fn select_all_key(st: &mut State, ev: &rune::KeyEvent) -> bool {
    if st.screen != Screen::Installed || st.installed.menu.is_some() {
        return false;
    }
    match ev.key {
        rune::Key::Command('a') if !ev.mods.shift && !ev.mods.alt => {
            select_all_shown(st);
            true
        }
        rune::Key::Escape if !st.installed.selected.is_empty() => {
            st.installed.selected.clear();
            true
        }
        _ => false,
    }
}

/// Mod files the import review reads.
fn droppable(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ["vpk", "zip", "7z", "rar"].iter().any(|e| ext.eq_ignore_ascii_case(e)))
}

fn drop_veil(u: &Ui) -> El {
    col()
        .key("installed-drop-veil")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .padding(16.0)
        .child(
            col()
                .w_full()
                .h_full()
                .center()
                .gap(8.0)
                .radius(crate::ui::r(8.0))
                .fill(u.bg.alpha(0.85))
                .border(1.0, u.accent)
                .child(icon(&icons::DOWNLOAD, 24.0).color(u.ink).a11y_hidden())
                .child(text(tr("Drop to import")).font(H1).color(u.ink)),
        )
}

// --- toolbar and status row ------------------------------------------------------

/// All, Enabled, Disabled with their counts, as the shared segmented selector.
fn scope(s: &State, u: &Ui) -> El {
    let v = &s.installed;
    let on = s.addons.addons.iter().filter(|a| a.enabled).count();
    let off = s.addons.addons.len() - on;
    if crate::ui::fit() == crate::ui::Fit::Tight {
        // Too narrow for three segments: one fixed 120 dropdown with the current scope.
        let (word, count) = match v.show {
            Show::All => (tr("All"), s.addons.addons.len()),
            Show::Enabled => (tr("Enabled"), on),
            Show::Disabled => (tr("Disabled"), off),
        };
        return u
            .as_block(crate::motion::sinks(row()))
            .key("installed-show")
            .w(120.0)
            .h(32.0)
            .pl(10.0)
            .pr(8.0)
            .gap(6.0)
            .center_y()
            .hover(u.hover)
            .press(u.press_fill())
            .focusable(true)
            .role("button")
            .label(format!("{word} {count}"))
            .cursor(rune::Cursor::Pointer)
            .on_press(|st: &mut State| open_menu(st, Menu::Scope))
            .child(text(word).font(BODY_MED).color(u.ink).truncate().min_w(0.0).a11y_hidden())
            .child(text(count.to_string()).font(SMALL_NUM).color(u.faint).a11y_hidden())
            .child(spacer())
            .child(icon(&icons::CHEVRON_DOWN, 12.0).color(u.muted).a11y_hidden());
    }
    let mut strip = crate::ui::Segmented::new("installed-show", tr("Show"));
    for (show, word, count) in [
        (Show::All, tr("All"), s.addons.addons.len()),
        (Show::Enabled, tr("Enabled"), on),
        (Show::Disabled, tr("Disabled"), off),
    ] {
        strip = strip.part(
            crate::ui::SegPart::new(format!("installed-show-{show:?}"), word)
                .count(count)
                .on(v.show == show)
                .with(move |e| e.on_press(move |st: &mut State| st.installed.show = show)),
        );
    }
    strip.build(u)
}

/// How many filter rows are not at "Any". Search text is not counted.
fn filter_count(s: &State) -> usize {
    let n = &s.installed.notes;
    [
        s.installed.source != Source::Any,
        n.hero.is_some(),
        n.category.is_some(),
        !n.tags_in.is_empty() || !n.tags_out.is_empty(),
        n.list.is_some(),
    ]
    .iter()
    .filter(|on| **on)
    .count()
}

/// The one Filters button: icon, the word at Full width, and the count in a reserved slot.
fn filters_button(s: &State, u: &Ui) -> El {
    let count = filter_count(s);
    let full = crate::ui::fit() == crate::ui::Fit::Full;
    let mut b = u
        .as_block(crate::motion::sinks(row()))
        .key("installed-filters-button")
        .w(if full { 104.0 } else { 48.0 })
        .h(32.0)
        .gap(6.0)
        .center()
        .hover(u.hover)
        .press(u.press_fill())
        .focusable(true)
        .role("button")
        .label(tr("Filters"))
        .help(tr("Filters"))
        .cursor(rune::Cursor::Pointer)
        .on_press(|st: &mut State| open_menu(st, Menu::Filters))
        .child(icon(&icons::SLIDERS_HORIZONTAL, 16.0).color(u.ink).a11y_hidden());
    if full {
        b = b.child(text(tr("Filters")).font(BODY_MED).color(u.ink).a11y_hidden());
    }
    // The count rolls when a filter press changes it (`Ui::count`), in a fixed slot.
    b.child(if count > 0 {
        u.count("installed-filter-count", count, SMALL_NUM, u.accent, 12.0).a11y_hidden()
    } else {
        el().w(12.0)
    })
}

/// Sort: a fixed 136 dropdown at Full width, an icon button narrower.
fn sort_button(s: &State, u: &Ui) -> El {
    let label = tr(s.installed.sort.label());
    if crate::ui::fit() != crate::ui::Fit::Full {
        return u
            .icon_block(&order::ARROW_UP_DOWN, &fill(tr("Sort: {}"), &[label]))
            .key("installed-sort")
            .cursor(rune::Cursor::Pointer)
            .on_press(|st: &mut State| open_menu(st, Menu::Sort));
    }
    u.as_block(crate::motion::sinks(row()))
        .key("installed-sort")
        .w(136.0)
        .h(32.0)
        .pl(10.0)
        .pr(10.0)
        .gap(6.0)
        .center_y()
        .hover(u.hover)
        .press(u.press_fill())
        .focusable(true)
        .role("button")
        .label(fill(tr("Sort: {}"), &[label]))
        .cursor(rune::Cursor::Pointer)
        .on_press(|st: &mut State| open_menu(st, Menu::Sort))
        .child(icon(&order::ARROW_UP_DOWN, 16.0).color(u.ink).a11y_hidden())
        .child(text(label).font(BODY_MED).color(u.ink).truncate().grow(1.0).min_w(0.0).a11y_hidden())
        .child(icon(&icons::CHEVRON_DOWN, 12.0).color(u.muted).a11y_hidden())
}

/// The page's one toolbar line: title, scope, Filters, search, sort, view, import, more.
fn toolbar_line(s: &State, u: &Ui, has_mods: bool) -> El {
    // With no game there is nothing to filter, sort, view or import into: the title alone, so
    // the one action on the screen is Open Settings. The line keeps its height.
    if !s.game_detected {
        return u.page_toolbar(u.page_title(tr("Installed")).pr(8.0), Vec::new(), None, Vec::new());
    }
    let ready = has_mods;
    let dim = |e: El| u.off(e, !ready);
    let view_glyph = if s.installed.layout == layout::Layout::List { &icons::LIST } else { &icons::LAYOUT_GRID };
    let mut actions = vec![
        dim(sort_button(s, u)),
        dim(
            u.icon_block(view_glyph, tr("View"))
                .key("installed-view")
                .cursor(rune::Cursor::Pointer)
                .on_press(move |st: &mut State| {
                    if ready {
                        open_menu(st, Menu::View)
                    }
                }),
        ),
        u.icon_block(&icons::DOWNLOAD, tr("Import mods"))
            .key("installed-import")
            .cursor(rune::Cursor::Pointer)
            .on_press(|st: &mut State| open_menu(st, Menu::Import)),
    ];
    actions.push(
        u.icon_block(&icons::ELLIPSIS, tr("More"))
            .key("installed-bulk")
            .cursor(rune::Cursor::Pointer)
            .on_press(|st: &mut State| open_menu(st, Menu::More)),
    );
    let filters = vec![dim(scope(s, u)), dim(filters_button(s, u))];
    u.page_toolbar(
        u.page_title(tr("Installed")).pr(8.0),
        filters,
        Some(crate::app::page_search(s, u)),
        actions,
    )
}

/// A removable filter for the status row (C11 on, as Browse's): a block with the value in
/// `ink`, then a 12 point x. It sinks while pressed.
fn removable(u: &Ui, key: &str, label: String, clear: fn(&mut State)) -> El {
    u.as_block(crate::motion::sinks(row()))
        .key(key.to_string())
        .h(24.0)
        .max_w(160.0)
        .pl(8.0)
        .pr(6.0)
        .gap(4.0)
        .center_y()
        .hover(u.hover)
        .press(u.press_fill())
        .focusable(true)
        .role("button")
        .label(fill(tr("Remove the filter {}"), &[&label]))
        .cursor(rune::Cursor::Pointer)
        .on_press(clear)
        .child(text(label.clone()).font(LABEL).color(u.ink).truncate().min_w(0.0).shrink().help_when_truncated(label).a11y_hidden())
        .child(icon(&icons::X, 12.0).color(u.muted).a11y_hidden())
}

/// The status row under the toolbar: state chips in a fixed order, then the filter chips,
/// then the shown count. Always 24 high, empty when nothing applies.
fn status_row(s: &State, u: &Ui, idx: &index::Index, shown: usize) -> El {
    let mut left: Vec<El> = Vec::new();
    if let Some(chip) = waiting::status_chip(s, u) {
        left.push(chip);
    }
    if let Some(chip) = search::solo_chip(s, u) {
        left.push(chip);
    }
    if let Some(chip) = safety_review::chip(s, u) {
        left.push(chip);
    }
    let overlaps = s.addons.conflicts.len();
    if overlaps > 0 {
        let label = if overlaps == 1 { tr("1 overlap").to_string() } else { fill(tr("{} overlaps"), &[&overlaps.to_string()]) };
        left.push(
            crate::motion::sinks(u.state_chip(&icons::TRIANGLE_ALERT, &label, crate::ui::Tone::Warn))
                .key("installed-overlaps")
                .hover(u.hover)
                .press(u.press_fill())
                .focusable(true)
                .role("button")
                .cursor(rune::Cursor::Pointer)
                .on_press(|st: &mut State| st.go(Screen::Conflicts)),
        );
    }
    if let Some(chip) = updates_chip(s, u, idx) {
        left.push(chip);
    }
    if s.installed.sort != Sort::LoadOrder && s.addons.addons.len() > 1 {
        // The page is not the load order now, so drag is off: say so where the eye goes after
        // a grip that does not drag, with the way back in the same press.
        left.push(
            crate::motion::sinks(u.state_chip(&order::ARROW_UP_DOWN, tr("Not in load order"), crate::ui::Tone::Quiet))
                .key("installed-sort-chip")
                .hover(u.hover)
                .press(u.press_fill())
                .focusable(true)
                .role("button")
                .label(tr("Sort by load order to drag"))
                .help(tr("Sort by load order to drag"))
                .cursor(rune::Cursor::Pointer)
                .on_press(sort_by_load_order),
        );
    }
    let n = &s.installed.notes;
    let mut chips: Vec<El> = Vec::new();
    if s.installed.source != Source::Any {
        chips.push(removable(u, "installed-chip-source", tr(s.installed.source.label()).to_string(), |st| st.installed.source = Source::Any));
    }
    if let Some(hero) = &n.hero {
        chips.push(removable(u, "installed-chip-hero", hero.clone(), |st| st.installed.notes.hero = None));
    }
    if let Some(category) = &n.category {
        chips.push(removable(u, "installed-chip-category", category.clone(), |st| st.installed.notes.category = None));
    }
    if let Some(tags) = notes::tag_summary(n) {
        chips.push(removable(u, "installed-chip-tag", tags, |st| {
            st.installed.notes.tags_in.clear();
            st.installed.notes.tags_out.clear();
        }));
    }
    if let Some(list) = n.list.as_ref().and_then(|id| n.extras.list(id)) {
        chips.push(removable(u, "installed-chip-list", list.name.clone(), |st| st.installed.notes.list = None));
    }
    let query = s.installed_query.text.trim();
    if !query.is_empty() {
        chips.push(removable(u, "installed-chip-search", format!("\u{201c}{query}\u{201d}"), |st| st.installed_query = TextEdit::new("")));
    }
    let filtering = !chips.is_empty() || s.installed.show != Show::All;
    let room = if crate::ui::fit() == crate::ui::Fit::Full { 3 } else { 1 };
    let total = chips.len();
    for chip in chips.into_iter().take(room) {
        left.push(chip);
    }
    if total > room {
        left.push(
            crate::motion::sinks(u.state_chip(&icons::SLIDERS_HORIZONTAL, &format!("+{}", total - room), crate::ui::Tone::Quiet))
                .key("installed-chip-rest")
                .hover(u.hover)
                .press(u.press_fill())
                .focusable(true)
                .role("button")
                .cursor(rune::Cursor::Pointer)
                .on_press(|st: &mut State| open_menu(st, Menu::Filters)),
        );
    }
    if total > 0 {
        left.push(
            u.action(tr("Clear"), ActionKind::Ghost)
                .key("installed-clear-filters")
                .h(24.0)
                .px(8.0)
                .cursor(rune::Cursor::Pointer)
                .on_press(|st: &mut State| {
                    st.installed_query = TextEdit::new("");
                    st.installed.source = Source::Any;
                    notes::clear(st);
                }),
        );
    }
    let right = filtering.then(|| {
        text(fill(tr("{} of {} shown"), &[&shown.to_string(), &s.addons.addons.len().to_string()]))
            .font(SMALL_NUM)
            .color(u.muted)
            .min_w(112.0)
            .align(rune::Align::End)
    });
    u.status_row("installed-status", left, right)
}

/// Updates as a status chip: "{n} updates" opens Update all; while running, the progress and a
/// cancel x, at one fixed minimum width in both states.
fn updates_chip(s: &State, u: &Ui, idx: &index::Index) -> Option<El> {
    let updates = &s.installed.updates;
    if updates.running.is_some() {
        let left = updates.queue.len();
        let label = if update_cancelling(s) {
            tr("Cancelling").to_string()
        } else if left == 0 {
            tr("Updating").to_string()
        } else {
            fill(tr("Updating, {} more"), &[&left.to_string()])
        };
        return Some(
            u.state_chip_busy(&label)
                .key("installed-update-all")
                .min_w(136.0)
                .pr(2.0)
                .child(spacer())
                .child(
                    u.icon_button(&icons::X, if left == 0 { tr("Cancel") } else { tr("Cancel all") })
                        .key("installed-update-cancel")
                        .size(20.0, 20.0)
                        .focusable(!update_cancelling(s))
                        .help(if left == 0 { tr("Cancel") } else { tr("Cancel all") })
                        .cursor(rune::Cursor::Pointer)
                        .on_press(cancel_updates),
                ),
        );
    }
    let slots = available_updates_in(s, idx);
    if slots.is_empty() {
        return None;
    }
    let label = if slots.len() == 1 { tr("1 update").to_string() } else { fill(tr("{} updates"), &[&slots.len().to_string()]) };
    Some(
        crate::motion::sinks(u.state_chip(&icons::ARROW_UP, &label, crate::ui::Tone::Accent))
            .key("installed-update-all")
            .min_w(136.0)
            .hover(u.hover)
            .press(u.press_fill())
            .focusable(true)
            .role("button")
            .cursor(rune::Cursor::Pointer)
            .on_press(move |st: &mut State| ask(st, Confirm::UpdateAll(slots.clone()))),
    )
}

/// A 32 point secondary button with an optional leading icon and a trailing chevron.
fn dropdown_button(u: &Ui, key: &str, label: &str, glyph: Option<&'static rune::Icon>) -> El {
    let mut b = u
        .as_block(crate::motion::sinks(row()))
        .key(key)
        .h(32.0)
        .pl(if glyph.is_some() { 10.0 } else { 12.0 })
        .pr(10.0)
        .gap(6.0)
        .center_y()
        .hover(u.hover)
        .press(u.press_fill())
        .focusable(true)
        .role("button")
        .label(label)
        .cursor(rune::Cursor::Pointer);
    if let Some(glyph) = glyph {
        b = b.child(icon(glyph, 16.0).color(u.ink).a11y_hidden());
    }
    b.child(text(label.to_string()).font(BODY).color(u.ink).a11y_hidden())
        .child(icon(&icons::CHEVRON_DOWN, 14.0).color(u.muted).a11y_hidden())
}

/// The mods a bulk switch changes: the selection when there is one, else every shown mod,
/// leaving out the ones already in the wanted state.
fn bulk_targets(s: &State, enable: bool) -> Vec<&AddonRow> {
    let base: Vec<&AddonRow> = if s.installed.selected.is_empty() {
        shown_addons(s)
    } else {
        s.addons
            .addons
            .iter()
            .filter(|addon| s.installed.selected.contains(&addon.slot))
            .collect()
    };
    base.into_iter().filter(|addon| addon.enabled != enable).collect()
}

/// Ask before a bulk switch, unless the user said not to.
fn ask_bulk(st: &mut State, enable: bool) {
    st.installed.menu = None;
    if bulk_targets(st, enable).is_empty() {
        return;
    }
    if st.prefs.skip_confirm.contains(SKIP_BULK) {
        apply_bulk(st, enable);
    } else {
        st.installed.dont_ask = false;
        st.installed.bulk = Some(enable);
    }
}

/// Turn the bulk targets on or off. Each one is the same single rename the card switch does
/// (`deadlock_core::addons::set_enabled`), reported once in a recap.
fn apply_bulk(st: &mut State, enable: bool) {
    st.installed.bulk = None;
    if st.demo {
        st.status = "Demo library: nothing was changed.".to_string();
        return;
    }
    // Turning several off while the game holds them: each one waits as its own change.
    if !enable && waiting::must_wait(st) {
        let slots: Vec<u16> = bulk_targets(st, false).into_iter().map(|addon| addon.slot).collect();
        waiting::offer(st, deadlock_core::pending::PendingKind::TurnOff, slots, false);
        st.installed.selected.clear();
        return;
    }
    if crate::screens::settings::watch::refuse_while_running(st) {
        return;
    }
    let targets: Vec<(u16, String)> = bulk_targets(st, enable)
        .into_iter()
        .map(|addon| (addon.slot, display_name(st, addon)))
        .collect();
    // Every card moves to its new group now. Only a single switch holds its place: after a bulk
    // one the held cards all sat under the wrong heading until the group was opened again.
    hold::release(st);
    switch_slots(st, targets, enable);
    st.installed.selected.clear();
}

/// Turn these slots on or off in one pass: the same single rename the card switch does
/// (`deadlock_core::addons::set_many`), reported once in a recap and put behind Undo. The
/// caller has already checked demo mode and a running game. Returns the slots that changed.
pub(super) fn switch_slots(st: &mut State, targets: Vec<(u16, String)>, enable: bool) -> Vec<u16> {
    if !enable && waiting::must_wait(st) {
        let slots = targets.iter().map(|(slot, _)| *slot).collect();
        waiting::offer(st, deadlock_core::pending::PendingKind::TurnOff, slots, false);
        return Vec::new();
    }
    let Some(game_root) = st.game_root.clone() else {
        st.status = "Set the game folder in Settings first.".to_string();
        return Vec::new();
    };
    let wanted: BTreeMap<u16, bool> = targets.iter().map(|(slot, _)| (*slot, enable)).collect();
    let names: BTreeMap<u16, String> = targets.into_iter().collect();
    let mut recap = search::Recap::new(if enable {
        format!("Turned on {} mods", wanted.len())
    } else {
        format!("Turned off {} mods", wanted.len())
    });
    let mut changed = Vec::new();
    match deadlock_core::addons::set_many(&game_root, &wanted, true) {
        Ok(report) => {
            crate::screens::settings::product::switched(st, report.done.iter().map(|done| done.slot), &wanted);
            changed = report.done.iter().map(|done| done.slot).collect();
            for done in &report.done {
                recap
                    .done
                    .push(names.get(&done.slot).cloned().unwrap_or_else(|| done.to.clone()));
            }
            for (slot, error) in &report.failed {
                recap.failed.push((
                    names.get(slot).cloned().unwrap_or_else(|| format!("Slot {}", deadlock_core::addons::slot_label(*slot))),
                    error.clone(),
                ));
            }
            if !report.done.is_empty() {
                st.installed.last_undo = Some(Undo::Toggle(report.done));
                st.installed.undo_fresh = true;
            }
        }
        Err(error) => recap.stopped = Some(error.to_string()),
    }
    st.status = format!(
        "Turned {} {} mods.",
        if enable { "on" } else { "off" },
        recap.done.len()
    );
    if recap.any() {
        st.installed.recap = Some(recap);
    }
    rescan(st);
    changed
}

pub(super) fn open_menu(st: &mut State, menu: Menu) {
    st.installed.menu = if st.installed.menu == Some(menu) {
        None
    } else {
        Some(menu)
    };
    if matches!(menu, Menu::Import | Menu::Managers) {
        importer::start_detect(st);
    }
    if menu == Menu::More && !st.demo {
        st.installed.trash.entries = trash::list_trash(&trash_dir());
    }
}

// --- empty state ---------------------------------------------------------------

fn empty(u: &Ui) -> El {
    u.empty_state(
        "",
        tr("No mods installed"),
        tr("Find mods in Browse, or import the ones you have."),
        Some(
            row()
                .key("installed-empty")
                .gap(8.0)
                .center_y()
                .child(
                    u.icon_action(&icons::COMPASS, tr("Browse mods"), ActionKind::Secondary)
                        .key("installed-browse")
                        .cursor(rune::Cursor::Pointer)
                        .on_press(|st: &mut State| st.go(Screen::Browse)),
                )
                .child(
                    dropdown_button(u, "installed-import-managers", tr("Import"), Some(&icons::DOWNLOAD))
                        .on_press(|st: &mut State| open_menu(st, Menu::Import)),
                ),
        ),
    )
}

// --- groups and cards ----------------------------------------------------------

/// Which section of the page a card sits in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Enabled,
    Disabled,
}

/// One section: the head with its count, then the cards or rows.
fn section(s: &State, u: &Ui, idx: &std::rc::Rc<index::Index>, which: Section, cards: &[&layout::Group], count: usize) -> El {
    let collapsed = match which {
        Section::Enabled => s.installed.collapsed_enabled,
        Section::Disabled => s.installed.collapsed_disabled,
    };
    let label = match which {
        Section::Enabled => "Enabled",
        Section::Disabled => "Disabled",
    };
    let head = row()
        .key(format!("group-{}", label.to_lowercase()))
        .h(24.0)
        // Lit under the pointer like every row; the padding sits outside the text's place.
        .pl(6.0)
        .ml(-6.0)
        .radius(crate::ui::r(4.0))
        .hover(u.hover)
        .press(u.press_fill())
        .gap(6.0)
        .center_y()
        .focusable(true)
        .role("button")
        .checked(!collapsed)
        .label(fill(tr("{}, {} mods"), &[tr(label), &count.to_string()]))
        .cursor(rune::Cursor::Pointer)
        .on_press(move |st: &mut State| match which {
            Section::Enabled => st.installed.collapsed_enabled = !st.installed.collapsed_enabled,
            Section::Disabled => st.installed.collapsed_disabled = !st.installed.collapsed_disabled,
        })
        .child(
            icon(
                if collapsed {
                    &icons::CHEVRON_RIGHT
                } else {
                    &icons::CHEVRON_DOWN
                },
                16.0,
            )
            .color(u.faint)
            .a11y_hidden(),
        )
        .child(
            text(tr(label))
                .font(crate::ui::SECTION)
                .color(u.prose)
                .a11y_hidden(),
        );
    let c = col().w_full().gap(8.0).child(head);
    if collapsed {
        return c;
    }
    // One key per section, whatever it holds: keyed by its first mod, a switch that moved the
    // first mod across made the whole list new (laid out again from scratch over several
    // commits).
    let block = match which {
        Section::Enabled => "installed-rows-on",
        Section::Disabled => "installed-rows-off",
    };
    c.child(cards_block(s, u, idx, cards, block.to_string()))
}

/// A set of cards drawn the page's way: the grid, or the list rows. Only the rows near the
/// viewport are built (`virtual_rows`): a library of hundreds of mods built every card on
/// every commit, 17 to 19 ms of view at 300 mods on an M-series Mac.
fn cards_block(s: &State, u: &Ui, idx: &std::rc::Rc<index::Index>, cards: &[&layout::Group], block: String) -> El {
    let _ = u;
    // What the row builders keep: each card's group key and slots, in order. Rows look their
    // mods up by slot when they build, so they never hold on to the state they were made from.
    let entries: std::rc::Rc<Vec<CardSlots>> = std::rc::Rc::new(
        cards
            .iter()
            .map(|card| CardSlots { key: card.key.clone(), slots: card.addons.iter().map(|a| a.slot).collect() })
            .collect(),
    );
    let first = entries.first().and_then(|e| e.slots.first()).copied().unwrap_or(0);
    let growth = rune::GrowthSpec { spring: rune::GROWTH, edge: rune::edge::NO_MASK };
    let (keys, build, idx) = (entries.clone(), entries.clone(), idx.clone());
    if s.installed.layout.is_cards() {
        let cols = s.installed.layout.columns();
        // The block's width, settled in the same commit; before any layout, the page's.
        let width = rune::memo::layout_with(&block, |r| r[2].round())
            .or_else(|| rune::memo::layout_with("installed-page", |r| (r[2] - 2.0 * PAGE_X).round()))
            .unwrap_or(1016.0);
        let card_w = ((width - GRID_GAP * (cols as f32 - 1.0)) / cols as f32).max(1.0);
        // A card: its 16:9 image inside a 1 pt frame, then the fixed footer.
        let card_h = (card_w - 2.0) * 9.0 / 16.0 + card_text_h(s) + 2.0;
        // One card and its gap, from the last layout when the first card is built, so a drag
        // steps card by card.
        let pitch = rune::memo::layout_size(&format!("addon-{first:02}"))
            .map(|[w, h]| [w + GRID_GAP, h + GRID_GAP])
            .unwrap_or([card_w + GRID_GAP, card_h + GRID_GAP]);
        let rows = entries.len().div_ceil(cols);
        col().key(block).w_full().growth(growth).virtual_rows(
            rows,
            card_h + GRID_GAP,
            // Rows keep their place, not their first mod: keyed by the first mod, a switch that
            // moved one card to the other section gave every row below it a new key, and the
            // list mounted them again over several commits.
            move |_s: &State, i| -> std::borrow::Cow<'_, str> { std::borrow::Cow::Owned(format!("installed-row-{i}")) },
            move |s: &State, i| {
                let u = Ui::new();
                let mut grid = el().w_full().equal_columns(cols).gap(GRID_GAP);
                if i + 1 < rows {
                    grid = grid.pb(GRID_GAP);
                }
                for entry in build.iter().skip(i * cols).take(cols) {
                    if let Some(card) = entry.group(s, &idx) {
                        grid = grid.child(card_view(s, &u, &idx, &card, pitch, cols));
                    }
                }
                grid
            },
        )
    } else {
        col().key(block).w_full().growth(growth).virtual_rows(
            entries.len(),
            LIST_ROW_H,
            move |_s: &State, i| -> std::borrow::Cow<'_, str> {
                // The row's own key, so a row keeps its identity as before.
                let slot = keys.get(i).and_then(|e| e.slots.first()).copied().unwrap_or(0);
                std::borrow::Cow::Owned(format!("addon-row-{slot:02}"))
            },
            move |s: &State, i| {
                let u = Ui::new();
                match build.get(i).and_then(|entry| entry.group(s, &idx)) {
                    Some(card) => layout::list_row(s, &u, &idx, &card),
                    None => el(),
                }
            },
        )
    }
}

/// Whether cards carry their detail line ("by author · hero").
fn card_details(s: &State) -> bool {
    s.installed.layout != layout::Layout::Compact && !s.installed.hide_details
}

/// The fixed footer under a card's image: 56 with the detail line, 40 without.
fn card_text_h(s: &State) -> f32 {
    if card_details(s) { 56.0 } else { 40.0 }
}
/// One row of the list look.
const LIST_ROW_H: f32 = layout::ROW_H;

/// A card as the row builders keep it: no borrow of the state.
struct CardSlots {
    key: Option<String>,
    slots: Vec<u16>,
}

impl CardSlots {
    /// The card again from the state a row builds from, or `None` when a mod has gone.
    fn group<'a>(&self, s: &'a State, idx: &index::Index) -> Option<layout::Group<'a>> {
        let addons: Option<Vec<&AddonRow>> = self.slots.iter().map(|&slot| idx.addon(s, slot)).collect();
        Some(layout::Group { key: self.key.clone(), addons: addons.filter(|a| !a.is_empty())? })
    }
}

/// A control that shows on hover: always when `shown` (picking, its menu open, a scene's
/// pinned hover), else faded in by the nearest `hover_group` (the card or row), which also
/// lights when keyboard focus is inside. Paint only: hovering commits nothing and moves nothing.
pub(crate) fn hover_reveal(control: El, shown: bool) -> El {
    if shown { control.opacity(1.0) } else { control.group_opacity(0.0, 1.0) }
}

/// The library entry for a slot, if its file still matches.
pub fn meta_for<'a>(s: &'a State, addon: &AddonRow) -> Option<&'a ModMeta> {
    s.installed.library.find(addon.slot, addon.size_bytes)
}

/// Open a mod's details over Installed, as a card press does in Browse: from its picture or
/// "Open mod page" in its menu. A mod with no GameBanana id (put there by hand) has no page,
/// so nothing opens.
pub(crate) fn open_page(st: &mut State, slot: u16) {
    st.installed.menu = None;
    let Some(addon) = st.addons.addons.iter().find(|addon| addon.slot == slot) else {
        return;
    };
    let Some((id, name, author, image)) = meta_for(st, addon).and_then(|meta| {
        Some((meta.gamebanana_id?, meta.name.clone(), meta.author.clone(), meta.thumbnail_url.clone()))
    }) else {
        return;
    };
    crate::screens::browse::open_over_page(st, id, &name, author.as_deref(), image);
}

/// A mod's picture as a button that opens its details (`open_page`): hover, press, the hand
/// cursor, a name for screen readers and Enter or Space when focused.
pub(crate) fn page_button(u: &Ui, e: El, slot: u16, name: &str) -> El {
    u.pressable_card(e)
        .focusable(true)
        .role("button")
        .label(fill(tr("Open {}"), &[name]))
        .on_press(move |st: &mut State| open_page(st, slot))
        .on_key(move |st: &mut State, ev: &rune::KeyEvent, _| {
            if ev.key == rune::Key::Enter {
                open_page(st, slot);
                return true;
            }
            false
        })
}

/// The name of a slot Sigil has no record of: what its files change, as the hero guess read
/// them from the VPK (`Unknown Haze mod`, `Unknown HUD mod`), else `Unknown mod`.
pub fn unknown_name(s: &State, addon: &AddonRow) -> String {
    use deadlock_core::mod_heroes::Payload;
    use crate::screens::settings::i18n::{fill, tr};
    let answer = s.installed.notes.guess.answers.get(&(addon.slot, addon.size_bytes));
    let what = match answer.map(|answer| &answer.payload) {
        Some(Payload::Hero(hero)) => Some(hero.clone()),
        Some(Payload::General(kind)) => Some(tr(kind.label()).to_string()),
        _ => match notes::hero_guess::heroes_of(s, addon).as_slice() {
            [hero] => Some(hero.clone()),
            _ => None,
        },
    };
    match what {
        Some(what) => fill(tr("Unknown {} mod"), &[&what]),
        None => tr("Unknown mod").to_string(),
    }
}

/// The detail line of a slot Sigil has no record of: where it likely came from, its size and
/// the date of its file, so the player can tell what it is before switching it off.
pub fn unknown_detail(s: &State, addon: &AddonRow) -> String {
    use crate::screens::settings::i18n::tr;
    let mut parts = vec![tr("Put there by another tool or by hand").to_string(), addon.size_label()];
    let modified = s
        .installed
        .notes
        .guess
        .answers
        .get(&(addon.slot, addon.size_bytes))
        .map(|answer| (answer.modified_nanos / 1_000_000_000) as i64)
        .filter(|seconds| *seconds > 0);
    if let Some(seconds) = modified {
        let date = crate::prefs::show_local_date(seconds);
        if !date.is_empty() {
            parts.push(date);
        }
    }
    parts.join("  ·  ")
}

/// One card: a 16:9 preview with the selection box, warning buttons and the "more" button,
/// the slot number and an update chip on it; the name, a line of detail and the switch below.
/// A variant group shows the file it is playing and how many it holds.
fn card_view(s: &State, u: &Ui, idx: &index::Index, card: &layout::Group, pitch: [f32; 2], cols: usize) -> El {
    let addon = card.primary();
    let slot = addon.slot;
    let enable = !addon.enabled;
    let meta = idx.meta(s, addon);
    let compact = s.installed.layout == layout::Layout::Compact;
    let inner = (crate::ui::r(CARD_RADIUS) - 1.0).max(0.0);
    let name = meta
        .map(|meta| meta.name.clone())
        .unwrap_or_else(|| unknown_name(s, addon));
    let mut detail = match (meta, meta.and_then(|meta| meta.author.as_deref())) {
        (_, Some(author)) => format!("by {author}"),
        (Some(_), None) => format!("{}  ·  {}", slot_file_name(addon), addon.size_label()),
        (None, None) => unknown_detail(s, addon),
    };
    if card.is_variants() {
        let on = card.addons.iter().filter(|addon| addon.enabled).count();
        detail = if on > 1 {
            crate::screens::settings::i18n::fill(
                crate::screens::settings::i18n::tr("{} of {} files on"),
                &[&on.to_string(), &card.addons.len().to_string()],
            )
        } else {
            format!("{} files  ·  {}", card.addons.len(), notes::label_for_in(s, idx, addon))
        };
    } else if let Some(hero) = idx.extra_ref(s, addon).and_then(|e| e.hero.as_deref()) {
        detail = format!("{detail}  ·  {hero}");
    }
    let menu_open = s.installed.menu == Some(Menu::Card(slot));
    let hovered = s.installed.hovered == Some(slot);
    let selecting = !s.installed.selected.is_empty();
    let selected = s.installed.selected.contains(&slot);
    let show_more = menu_open || hovered;

    // The preview: image, or a placeholder; dimmed while the mod is off.
    let preview_key = notes::preview_key_in(s, idx, addon);
    let pixels = preview_key
        .as_ref()
        .and_then(|key| s.thumbnails.get(key));
    let base = el()
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .corners([inner, inner, 0.0, 0.0])
        .a11y_hidden();
    // A picture still decoding keeps the placeholder's box (C10), then fades in over it.
    let ready = pixels.filter(|p| {
        let ready = p.is_ready();
        if !ready {
            p.prefetch();
        }
        ready
    });
    let image = match ready {
        Some(pixels) => base
            .key(format!("installed-thumb-{slot:02}"))
            .pixels_fit(pixels, SurfaceFit::Fill)
            .transition(crate::motion::image_in()),
        None if pixels.is_some() => base.key(format!("installed-thumb-wait-{slot:02}")).fill(Color::WHITE.alpha(0.03)),
        None => base
            .key(format!("installed-thumb-none-{slot:02}"))
            .fill(Color::WHITE.alpha(0.03))
            .center()
            .child(icon(&icons::PACKAGE, if compact { 18.0 } else { 22.0 }).color(u.faint.alpha(0.55))),
    };
    let chip = row()
        .h(20.0)
        .px(6.0)
        .center_y()
        .radius(crate::ui::r(6.0))
        .fill(Color::BLACK.alpha(0.6))
        .a11y_hidden()
        .child(
            text(deadlock_core::addons::slot_label(slot))
                .font(MICRO)
                .color(Color::WHITE.alpha(0.86)),
        );
    // The "more" button sits on the image's corner and shows on hover, so the name keeps
    // the footer's full width.
    let more = crate::motion::sinks(el())
        .key(format!("installed-more-{slot:02}"))
        .size(28.0, 28.0)
        .center()
        .radius(crate::ui::r(8.0))
        .fill(Color::BLACK.alpha(if menu_open { 0.78 } else { 0.6 }))
        .hover(Color::BLACK.alpha(0.78))
        .press(u.press_fill())
        .focusable(true)
        .role("button")
        .label(format!("More for {name}"))
        .cursor(rune::Cursor::Pointer)
        .on_press(move |st: &mut State| open_menu(st, Menu::Card(slot)))
        .child(icon(&icons::ELLIPSIS, 16.0).color(Color::WHITE.alpha(0.9)).a11y_hidden());
    let more = hover_reveal(more, show_more);
    // The selection box shows on hover, and on every card once one is picked.
    let pick_box = el()
        .key(format!("installed-pick-{slot:02}"))
        .size(28.0, 28.0)
        .center()
        .focusable(true)
        .role("checkbox")
        .checked(selected)
        .label(format!("Select {name}"))
        .cursor(rune::Cursor::Pointer)
        .on_press_tx(move |st: &mut State, tx: &mut Tx| pick(st, slot, tx.mods().shift))
        .child(check_box(u, selected, true));
    let pick_box = hover_reveal(pick_box, hovered || selecting);
    let mut media = el()
        .key(format!("installed-media-{slot:02}"))
        .w_full()
        .aspect_ratio(16.0 / 9.0)
        .child(image);
    if selecting {
        // While picking, a press anywhere on the preview picks the card.
        media = media
            .cursor(rune::Cursor::Pointer)
            .on_press_tx(move |st: &mut State, tx: &mut Tx| pick(st, slot, tx.mods().shift));
    } else if card.is_variants() {
        // A multi-file card opens its file list (or its page, as Settings chooses).
        let key = card.key.clone();
        media = media
            .cursor(rune::Cursor::Pointer)
            .on_press(move |st: &mut State| layout::open_group(st, key.clone(), slot));
    } else if meta.is_some_and(|meta| meta.gamebanana_id.is_some()) {
        // A press on the picture opens the mod's details over Installed, as in Browse. The grip,
        // the box and the buttons on it keep their own presses and the grip its drag.
        media = page_button(u, media, slot, &name);
    }
    if !addon.enabled && pixels.is_some() {
        // Off mods read quieter: the preview sits under a dark wash.
        media = media.child(
            el().key(format!("installed-wash-{slot:02}"))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .corners([inner, inner, 0.0, 0.0])
                .fill(Color::BLACK.alpha(0.42))
                .a11y_hidden(),
        );
    }
    let mut bottom = row().w_full().gap(6.0).center_y();
    if !s.installed.hide_slot {
        bottom = bottom.child(chip);
    }
    if let Some(update) = update_mark(s, u, idx, addon) {
        bottom = bottom.child(update);
    }
    if let Some(merged) = tools::merged_chip(s, u, slot) {
        bottom = bottom.child(merged);
    }
    if let Some(twice) = folder_fix::twice_mark(s, u, slot) {
        bottom = bottom.child(twice);
    }
    let mut top = row().w_full().items_start().gap(4.0).child(pick_box);
    let dragging = s.installed.drag.is_some_and(|d| d.slot == slot);
    // The grip keeps its box in every sort, so the marks never shift; outside Load order it
    // switches the sort back (`drag::grip`).
    top = top.child(drag::grip(s, u, slot, addon.enabled, pitch, cols, dragging, hovered));
    // One row of marks, warnings first, at most three (two on small cards): the rest fold
    // into "+N", which opens the card menu. It never wraps, so every card keeps one height.
    let cap = if compact { 2 } else { 3 };
    let all: Vec<El> = warning_buttons(s, u, addon, true).into_iter().chain(card_marks_in(s, u, idx, addon, true)).collect();
    let total = all.len();
    let shown_marks = if total > cap { cap - 1 } else { total };
    let mut marks = row().grow(1.0).shrink().min_w(0.0).gap(4.0).justify_end();
    for mark in all.into_iter().take(shown_marks) {
        marks = marks.child(mark);
    }
    if total > cap {
        let rest = total - shown_marks;
        marks = marks.child(
            crate::motion::sinks(el())
                .key(format!("installed-marks-more-{slot:02}"))
                .size(28.0, 28.0)
                .center()
                .radius(crate::ui::r(4.0))
                .fill(Color::BLACK.alpha(0.6))
                .hover(Color::BLACK.alpha(0.78))
                .press(u.press_fill())
                .focusable(true)
                .role("button")
                .label(fill(tr("{} more"), &[&rest.to_string()]))
                .help(fill(tr("{} more"), &[&rest.to_string()]))
                .cursor(rune::Cursor::Pointer)
                .on_press(move |st: &mut State| open_menu(st, Menu::Card(slot)))
                .child(text(format!("+{rest}")).font(MICRO).color(Color::WHITE.alpha(0.9)).a11y_hidden()),
        );
    }
    top = top.child(marks);
    let media = media.child(
        col()
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .inset(6.0, 6.0)
            .child(top.child(el().w(6.0)).child(more))
            .child(spacer())
            .child(bottom.pl(2.0).pb(2.0)),
    );
    let members: Vec<u16> = card.addons.iter().map(|addon| addon.slot).collect();
    let chosen = slot;
    let is_variants = card.is_variants();
    let switch = u
        .toggle(addon.enabled)
        .key(format!("toggle-{slot:02}"))
        // A press flips it and leaves focus where it was (as a web switch that prevents the
        // default on mousedown). Taking focus was a commit of its own: a second full rebuild of
        // the library per toggle. Tab still reaches it.
        .keeps_text_selection()
        .label(format!(
            "{} {name}",
            if addon.enabled { "Turn off" } else { "Turn on" }
        ))
        .cursor(rune::Cursor::Pointer)
        .on_press(move |st: &mut State| {
            if is_variants {
                layout::group_switch(st, &members, enable, chosen)
            } else {
                enable::switch(st, slot, enable)
            }
        });

    let mut text_col = col().grow(1.0).min_w(0.0).gap(2.0).child(
        text(name.clone())
            .font(BODY_MED)
            .color(if addon.enabled { u.ink } else { u.prose })
            .truncate()
            .help_when_truncated(name.clone()),
    );
    if card_details(s) {
        text_col = text_col.child(text(detail).font(SMALL).color(u.muted).truncate());
    }
    // A fixed footer: the same height on every card of a layout, whatever buttons it holds.
    let mut footer = row()
        .w_full()
        .h(card_text_h(s))
        .pl(12.0)
        .pr(10.0)
        .gap(6.0)
        .center_y()
        .child(text_col);
    if card.is_variants() {
        let key = card.key.clone();
        footer = footer.child(
            u.icon_button(&icons::LAYERS, "Choose the file")
                .key(format!("installed-variants-{slot:02}"))
                .cursor(rune::Cursor::Pointer)
                .on_press(move |st: &mut State| layout::open_group(st, key.clone(), slot)),
        );
    }
    if let Some(play) = sound::button(s, u, addon) {
        footer = footer.child(play);
    }
    footer = footer.child(el().w(2.0)).child(switch);

    // A drop target gets a 2 pt insertion line in the gutter beside it (after it when moving
    // later, before it when earlier). Its own border does not change.
    let drop = drag::drop_mark(s, slot, addon.enabled);
    let mut card_el = col()
        .key(format!("addon-{slot:02}"))
        .min_w(0.0)
        .padding(1.0)
        .radius(crate::ui::r(CARD_RADIUS))
        .fill(if selected { u.selected } else { u.well })
        .border(1.0, if selected { u.accent.alpha(0.85) } else { Color::WHITE.alpha(0.07) })
        // Hover paints the reveals below (`hover_reveal`) without running the view: a commit per
        // card crossed rebuilt the whole library and lagged a large one.
        .hover_group()
        .child(media)
        .child(footer);
    if let Some(after) = drop {
        let gutter = GRID_GAP / 2.0 + 1.0;
        let line = el()
            .key(format!("installed-drop-line-{slot:02}"))
            .w(2.0)
            .fill(u.accent)
            .a11y_hidden();
        // pin: left, top, right, bottom.
        card_el = card_el.child(if after {
            line.pin(None, Some(0.0), Some(-gutter), Some(0.0))
        } else {
            line.pin(Some(-gutter), Some(0.0), None, Some(0.0))
        });
    }
    drag::lift(card_el, dragging)
}

/// The quiet marks on a preview corner: pinned, loads first, mature. Not buttons.
/// A mark's box: a dark plate over a preview, or a quiet outlined square on a list row, where a
/// dark plate on the flat background reads heavier than the mod's name.
pub(super) fn mark_box(u: &Ui, e: El, on_image: bool) -> El {
    if on_image {
        e.size(28.0, 28.0).center().radius(crate::ui::r(4.0)).fill(Color::BLACK.alpha(0.6))
    } else {
        e.size(24.0, 24.0).center().radius(crate::ui::r(4.0)).border(1.0, u.hair_strong)
    }
}

/// A mark's glyph colour when it carries no warning tone.
pub(super) fn mark_ink(u: &Ui, on_image: bool) -> Color {
    if on_image { Color::WHITE.alpha(0.9) } else { u.muted }
}

pub(super) fn card_marks_in(s: &State, u: &Ui, idx: &index::Index, addon: &AddonRow, on_image: bool) -> Vec<El> {
    let Some(extra) = idx.extra_ref(s, addon) else { return Vec::new(); };
    let mut marks = Vec::new();
    // Fixed priority; the caller caps how many show and folds the rest into "+N".
    for (glyph, label, on) in [
        (&icons::ARROW_UP, "Loads first", addon.enabled && extra.always_first),
        (&icons::PIN, "Pinned", extra.pinned),
        (&icons::EYE, "NSFW", extra.is_nsfw()),
        (&icons::HEART, "Saved", extra.favorite),
    ] {
        if !on {
            continue;
        }
        marks.push(
            mark_box(u, el().key(format!("installed-mark-{label}-{:02}", addon.slot)), on_image)
                .help(tr(label))
                .label(tr(label))
                .child(icon(glyph, if on_image { 14.0 } else { 13.0 }).color(mark_ink(u, on_image)).a11y_hidden()),
        );
    }
    marks
}

/// The small warning buttons on a preview corner: the safety scan and the compatibility
/// review, when either has something to say about this mod.
pub(super) fn warning_buttons(s: &State, u: &Ui, addon: &AddonRow, on_image: bool) -> Vec<El> {
    let mut buttons = Vec::new();
    // A change waiting for the game to close comes first, so it is never folded away.
    if let Some(mark) = waiting::mark(s, u, addon.slot, on_image) {
        buttons.push(mark);
    }
    if let Some(badge) = enable::hidden_badge(s, u, addon.slot, on_image) {
        buttons.push(badge);
    }
    if let Some(badge) = req_order::badge(s, u, addon.slot, on_image) {
        buttons.push(badge);
    }
    if let Some(badge) = overlap::badge(s, u, addon.slot, on_image) {
        buttons.push(badge);
    }
    let scan = s
        .installed
        .tools
        .scans
        .get(&(addon.slot, addon.size_bytes))
        .filter(|report| report.error.is_none() && report.worst().is_some());
    if let Some(report) = scan {
        let worst = report.worst().unwrap_or(deadlock_core::mod_safety::Risk::Script);
        let slot = addon.slot;
        buttons.push(
            mark_box(u, crate::motion::sinks(el()).key(format!("installed-safety-{:02}", addon.slot)), on_image)
                .hover(if on_image { Color::BLACK.alpha(0.78) } else { u.hover })
                .focusable(true)
                .role("button")
                .label(format!(
                    "{} files inside",
                    report.findings.len() + report.more
                ))
                .cursor(rune::Cursor::Pointer)
                .on_press(move |st: &mut State| tools::open_scan(st, slot))
                .child(
                    icon(&icons::SHIELD, 14.0)
                        .color(if worst == deadlock_core::mod_safety::Risk::Program {
                            u.rose
                        } else {
                            u.amber
                        })
                        .a11y_hidden(),
                ),
        );
    }
    if s.installed
        .tools
        .health
        .as_ref()
        .is_some_and(|health| {
            health
                .reviews
                .iter()
                .any(|review| review.slot == addon.slot && !review.is_clear())
        })
    {
        buttons.push(
            mark_box(u, crate::motion::sinks(el()).key(format!("installed-health-{:02}", addon.slot)), on_image)
                .hover(if on_image { Color::BLACK.alpha(0.78) } else { u.hover })
                .press(u.press_fill())
                .focusable(true)
                .role("button")
                .label("Paths the game no longer has")
                .cursor(rune::Cursor::Pointer)
                .on_press(|st: &mut State| tools::open_health(st))
                .child(icon(&icons::TRIANGLE_ALERT, 14.0).color(u.amber).a11y_hidden()),
        );
    }
    buttons
}

/// The shared check box (`Ui::checkbox`); `on_image` draws it over a preview.
pub(super) fn check_box(u: &Ui, on: bool, on_image: bool) -> El {
    if on_image { u.checkbox_on_image(on) } else { u.checkbox(on) }
}

/// "Update", "Queued", "Updating" or "Update failed" on the preview, when it applies.
fn update_mark(s: &State, u: &Ui, idx: &index::Index, addon: &AddonRow) -> Option<El> {
    let slot = addon.slot;
    let updates = &s.installed.updates;
    let cancellable = updates.running == Some(slot) || updates.queue.contains(&slot);
    let (label, glyph, live) = if updates.running == Some(slot) {
        (if update_cancelling(s) { tr("Cancelling") } else { tr("Updating") }, &icons::HISTORY, false)
    } else if updates.queue.contains(&slot) {
        (tr("Queued"), &icons::HISTORY, false)
    } else if !s.shell.w4.update_badges {
        // Settings > Show mod update badges is off: no Update mark (a running update still shows).
        return None;
    } else if update_for_in(s, idx, addon).is_some() {
        if updates.failed.contains_key(&slot) {
            ("Update failed", &icons::TRIANGLE_ALERT, true)
        } else {
            ("Update", &icons::ARROW_UP, true)
        }
    } else {
        return None;
    };
    let mut chip = row()
        .key(format!("installed-update-{slot:02}"))
        .h(20.0)
        // One width for Update, Queued, Updating and Failed, so the chip never resizes.
        .min_w(72.0)
        .pl(5.0)
        .pr(7.0)
        .gap(4.0)
        .center_y()
        .radius(crate::ui::r(4.0))
        .fill(Color::BLACK.alpha(0.6))
        .label(format!("{label} {}", display_name_in(s, idx, addon)))
        // A running update pulses; a still glyph reads as hung.
        .child(if updates.running == Some(slot) { u.busy() } else { icon(glyph, 12.0).color(Color::WHITE.alpha(0.9)).a11y_hidden() })
        .child(text(label).font(MICRO).color(Color::WHITE.alpha(0.9)).a11y_hidden());
    if live {
        chip = chip
            .hover(Color::BLACK.alpha(0.78))
            .press(u.press_fill())
            .focusable(true)
            .role("button")
            .cursor(rune::Cursor::Pointer)
            .on_press(move |st: &mut State| queue_updates(st, vec![slot]));
    } else if cancellable && !update_cancelling(s) {
        chip = chip
            .label(fill(tr("Cancel the update of {}"), &[&display_name_in(s, idx, addon)]))
            .hover(Color::BLACK.alpha(0.78))
            .press(u.press_fill())
            .focusable(true)
            .role("button")
            .cursor(rune::Cursor::Pointer)
            .on_press(move |st: &mut State| cancel_update(st, slot))
            .child(icon(&icons::X, 11.0).color(Color::WHITE.alpha(0.75)).a11y_hidden());
    }
    Some(crate::motion::sinks(chip))
}

/// A slot's file for another page's list: its name and variant label, and the slot with on or
/// off.
pub fn file_label(s: &State, slot: u16) -> (String, String) {
    let Some(addon) = s.addons.addons.iter().find(|addon| addon.slot == slot) else {
        return (format!("{slot:02}"), String::new());
    };
    let name = display_name(s, addon);
    let label = notes::label_for(s, addon);
    let state = crate::screens::settings::i18n::tr(if addon.enabled { "On" } else { "Off" });
    (
        if label.is_empty() || label == name { name } else { format!("{name}  ·  {label}") },
        format!("{slot:02}  ·  {state}"),
    )
}

/// The page's check box, for another page's dialog.
pub fn check_box_el(u: &Ui, on: bool) -> El {
    check_box(u, on, false)
}

pub(super) fn slot_file_name(addon: &AddonRow) -> String {
    addon
        .file
        .strip_suffix(deadlock_core::addons::DISABLED_SUFFIX)
        .unwrap_or(&addon.file)
        .to_string()
}

fn matches_query(s: &State, idx: &index::Index, addon: &AddonRow, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let meta = idx.meta(s, addon);
    addon.file.to_lowercase().contains(query)
        || addon.slot_label().contains(query)
        || meta.is_some_and(|meta| {
            meta.name.to_lowercase().contains(query)
                || meta
                    .author
                    .as_ref()
                    .is_some_and(|author| author.to_lowercase().contains(query))
        })
}

fn loading(s: &State, u: &Ui) -> El {
    // The first section's place: a header bar, then two rows of cards at the real card
    // size (or eight list rows), so the page does not move when the mods arrive. No pulse.
    let head = el().h(24.0).child(el().mt(6.0).h(12.0).w(72.0).radius(crate::ui::r(4.0)).fill(u.hover));
    if !s.installed.layout.is_cards() {
        let mut rows = col().w_full();
        for _ in 0..8 {
            rows = rows.child(
                row()
                    .w_full()
                    .h(layout::ROW_H)
                    .px(8.0)
                    .gap(12.0)
                    .center_y()
                    .border_sides([0.0, 0.0, 1.0, 0.0], u.hair)
                    .child(el().w(64.0))
                    .child(el().size(56.0, 32.0).radius(crate::ui::r(4.0)).fill(u.hover))
                    .child(el().h(10.0).w(160.0).radius(crate::ui::r(4.0)).fill(u.hover)),
            );
        }
        return col().w_full().gap(8.0).child(head).child(rows);
    }
    let cols = s.installed.layout.columns();
    let mut grid = el().w_full().equal_columns(cols).gap(GRID_GAP);
    for _ in 0..cols * 2 {
        grid = grid.child(
            col()
                .min_w(0.0)
                .padding(1.0)
                .radius(crate::ui::r(CARD_RADIUS))
                .fill(u.well)
                .border(1.0, u.hair)
                .child(
                    el().w_full()
                        .aspect_ratio(16.0 / 9.0)
                        .corners([(crate::ui::r(CARD_RADIUS) - 1.0).max(0.0), (crate::ui::r(CARD_RADIUS) - 1.0).max(0.0), 0.0, 0.0])
                        .fill(u.hover),
                )
                .child(
                    col()
                        .h(card_text_h(s))
                        .px(12.0)
                        .gap(8.0)
                        .justify_center()
                        .child(el().h(10.0).w(120.0).radius(crate::ui::r(4.0)).fill(u.hover))
                        .child(el().h(8.0).w(72.0).radius(crate::ui::r(4.0)).fill(u.hover)),
                ),
        );
    }
    col().w_full().gap(8.0).child(head).child(grid)
}

// --- menus -----------------------------------------------------------------------

/// The open dropdown, mounted at the root so it draws over the page and escapes its scroll.
/// A long menu (the card's, once tools are in it) scrolls inside the room the window has.
pub fn overlay(s: &State, u: &Ui) -> Option<El> {
    if s.screen != Screen::Installed {
        return None;
    }
    let menu = s.installed.menu?;
    let (anchor, align, width) = match menu {
        Menu::Card(slot) | Menu::Tools(slot) | Menu::CardMore(slot) => {
            (format!("installed-more-{slot:02}"), Align::End, 232.0)
        }
        // From the empty state the menu opens under its own Import button.
        Menu::Import if s.addons.addons.is_empty() => ("installed-import-managers".to_string(), Align::Start, 288.0),
        Menu::Import => ("installed-import".to_string(), Align::End, 288.0),
        Menu::Managers => ("installed-import-managers".to_string(), Align::Start, 288.0),
        Menu::Source => ("installed-filters-button".to_string(), Align::Start, 320.0),
        Menu::Sort => ("installed-sort".to_string(), Align::End, 200.0),
        Menu::View => ("installed-view".to_string(), Align::End, 200.0),
        Menu::Hero => ("installed-filters-button".to_string(), Align::Start, 320.0),
        Menu::Category => ("installed-filters-button".to_string(), Align::Start, 320.0),
        Menu::Tag => ("installed-filters-button".to_string(), Align::Start, 320.0),
        Menu::List => ("installed-filters-button".to_string(), Align::Start, 320.0),
        Menu::More => ("installed-bulk".to_string(), Align::End, 264.0),
        Menu::Overlap(slot) => (format!("installed-overlap-{slot:02}"), Align::End, 340.0),
        Menu::Order(slot) => (format!("installed-order-{slot:02}"), Align::End, 340.0),
        Menu::Selection => ("installed-selection-more".to_string(), Align::End, 280.0),
        Menu::Filters => ("installed-filters-button".to_string(), Align::Start, 320.0),
        Menu::Troubleshoot => ("installed-bulk".to_string(), Align::End, 264.0),
        Menu::Scope => ("installed-show".to_string(), Align::Start, 200.0),
    };
    // A filter's own menu opens inside the Filters popover, with a way back.
    let back = matches!(menu, Menu::Source | Menu::Hero | Menu::Category | Menu::Tag | Menu::List);
    let mut items: Vec<El> = Vec::new();
    if back {
        items.push(
            menu_item(u, "menu-filters-back", Some(&icons::CHEVRON_LEFT), tr("Filters"), "", true)
                .on_press(|st: &mut State| st.installed.menu = Some(Menu::Filters)),
        );
        items.push(menu_rule(u));
    }

    match menu {
        Menu::Filters => items = filters_menu(s, u),
        Menu::Scope => {
            for (show, word) in [(Show::All, tr("All")), (Show::Enabled, tr("Enabled")), (Show::Disabled, tr("Disabled"))] {
                let on = s.installed.show == show;
                items.push(
                    menu_item(u, &format!("menu-show-{show:?}"), Some(if on { &icons::CHECK } else { &NO_ICON }), word, "", true)
                        .on_press(move |st: &mut State| {
                            st.installed.menu = None;
                            st.installed.show = show;
                        }),
                );
            }
        }
        Menu::Troubleshoot => {
            items.push(
                menu_item(u, "menu-troubleshoot-back", Some(&icons::CHEVRON_LEFT), tr("Troubleshoot"), "", true)
                    .on_press(|st: &mut State| st.installed.menu = Some(Menu::More)),
            );
            items.push(menu_rule(u));
            items.push(
                menu_item(u, "menu-search", Some(&icons::SEARCH), tr("Find a broken mod"), tr("halve the set"), true).on_press(|st: &mut State| {
                    st.installed.menu = None;
                    search::search_open(st);
                }),
            );
            items.push(
                menu_item(u, "menu-health", Some(&icons::TRIANGLE_ALERT), tr("Compatibility review"), tr("paths the game moved"), true).on_press(|st: &mut State| {
                    st.installed.menu = None;
                    tools::open_health(st);
                }),
            );
            items.push(menu_item(u, "menu-safety", Some(&icons::SHIELD), tr("Mod safety"), "", true).on_press(safety_review::open));
            items.push(
                menu_item(u, "menu-analyze", Some(&icons::WRENCH), tr("Analyze the addons folder"), tr("and check HUD mods"), true)
                    .on_press(|st: &mut State| checks::open(st)),
            );
            items.push(
                menu_item(u, "menu-folder-fix", Some(&icons::WRENCH), tr("Repair the mods folder"), &folder_fix::menu_detail(s), true)
                    .on_press(folder_fix::open),
            );
        }
        Menu::Card(slot) => {
            let addon = s.addons.addons.iter().find(|addon| addon.slot == slot)?;
            let extra = notes::extra(s, addon);
            let path = addon.path(&PathBuf::from(s.addons_dir.clone().unwrap_or_default()));
            items.push(
                menu_item(u, "menu-reveal", Some(&icons::FOLDER_OPEN), "Show in folder", "", true)
                    .on_press(move |st: &mut State| {
                        st.installed.menu = None;
                        reveal(&mut st.status, path.clone());
                    }),
            );
            if let Some(id) = meta_for(s, addon).and_then(|meta| meta.gamebanana_id) {
                let url = format!("https://gamebanana.com/mods/{id}");
                // The mod's details over Installed, as its picture opens them.
                items.push(
                    menu_item(u, "menu-details", Some(&icons::FILE), tr("Open mod page"), "", true)
                        .on_press(move |st: &mut State| open_page(st, slot)),
                );
                items.push(
                    menu_item(u, "menu-page", Some(&icons::EXTERNAL_LINK), "Open on GameBanana", "", true)
                        .on_press_tx(move |st: &mut State, tx: &mut Tx| {
                            st.installed.menu = None;
                            if let Err(error) = tx.open_url(&url) {
                                st.status = format!("The browser could not open {url}: {error}");
                            }
                        }),
                );
                // DMM's library author link: the creator's page in Browse. The creator id is
                // looked up from the mod's page, so rows saved before Sigil kept it work too.
                let author = meta_for(s, addon).and_then(|meta| meta.author.clone()).unwrap_or_default();
                let label = crate::screens::browse::creator_page::more_label(&author);
                items.push(
                    menu_item(u, "menu-creator", Some(&icons::USER), &label, "", true).on_press(move |st: &mut State| {
                        st.installed.menu = None;
                        crate::screens::browse::creator_page::open_for_mod(st, id);
                    }),
                );
            }
            if let Some(files) = archived_choices(s, addon) {
                // DMM: the installed file was archived; pick what replaces it.
                items.push(menu_rule(u));
                for file in files.into_iter().take(6) {
                    let file_id = file.file_id;
                    items.push(
                        menu_item(
                            u,
                            &format!("menu-replace-{file_id}"),
                            Some(&icons::ARROW_UP),
                            &fill(tr("Replace with {}"), &[&file.file_name]),
                            tr("the old file was archived"),
                            s.installed.updates.running != Some(slot),
                        )
                        .on_press(move |st: &mut State| replace_archived(st, slot, file_id)),
                    );
                }
            }
            if let Some(update) = update_for(s, addon) {
                if s.installed.updates.running != Some(slot) {
                    items.push(
                        menu_item(u, "menu-update", Some(&icons::ARROW_UP), "Update", "", true)
                            .on_press(move |st: &mut State| {
                                st.installed.menu = None;
                                queue_updates(st, vec![slot]);
                            }),
                    );
                }
                items.push(
                    menu_item(
                        u,
                        "menu-ignore-update",
                        Some(&icons::CIRCLE_X),
                        "Ignore this update",
                        "",
                        true,
                    )
                    .on_press(move |st: &mut State| {
                        st.installed.menu = None;
                        notes::ignore_update(st, slot, Some(update.file_id));
                    }),
                );
            } else if extra.ignored_update.is_some() {
                items.push(
                    menu_item(u, "menu-unignore", Some(&icons::ROTATE_CCW), "Show the update again", "", true)
                        .on_press(move |st: &mut State| {
                            st.installed.menu = None;
                            notes::unignore_update(st, slot);
                        }),
                );
            }
            // Load order inside the card's own group: lower numbers load first.
            let group = group_slots(s, addon.enabled);
            let at = group.iter().position(|&g| g == slot).unwrap_or(0);
            if group.len() > 1 {
                items.push(menu_rule(u));
                let last = group.len() - 1;
                let moves: [(&str, &str, &'static rune::Icon, Option<usize>); 4] = [
                    ("menu-first", "Load first", &ARROW_UP_TO_LINE, (at > 0).then_some(0)),
                    ("menu-earlier", "Load earlier", &icons::ARROW_UP, at.checked_sub(1)),
                    (
                        "menu-later",
                        "Load later",
                        &ARROW_DOWN,
                        (at + 1 < group.len()).then_some(at + 1),
                    ),
                    ("menu-last", "Load last", &order::ARROW_DOWN_TO_LINE, (at < last).then_some(last)),
                ];
                for (key, label, glyph, index) in moves {
                    let group = group.clone();
                    let item = menu_item(u, key, Some(glyph), label, "", index.is_some());
                    items.push(match index {
                        Some(index) => item.on_press(move |st: &mut State| {
                            st.installed.menu = None;
                            // Next to it, this is a swap of two numbers; to the top, the
                            // ones above each move down one.
                            let wanted = load_order::move_to_index(&group, slot, index);
                            ask_reorder(st, &group, &wanted);
                        }),
                        None => item,
                    });
                }
            }
            items.push(menu_rule(u));
            // Custom maps (experimental): the map's name, Launch map and Invite friends.
            if crate::screens::maps::on(s) && crate::screens::launch_extras::is_map(s, addon) {
                items.push(
                    menu_item(u, "menu-map-play", Some(&icons::PLAY), crate::screens::maps::HOW_TO_PLAY, "", true)
                        .on_press(move |st: &mut State| {
                            st.installed.menu = None;
                            crate::screens::maps::open_slot(st, slot);
                        }),
                );
            }
            if addon.enabled
                && st_on(s) > 1
            {
                items.push(
                    menu_item(u, "menu-solo", Some(&icons::POWER), "Test this mod alone", "", true)
                        .on_press(move |st: &mut State| {
                            st.installed.menu = None;
                            search::solo_start(st, slot);
                        }),
                );
            }
            // The hero this mod changes, in 3D, even while it is off.
            if !crate::viewer::dialog::heroes_of(s, slot).is_empty() {
                let name = display_name(s, addon);
                items.push(
                    menu_item(u, "menu-preview-3d", Some(&icons::BOX), tr(crate::viewer::dialog::LABEL), if addon.enabled { "" } else { tr("while off") }, true)
                        .on_press(move |st: &mut State| {
                            st.installed.menu = None;
                            crate::viewer::dialog::open(st, slot, &name);
                        }),
                );
            }
            // Grimoire #593: one saved flag shared with the Locker.
            let saved = extra.favorite;
            items.push(
                menu_item(
                    u,
                    "menu-favorite",
                    Some(&icons::HEART),
                    if saved { tr("Remove from saved") } else { tr("Save") },
                    "",
                    true,
                )
                .on_press(move |st: &mut State| {
                    st.installed.menu = None;
                    notes::toggle_favorite(st, slot);
                }),
            );
            let pinned = extra.pinned;
            items.push(
                menu_item(
                    u,
                    "menu-pin",
                    Some(if pinned { &icons::PIN_OFF } else { &icons::PIN }),
                    if pinned { "Unpin" } else { "Pin to the top" },
                    "",
                    true,
                )
                .on_press(move |st: &mut State| {
                    st.installed.menu = None;
                    notes::toggle_pin(st, slot);
                }),
            );
            let selected = s.installed.selected.contains(&slot);
            items.push(
                menu_item(
                    u,
                    "menu-select",
                    Some(&icons::CIRCLE_CHECK),
                    if selected { "Deselect" } else { "Select" },
                    "",
                    true,
                )
                .on_press(move |st: &mut State| {
                    st.installed.menu = None;
                    pick(st, slot, false);
                }),
            );
            items.push(menu_rule(u));
            items.push(
                menu_item(u, "menu-more-actions", Some(&icons::ELLIPSIS), "More actions", "", true)
                    .on_press(move |st: &mut State| {
                        st.installed.menu = Some(Menu::CardMore(slot));
                    }),
            );
            items.push(menu_rule(u));
            items.push(
                danger_item(u, "menu-delete", "Delete")
                    .on_press(move |st: &mut State| {
                        st.installed.menu = None;
                        ask(st, Confirm::Delete(vec![slot]));
                    }),
            );
        }
        Menu::CardMore(slot) => {
            let addon = s.addons.addons.iter().find(|addon| addon.slot == slot)?;
            let extra = notes::extra(s, addon);
            let first = extra.always_first;
            items.push(
                menu_item(
                    u,
                    "menu-always-first",
                    Some(&icons::ARROW_UP),
                    if first { "Stop loading first" } else { "Always load first" },
                    "",
                    true,
                )
                .on_press(move |st: &mut State| {
                    st.installed.menu = None;
                    notes::toggle_always_first(st, slot);
                }),
            );
            items.push(
                menu_item(u, "menu-edit", Some(&icons::SQUARE_PEN), "Edit name and picture", "", true)
                    .on_press(move |st: &mut State| {
                        st.installed.menu = None;
                        notes::open_edit(st, slot);
                    }),
            );
            items.push(
                menu_item(u, "menu-tools", Some(&icons::WRENCH), "Check this mod", "", true)
                    .on_press(move |st: &mut State| {
                        st.installed.menu = Some(Menu::Tools(slot));
                    }),
            );
            items.push(
                menu_item(u, "menu-imprint", Some(&icons::FILE), "View imprint", "", true)
                    .on_press(move |st: &mut State| imprint::open(st, slot)),
            );
            items.push(
                menu_item(u, "menu-backups", Some(&icons::ROTATE_CCW), "Backups", "", true)
                    .on_press(move |st: &mut State| backups::open(st, slot)),
            );
            if meta_for(s, addon).and_then(|meta| meta.gamebanana_id).is_some() {
                let busy = s.installed.updates.running == Some(slot) || s.installed.updates.queue.contains(&slot);
                items.push(
                    menu_item(u, "menu-reinstall", Some(&icons::DOWNLOAD), "Reinstall", "", !busy)
                        .on_press(move |st: &mut State| reinstall(st, slot)),
                );
                items.push(
                    menu_item(u, "menu-nuke", Some(&icons::TRASH_2), "Delete and reinstall", "a clean copy", !busy)
                        .on_press(move |st: &mut State| nuke_and_reinstall(st, slot)),
                );
            }
            items.push(menu_rule(u));
            if let Some(copy) = folder_fix::menu_item(s, u, slot) {
                items.push(copy);
            }
            items.push(menu_rule(u));
            items.push(
                menu_item(u, "cardmore-back", Some(&icons::CHEVRON_LEFT), "Back", "", true)
                    .on_press(move |st: &mut State| {
                        st.installed.menu = Some(Menu::Card(slot));
                    }),
            );
        }
        Menu::Tools(slot) => {
            let addon = s.addons.addons.iter().find(|addon| addon.slot == slot)?;
            let unknown = meta_for(s, addon)
                .and_then(|meta| meta.gamebanana_id)
                .is_none();
            items.push(
                menu_item(u, "tools-safety", Some(&icons::SHIELD), "Check what is inside", "scripts and programs", true)
                    .on_press(move |st: &mut State| tools::open_scan(st, slot)),
            );
            items.push(
                menu_item(
                    u,
                    "tools-fonts",
                    Some(&icons::FILE),
                    "Fonts",
                    if tools::has_fonts(s, slot) { "added" } else { "add to the game" },
                    true,
                )
                    .on_press(move |st: &mut State| tools::open_fonts(st, slot)),
            );
            items.push(
                menu_item(
                    u,
                    "tools-identify",
                    Some(&icons::SEARCH),
                    if unknown { "Find which mod this is" } else { "Check the GameBanana link" },
                    "",
                    true,
                )
                .on_press(move |st: &mut State| tools::open_identify(st, slot)),
            );
            items.push(
                menu_item(
                    u,
                    "tools-health",
                    Some(&icons::TRIANGLE_ALERT),
                    "Check compatibility",
                    "paths the game moved",
                    true,
                )
                .on_press(|st: &mut State| tools::open_health(st)),
            );
            items.push(menu_rule(u));
            items.push(
                menu_item(u, "tools-back", Some(&icons::CHEVRON_LEFT), "Back", "", true)
                    .on_press(move |st: &mut State| {
                        st.installed.menu = Some(Menu::CardMore(slot));
                    }),
            );
        }
        Menu::Import => {
            items.push(
                menu_item(u, "menu-local", None, "Local files", ".vpk or .zip", true)
                    .on_press_tx(|st: &mut State, tx: &mut Tx| importer::pick_local(st, tx)),
            );
            items.push(menu_rule(u));
            items.push(menu_label(u, "From another mod manager"));
            items.push(manager_item(s, u, SourceKind::Grimoire));
            items.push(manager_item(s, u, SourceKind::Dmm));
        }
        Menu::Managers => {
            items.push(manager_item(s, u, SourceKind::Grimoire));
            items.push(manager_item(s, u, SourceKind::Dmm));
        }
        Menu::Source => {
            for source in Source::ALL {
                let on = s.installed.source == source;
                items.push(
                    menu_item(
                        u,
                        &format!("menu-source-{source:?}"),
                        Some(if on { &icons::CHECK } else { &NO_ICON }),
                        tr(source.label()),
                        "",
                        true,
                    )
                    .on_press(move |st: &mut State| {
                        st.installed.menu = None;
                        st.installed.source = source;
                    }),
                );
            }
        }
        Menu::Sort => {
            for sort in Sort::ALL {
                let on = s.installed.sort == sort;
                items.push(
                    menu_item(
                        u,
                        &format!("menu-sort-{sort:?}"),
                        Some(if on { &icons::CHECK } else { &NO_ICON }),
                        tr(sort.label()),
                        "",
                        true,
                    )
                    .on_press(move |st: &mut State| set_sort(st, sort)),
                );
            }
        }
        Menu::View => {
            items.push(menu_label(u, tr("Layout")));
            for look in layout::Layout::ALL {
                let on = s.installed.layout == look;
                items.push(
                    menu_item(
                        u,
                        &format!("menu-view-{}", look.label()),
                        Some(if on { &icons::CHECK } else { &NO_ICON }),
                        look.label(),
                        "",
                        true,
                    )
                    .on_press(move |st: &mut State| {
                        st.installed.menu = None;
                        st.installed.layout = look;
                    }),
                );
            }
            // Card style and sections (A3).
            items.push(menu_rule(u));
            let v = &s.installed;
            for (key, label, on, flip) in [
                ("menu-view-details", tr("Show the details line"), !v.hide_details, 0u8),
                ("menu-view-slot", tr("Show the slot number"), !v.hide_slot, 1),
                ("menu-view-by-list", tr("Sections by list"), v.by_list, 2),
            ] {
                let enabled = flip != 2 || !s.installed.notes.extras.lists.is_empty();
                // A squared switch, pressed anywhere on the row; the row is the switch.
                let mut r = row()
                    .key(key)
                    .w_full()
                    .h(crate::ui::CONTROL_L)
                    .pl(10.0)
                    .pr(4.0)
                    .gap(10.0)
                    .center_y()
                    .radius(crate::ui::r(6.0))
                    .role("switch")
                    .checked(on)
                    .label(label)
                    .child(text(label.to_string()).font(BODY).color(if enabled { u.ink } else { u.faint }).a11y_hidden())
                    .child(spacer())
                    .child(u.toggle_mark(on));
                r = if enabled {
                    r.focusable(true)
                        .hover(u.hover)
                        .press(u.press_fill())
                        .cursor(rune::Cursor::Pointer)
                        .on_press(move |st: &mut State| match flip {
                            0 => st.installed.hide_details = !st.installed.hide_details,
                            1 => st.installed.hide_slot = !st.installed.hide_slot,
                            _ => st.installed.by_list = !st.installed.by_list,
                        })
                } else {
                    u.off(r, true)
                };
                items.push(r);
            }
        }
        Menu::Hero | Menu::Category | Menu::Tag | Menu::List => {
            items.extend(notes::menu_rows(s, u, menu));
        }
        Menu::Overlap(slot) => items = overlap::menu_items(s, u, slot),
        Menu::Order(slot) => items = req_order::menu_items(s, u, slot),
        Menu::Selection => items = selection::menu_items(s, u),
        Menu::More => {
            items.push(menu_label(u, tr("Library")));
            items.push(
                menu_item(u, "menu-open-folder", Some(&icons::FOLDER_OPEN), tr("Open the addon folder"), "", true).on_press(|st: &mut State| {
                    st.installed.menu = None;
                    let folder = addons_folder(st);
                    reveal(&mut st.status, folder);
                }),
            );
            items.push(
                menu_item(u, "menu-rescan", Some(&icons::REFRESH_CW), tr("Rescan"), "", true).on_press(|st: &mut State| {
                    st.installed.menu = None;
                    if !st.demo {
                        st.installed.library_sig = None;
                        crate::data::start_addon_scan(st);
                    }
                }),
            );
            items.push(
                menu_item(u, "installed-load-order", Some(&order::ARROW_UP_DOWN), tr("Change the load order"), "", st_on(s) >= 2)
                    .on_press(|st: &mut State| {
                        st.installed.menu = None;
                        order::open(st);
                    }),
            );
            items.push(menu_rule(u));
            let shown = shown_addons(s);
            let picked = !s.installed.selected.is_empty();
            let off = bulk_targets(s, true).len();
            let on = bulk_targets(s, false).len();
            let scope = if picked { "selected" } else { "shown" };
            let count = shown.len();
            items.push(
                menu_item(
                    u,
                    "menu-select-all",
                    Some(&icons::CIRCLE_CHECK),
                    &format!("Select {count} shown"),
                    "",
                    count > 0,
                )
                .on_press(|st: &mut State| {
                    st.installed.menu = None;
                    select_all_shown(st);
                }),
            );
            items.push(menu_rule(u));
            items.push(
                menu_item(
                    u,
                    "menu-bulk-on",
                    Some(&icons::POWER),
                    &format!("Turn on {off} {scope}"),
                    "",
                    off > 0,
                )
                .on_press(|st: &mut State| ask_bulk(st, true)),
            );
            items.push(
                menu_item(
                    u,
                    "menu-bulk-off",
                    Some(&icons::POWER),
                    &format!("Turn off {on} {scope}"),
                    "",
                    on > 0,
                )
                .on_press(|st: &mut State| ask_bulk(st, false)),
            );
            let checking = s.installed.updates.check.is_running();
            items.push(
                menu_item(
                    u,
                    "menu-check-updates",
                    Some(&icons::REFRESH_CW),
                    if checking { tr("Checking for updates") } else { tr("Check for updates") },
                    "",
                    !checking,
                )
                .on_press(|st: &mut State| {
                    st.installed.menu = None;
                    check_updates(st, true);
                }),
            );
            items.push(menu_rule(u));
            items.push(menu_label(u, tr("Lists and packs")));
            items.push(
                menu_item(u, "menu-packs", Some(&icons::PACKAGE), crate::screens::packs::tr("Packs"), "", true)
                    .on_press(crate::screens::packs::open_list),
            );
            items.push(
                menu_item(u, "menu-make-pack", Some(&icons::UPLOAD), crate::screens::packs::tr("Make a pack"), "", true)
                    .on_press(|st: &mut State| crate::screens::packs::open_create(st, crate::screens::packs::Source::Enabled, None)),
            );
            items.push(
                menu_item(u, "menu-lists", Some(&icons::LIST), tr("Mod lists"), "", true)
                    .on_press(|st: &mut State| {
                        st.installed.menu = None;
                        st.installed.notes.dialog = Some(notes::Dialog::Lists);
                    }),
            );
            items.push(
                menu_item(u, "menu-copy-list", Some(&icons::COPY), tr("Copy the mod list"), "", true)
                    .on_press_tx(|st: &mut State, tx: &mut Tx| {
                        st.installed.menu = None;
                        let text = copy_lines(st);
                        tx.copy(text);
                        st.status = "Mod list copied.".to_string();
                    }),
            );
            items.push(
                menu_item(u, "menu-merge-open", Some(&icons::LAYERS), tr("Merge mods"), tr("one VPK from several"), true)
                    .on_press(|st: &mut State| tools::open_merge(st)),
            );
            items.push(
                menu_item(u, "menu-pack-all", Some(&icons::LAYERS), tr("Pack all enabled"), tr("into 2 to 8 VPKs"), true)
                    .on_press(pack_all::open),
            );
            items.push(menu_rule(u));
            items.push(menu_label(u, tr("Fix")));
            items.push(
                menu_item(u, "menu-troubleshoot", Some(&icons::WRENCH), tr("Troubleshoot"), "", true)
                    .child(icon(&icons::CHEVRON_RIGHT, 12.0).color(u.muted).a11y_hidden())
                    .on_press(|st: &mut State| st.installed.menu = Some(Menu::Troubleshoot)),
            );
            items.push(menu_rule(u));
            items.push({
                let n = s.installed.trash.entries.len();
                menu_item(
                    u,
                    "menu-trash",
                    Some(&icons::TRASH_2),
                    "Trash",
                    &if n == 0 { String::new() } else { n.to_string() },
                    true,
                )
                .on_press(|st: &mut State| {
                    st.installed.menu = None;
                    open_trash(st);
                })
            });
            if let Some(undo) = &s.installed.last_undo {
                items.push(
                    menu_item(u, "menu-undo", Some(&icons::ROTATE_CCW), &undo_label(undo), "", true)
                        .on_press(|st: &mut State| {
                            st.installed.menu = None;
                            if let Some(undo) = st.installed.last_undo.take() {
                                apply_undo(st, undo);
                            }
                        }),
                );
            }
            if s.prefs.skip_confirm.iter().any(|id| id.starts_with("installed.")) {
                items.push(
                    menu_item(u, "menu-ask-again", Some(&icons::INFO), "Ask before changes again", "", true)
                        .on_press(|st: &mut State| {
                            st.installed.menu = None;
                            crate::prefs::edit(st, |p| p.skip_confirm.retain(|id| !id.starts_with("installed.")));
                            st.status = "Sigil asks again before deleting, reordering or changing several mods.".to_string();
                        }),
                );
            }
        }
    }

    let mut list = col()
        .key("installed-menu-list")
        .w_full()
        .shrink()
        .min_h(0.0)
        .max_h(560.0)
        .scroll(ScrollSpec { stick_bottom: false });
    for item in items {
        list = list.child(item);
    }
    let panel = col()
        .key("installed-menu")
        .role("menu")
        .w(width)
        .padding(4.0)
        .shrink()
        .min_h(0.0)
        .fill(u.raised)
        .radius(crate::ui::r(10.0))
        .border(1.0, u.hair_strong)
        .shadow(12.0, 32.0, crate::ui::soft(Color::BLACK.alpha(0.5)))
        .anchored_fit(anchor, Side::Bottom, align, 6.0)
        .transition(crate::motion::pop(false))
        .modal(true, |st: &mut State| st.installed.menu = None)
        .child(u.scroll_area(list));
    Some(panel)
}

/// The Filters popover: a header with Clear all, then one row per filter with its value. A row
/// opens that filter's own menu in the same place. Rows with nothing to pick from are drawn
/// disabled, not removed.
fn filters_menu(s: &State, u: &Ui) -> Vec<El> {
    let n = &s.installed.notes;
    let any = tr("Any");
    let mut items = vec![
        row()
            .key("menu-filters-head")
            .w_full()
            .h(32.0)
            .pl(10.0)
            .pr(4.0)
            .center_y()
            .child(text(tr("Filters")).font(crate::ui::SECTION).color(u.muted))
            .child(spacer())
            .child(
                u.action(tr("Clear all"), ActionKind::Ghost)
                    .key("menu-filters-clear")
                    .h(24.0)
                    .px(8.0)
                    .disabled(filter_count(s) == 0)
                    .cursor(rune::Cursor::Pointer)
                    .on_press(|st: &mut State| {
                        st.installed.source = Source::Any;
                        notes::clear(st);
                    }),
            ),
    ];
    let list_name = n.list.as_ref().and_then(|id| n.extras.list(id)).map(|list| list.name.clone());
    let rows: [(&str, &str, String, bool, Menu); 5] = [
        ("menu-filter-source", tr("Source"), if s.installed.source == Source::Any { any.to_string() } else { tr(s.installed.source.label()).to_string() }, true, Menu::Source),
        ("menu-filter-hero", tr("Hero"), n.hero.clone().unwrap_or_else(|| any.to_string()), notes::has_heroes(s), Menu::Hero),
        ("menu-filter-category", tr("Category"), n.category.clone().unwrap_or_else(|| any.to_string()), !notes::categories(s).is_empty(), Menu::Category),
        ("menu-filter-tag", tr("Tag"), notes::tag_summary(n).unwrap_or_else(|| any.to_string()), notes::has_tags(s), Menu::Tag),
        ("menu-filter-list", tr("Mod list"), list_name.unwrap_or_else(|| any.to_string()), !n.extras.lists.is_empty(), Menu::List),
    ];
    for (key, label, value, enabled, menu) in rows {
        let mut r = row()
            .key(key)
            .w_full()
            .h(32.0)
            .px(10.0)
            .gap(10.0)
            .center_y()
            .radius(crate::ui::r(4.0))
            .role("menuitem")
            .label(format!("{label}: {value}"));
        r = if enabled {
            r.focusable(true)
                .hover(u.hover)
                .press(u.press_fill())
                .cursor(rune::Cursor::Pointer)
                .on_press(move |st: &mut State| st.installed.menu = Some(menu))
        } else {
            u.off(r, true)
        };
        items.push(
            r.child(text(label.to_string()).font(BODY).color(u.prose).a11y_hidden())
                .child(spacer())
                .child(text(value).font(SMALL).color(u.muted).max_w(160.0).truncate().a11y_hidden())
                .child(icon(&icons::CHEVRON_RIGHT, 12.0).color(u.muted).a11y_hidden()),
        );
    }
    items
}

/// How many mods are on.
fn st_on(s: &State) -> usize {
    s.addons.addons.iter().filter(|addon| addon.enabled).count()
}

/// The mod list as text for the clipboard: the name, author and slot, one mod a line, the
/// mods on first.
fn copy_lines(s: &State) -> String {
    copy_lines_of(s, None)
}

/// The same lines for the picked mods only, or every shown mod when `only` is `None`.
fn copy_lines_of(s: &State, only: Option<&BTreeSet<u16>>) -> String {
    let mut lines = Vec::new();
    for enabled in [true, false] {
        for addon in shown_addons(s)
            .into_iter()
            .filter(|addon| addon.enabled == enabled)
            .filter(|addon| only.is_none_or(|only| only.contains(&addon.slot)))
        {
            let name = display_name(s, addon);
            let author = meta_for(s, addon)
                .and_then(|meta| meta.author.clone())
                .map(|author| format!(" by {author}"))
                .unwrap_or_default();
            lines.push(format!(
                "{:02}\t{name}{author}{}",
                addon.slot,
                if addon.enabled { "" } else { "\t(off)" }
            ));
        }
    }
    lines.join("\n")
}

fn menu_label(u: &Ui, label: &str) -> El {
    row()
        .w_full()
        .h(24.0)
        .px(10.0)
        .center_y()
        .child(text(label.to_string()).font(crate::ui::SECTION).color(u.muted))
}

fn manager_item(s: &State, u: &Ui, kind: SourceKind) -> El {
    let (detail, ready) = importer::source_detail(s, kind);
    let item = menu_item(
        u,
        &format!("menu-{}", kind.key()),
        None,
        kind.label(),
        &detail,
        ready,
    );
    if ready {
        item.on_press(move |st: &mut State| importer::open_source(st, kind))
    } else {
        item
    }
}

pub(super) fn menu_item(
    u: &Ui,
    key: &str,
    glyph: Option<&'static rune::Icon>,
    label: &str,
    detail: &str,
    enabled: bool,
) -> El {
    let mut r = row()
        .key(key)
        .w_full()
        .h(crate::ui::CONTROL_L)
        .px(10.0)
        .gap(10.0)
        .center_y()
        .radius(crate::ui::r(6.0))
        .role("menuitem")
        .label(label);
    if enabled {
        r = r
            .focusable(true)
            .hover(u.hover)
            .press(Color::WHITE.alpha(0.08))
            .cursor(rune::Cursor::Pointer);
    } else {
        r = r.disabled(true);
    }
    if let Some(glyph) = glyph {
        r = r.child(icon(glyph, 16.0).color(u.muted).a11y_hidden());
    }
    r = r.child(
        text(label.to_string())
            .font(BODY)
            .color(if enabled { u.ink } else { u.faint })
            .a11y_hidden(),
    );
    r.child(spacer())
        .child(text(detail.to_string()).font(SMALL).color(u.faint).a11y_hidden())
}

// --- library and previews -------------------------------------------------------

/// Reread the library after a scan changed the slots, and fetch previews that are missing.
/// Previews Installed shows: library entries for slots on disk, plus the open import review.
fn preview_urls(st: &State) -> Vec<String> {
    let mut wanted = library_previews(st);
    wanted.extend(importer::wanted_thumbs(st));
    wanted
}

/// The preview of every slot on disk that has one in the library.
fn library_previews(st: &State) -> Vec<String> {
    let idx = index::Index::new(st);
    st.addons
        .addons
        .iter()
        .filter_map(|addon| idx.meta(st, addon).and_then(|meta| meta.thumbnail_url.clone()))
        .collect()
}

/// Leaving Installed: drop the decoded previews and forget the batch, so coming back fetches
/// them again (from the disk cache).
pub fn release_previews(st: &mut State) {
    let mut keep: HashSet<String> =
        crate::screens::settings::personalize::in_use(&st.prefs.personal).into_iter().collect();
    // A Browse card may show the same GameBanana thumbnail.
    if let Some(page) = st.browse.page.as_ref() {
        keep.extend(page.mods.iter().filter_map(|card| card.thumbnail_url.clone()));
    }
    for url in preview_urls(st) {
        if !keep.contains(&url) {
            st.thumbnails.remove(&url);
        }
    }
    st.installed.batch.clear();
    st.installed.thumbs.clear();
}

/// A mod's first gallery image from its GameBanana page, for an Installed card recorded
/// without a preview. Runs on a worker; `None` when the page or its images are missing.
pub fn preview_of(id: u64) -> Option<String> {
    let profile = deadlock_core::gamebanana::fetch_profile(deadlock_core::gamebanana::BrowseSection::Mods, id).ok()?;
    profile.images.first().map(|image| image.url.clone()).filter(|url| allowed_image(url))
}

/// Installs recorded without a preview (from an older Sigil, or from a page that showed none)
/// get one: up to eight GameBanana lookups per pass while Installed is open, each written back
/// to the library only when the slot still holds that mod.
fn fill_previews(st: &mut State) -> bool {
    let mut changed = false;
    if let Some(Ok(found)) = st.installed.preview_fill.try_take() {
        for (slot, size, url) in found {
            if let Some(meta) = st
                .installed
                .library
                .mods
                .iter_mut()
                .find(|m| m.slot == slot && m.size_bytes == size && m.thumbnail_url.is_none())
            {
                meta.thumbnail_url = Some(url);
                changed = true;
            }
        }
    }
    if st.demo || rune::is_headless() || st.screen != Screen::Installed || st.installed.preview_fill.is_running() {
        return changed;
    }
    let wanted: Vec<(u16, u64, u64)> = st
        .installed
        .library
        .mods
        .iter()
        .filter(|m| m.thumbnail_url.is_none())
        .filter_map(|m| m.gamebanana_id.map(|id| (m.slot, m.size_bytes, id)))
        .filter(|(_, _, id)| !st.installed.preview_tried.contains(id))
        .take(8)
        .collect();
    if wanted.is_empty() {
        return changed;
    }
    st.installed.preview_tried.extend(wanted.iter().map(|(_, _, id)| *id));
    let library = deadlock_core::import::library_path(&crate::data::data_dir());
    let wake = st.wake.clone();
    st.installed.preview_fill.start(wake, move || {
        let mut found = Vec::new();
        for (slot, size, id) in wanted {
            if let Some(url) = preview_of(id)
                && deadlock_core::import::set_thumbnail(&library, slot, size, id, &url).unwrap_or(false)
            {
                found.push((slot, size, url));
            }
        }
        Ok(found)
    });
    changed
}

pub fn poll(st: &mut State) -> bool {
    hold::poll(st);
    let mut changed = fill_previews(st);
    changed |= importer::poll(st);
    changed |= notes::poll(st);
    changed |= tools::poll(st);
    changed |= pack_all::poll(st);
    changed |= crate::screens::one_skin::poll(st);
    changed |= poll_changes(st);
    changed |= enable::poll(st);
    changed |= enable::refresh_hidden(st);
    changed |= overlap::refresh(st);
    changed |= req_order::refresh(st);
    changed |= repair::poll(st);
    changed |= checks::poll(st);
    changed |= imprint::poll(st);
    changed |= folder_fix::poll(st);
    changed |= sound::poll(st);
    changed |= waiting::poll(st);
    crate::screens::conflicts::sync_scope(st);
    changed |= crate::screens::locker::art::poll(st);

    if !st.demo && st.addons.scanned {
        let sig: Vec<(u16, u64)> = st
            .addons
            .addons
            .iter()
            .map(|addon| (addon.slot, addon.size_bytes))
            .collect();
        // A scan that named other managers' files changed the library, not the folder.
        if crate::data::OTHER_MANAGER_NAMES.swap(false, std::sync::atomic::Ordering::Relaxed) {
            st.installed.library_sig = None;
        }
        if st.installed.library_sig.as_ref() != Some(&sig) {
            st.installed.library =
                import::read_library(&import::library_path(&crate::data::data_dir()))
                    .unwrap_or_default();
            st.installed.library_sig = Some(sig.clone());
            changed = true;
        }
        // Headless scenes and tests never touch the real data folder's store.
        if !cfg!(test) && !rune::is_headless() && st.installed.pruned_sig.as_ref() != Some(&sig) {
            changed |= prune_gone(st, &library_file(), sig);
        }
        changed |= poll_recover(st);
    }

    if st.screen == Screen::Installed
        && st.addons.scanned
        && st.addons.addons.is_empty()
        && st.game_detected
    {
        importer::start_detect(st);
    }

    // Previews: library entries for slots on disk, plus the open import review.
    // The library's part is worked out again only when the rows or the library change.
    let key = (keys::addons(st), keys::library(st));
    if st.installed.preview_urls.as_ref().map(|(known, _)| *known) != Some(key) {
        st.installed.preview_urls = Some((key, library_previews(st)));
    }
    let importing = importer::wanted_thumbs(st);
    let library = st.installed.preview_urls.as_ref().map_or(&[][..], |(_, urls)| urls.as_slice());
    let mut seen: HashSet<&str> = HashSet::new();
    let missing: Vec<String> = library
        .iter()
        .chain(importing.iter())
        .filter(|url| {
            allowed_image(url)
                && !st.thumbnails.contains_key(url.as_str())
                && !st.installed.failed.contains(url.as_str())
                && seen.insert(url.as_str())
        })
        .cloned()
        .collect();
    let fresh = missing.iter().any(|url| !st.installed.batch.contains(url));
    // Previews decode only while Installed shows them (about 1 MB each); they go on leave.
    let shown = st.screen == Screen::Installed || !importer::wanted_thumbs(st).is_empty();
    if !st.demo && !rune::is_headless() && shown && fresh && st.images.is_some() {
        st.installed.batch = missing.iter().cloned().collect();
        st.installed.thumbs.start(missing, st.wake.clone());
    }
    while let Some((url, bytes)) = st.installed.thumbs.try_next() {
        match (st.images.as_ref(), bytes) {
            (Some(cache), Some(bytes)) => {
                let image = crate::data::thumb_image(cache, &url, bytes, false, false);
                st.thumbnails.insert(url, image.pixels().clone());
            }
            _ => {
                st.installed.failed.insert(url);
            }
        }
        changed = true;
    }
    changed
}

/// Drop the library entries whose files left the addon folder (deleted by hand, or by a path
/// that kept its entry), on the scan that first misses them, so Browse never counts a gone mod
/// as installed and a later unknown file in that slot is not named after it. Undo keeps its
/// copy in the trash record. Waits while a worker may be between writing a file and its entry.
/// True when entries were dropped.
pub(crate) fn prune_gone(st: &mut State, library: &std::path::Path, sig: Vec<(u16, u64)>) -> bool {
    let Some(game_root) = st.game_root.clone() else { return false };
    if st.demo || st.addons.error.is_some() {
        return false;
    }
    let busy = st.addon_job.is_running()
        || st.install_job.is_running()
        || st.browse_view.installs.job.is_running()
        || st.installed.trash_job.is_running()
        || st.installed.updates.job.is_running()
        || st.launch.progress.is_some()
        || st.launch.step.is_running()
        || st.launch.precheck.is_running()
        || st.launch.restore.job.is_running();
    if busy {
        return false;
    }
    // Never prune while a vanilla launch has stashed the mods aside: addons/ is intentionally empty.
    if library
        .parent()
        .is_some_and(|dir| deadlock_core::launch::stash_status(dir).is_some())
    {
        return false;
    }
    st.installed.pruned_sig = Some(sig);
    let gone = match import::prune_missing(library, &deadlock_core::deploy::addons_dir(&game_root)) {
        Ok(gone) if !gone.is_empty() => gone,
        _ => return false,
    };
    st.installed
        .library
        .mods
        .retain(|meta| !gone.iter().any(|g| g.slot == meta.slot));
    true
}

/// Automatically recover metadata for any slot on disk that `library.json` does not know, from
/// `library-archive.json`, `library-extra.json`, `mod-identity.json`, `installs.jsonl`, embedded
/// VPK metadata, DMM stamps, and (when online) GameBanana / optional unknown-mod hash lookup.
fn poll_recover(st: &mut State) -> bool {
    let mut changed = false;
    if let Some(result) = st.installed.recover_job.try_take() {
        if let Ok(count) = result
            && count > 0
        {
            st.installed.library_sig = None;
            st.installed.notes.sig = None;
            st.installed.preview_tried.clear();
            changed = true;
        }
    }
    if cfg!(test) || rune::is_headless() || st.demo || st.installed.recover_job.is_running() {
        return changed;
    }
    let Some(game_root) = st.game_root.clone() else {
        return changed;
    };
    let unknown: Vec<(u16, String, u64)> = st
        .addons
        .addons
        .iter()
        .filter(|addon| meta_for(st, addon).is_none())
        .map(|addon| (addon.slot, addon.file.clone(), addon.size_bytes))
        .collect();
    let sig: Vec<(u16, u64)> = unknown.iter().map(|(slot, _, size)| (*slot, *size)).collect();
    if unknown.is_empty() || st.installed.recover_sig.as_ref() == Some(&sig) {
        return changed;
    }
    st.installed.recover_sig = Some(sig);
    let data = crate::data::data_dir();
    let workspace = crate::data::workspace_dir();
    let offline = st.prefs.offline;
    let c = st.settings.telemetry.consent;
    let hash_lookup = c.asked && c.hash_lookup;
    let wake = st.wake.clone();
    st.installed.recover_job.start(wake, move || {
        Ok(recover_unknown_slots(
            &game_root,
            &data,
            &workspace,
            &unknown,
            offline,
            hash_lookup,
        ))
    });
    changed
}

fn recover_unknown_slots(
    game_root: &std::path::Path,
    data: &std::path::Path,
    workspace: &std::path::Path,
    unknown: &[(u16, String, u64)],
    offline: bool,
    hash_lookup: bool,
) -> usize {
    use std::collections::{HashMap, HashSet};
    use deadlock_core::{
        catalog_mirror, compat_repair, download_queue, gamebanana, identify, mod_data, mod_extras,
        mod_updates, profiles, trash,
    };

    let addons = deadlock_core::deploy::addons_dir(game_root);
    let library_path = import::library_path(data);
    let extras_path = mod_extras::extras_path(data);
    let identities_path = identify::identities_path(data);

    let archive = import::read_archive(&library_path);
    let extras = mod_extras::read_extras(&extras_path).unwrap_or_default();
    let mut identities = identify::read_identities(&identities_path);
    let journal = deadlock_core::install::read_journal(workspace).unwrap_or_default();
    let heroes = mod_extras::known_heroes(&extras);
    let aliases = compat_repair::read_repair_aliases(&data.join("compat-backups"));
    let update_cache = mod_updates::read_cache(&mod_updates::cache_path(data));
    let queue = download_queue::load_queue(data);

    // Local catalog mirror: instant id -> (name, author, thumbnail_url, category, model) with 0 HTTP calls.
    let mirror = catalog_mirror::Mirror::load(data);
    let mirror_by_id: HashMap<u64, &catalog_mirror::MirrorEntry> =
        mirror.entries.iter().map(|entry| (entry.id, entry)).collect();

    // Reverse index from mod-updates.json: file_id -> mod_id, and unique file_name -> mod_id.
    let mut file_id_to_mod: HashMap<u64, u64> = HashMap::new();
    let mut file_name_mods: HashMap<String, HashSet<u64>> = HashMap::new();
    for (&mod_id, remote) in &update_cache.mods {
        for rf in &remote.files {
            file_id_to_mod.insert(rf.file_id, mod_id);
            let lower = rf.file_name.trim().to_ascii_lowercase();
            if !lower.is_empty() {
                file_name_mods.entry(lower).or_default().insert(mod_id);
            }
        }
    }
    for extra in &extras.mods {
        if let Some(id) = extra.gamebanana_id {
            if let Some(ref f) = extra.file_name {
                let lower = f.trim().to_ascii_lowercase();
                if !lower.is_empty() {
                    file_name_mods.entry(lower).or_default().insert(id);
                }
            }
            for rf in &extra.remote_files {
                let lower = rf.trim().to_ascii_lowercase();
                if !lower.is_empty() {
                    file_name_mods.entry(lower).or_default().insert(id);
                }
            }
        }
    }

    // Reverse index from download-queue.json: archive path / file name / url -> (mod_id, name).
    let mut queue_by_path: HashMap<String, (Option<u64>, String)> = HashMap::new();
    let mut queue_by_url: HashMap<String, (Option<u64>, String)> = HashMap::new();
    for item in &queue.items {
        let info = (item.mod_id, item.name.clone());
        if let Some(ref p) = item.path {
            queue_by_path.insert(p.to_string_lossy().to_ascii_lowercase(), info.clone());
            if let Some(name) = p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()) {
                queue_by_path.entry(name).or_insert_with(|| info.clone());
            }
        }
        if !item.file_name.trim().is_empty() {
            queue_by_path
                .entry(item.file_name.trim().to_ascii_lowercase())
                .or_insert_with(|| info.clone());
        }
        if let Some(ref u) = item.url {
            queue_by_url.insert(u.trim().to_ascii_lowercase(), info);
        }
    }

    // Fingerprint index from profiles/sources.json, all saved profiles, and all profile snapshots.
    let mut fp_index: HashMap<String, (Option<u64>, Option<u64>, Option<String>)> = HashMap::new();
    for src in profiles::read_sources(workspace) {
        if !src.fingerprint.is_empty() {
            fp_index.insert(
                src.fingerprint,
                (src.gamebanana_id, src.gamebanana_file_id, src.name),
            );
        }
    }
    for prof in profiles::list_profiles(workspace).unwrap_or_default() {
        for ps in prof.slots {
            if let Some(fp) = ps.fingerprint
                && (ps.gamebanana_id.is_some() || ps.name.as_deref().is_some_and(|n| !n.trim().is_empty()))
            {
                fp_index
                    .entry(fp)
                    .or_insert((ps.gamebanana_id, ps.gamebanana_file_id, ps.name));
            }
        }
    }
    for summary in profiles::list_snapshots(workspace) {
        if let Ok(snap) = profiles::read_snapshot(workspace, &summary.id) {
            for ps in snap.slots {
                if let Some(fp) = ps.fingerprint
                    && (ps.gamebanana_id.is_some() || ps.name.as_deref().is_some_and(|n| !n.trim().is_empty()))
                {
                    fp_index
                        .entry(fp)
                        .or_insert((ps.gamebanana_id, ps.gamebanana_file_id, ps.name));
                }
            }
        }
    }

    // Full ModMeta snapshots from mod_data snapshots and Sigil trash manifests.
    let mut historical_metas: Vec<ModMeta> = Vec::new();
    for snap in mod_data::list_snapshots(&mod_data::snapshots_root(workspace)) {
        let lib_file = snap.dir.join(import::LIBRARY_FILE_NAME);
        if let Ok(lib) = import::read_library(&lib_file) {
            historical_metas.extend(lib.mods);
        }
    }
    for entry in trash::list_trash(&trash::trash_root(data)) {
        if let Some(meta) = entry.manifest.meta {
            historical_metas.push(meta);
        }
    }

    // Lazy index of extracted .vpk files inside `<workspace>/downloads/gamebanana-<id>/` by size.
    let wanted_sizes: HashSet<u64> = unknown
        .iter()
        .flat_map(|(_, _, size)| {
            let (orig, _) = compat_repair::original_of(&aliases, *size, None);
            [*size, orig]
        })
        .filter(|s| *s > 0)
        .collect();
    let downloads_by_size = index_downloaded_vpks(workspace, &wanted_sizes);

    let resolve_journal_id = |entry: &deadlock_core::install::InstallJournalEntry| -> (Option<u64>, Option<u64>, Option<String>) {
        let file_id = entry.download_url.as_deref().and_then(mod_updates::file_id_from_url);
        if let Some(id) = mod_updates::journal_mod_id(entry) {
            return (Some(id), file_id, None);
        }
        if let Some(fid) = file_id
            && let Some(&id) = file_id_to_mod.get(&fid)
        {
            return (Some(id), Some(fid), None);
        }
        if let Some(ref url) = entry.download_url
            && let Some((id, name)) = queue_by_url.get(&url.trim().to_ascii_lowercase())
            && id.is_some()
        {
            return (*id, file_id, (!name.trim().is_empty()).then(|| name.clone()));
        }
        let arch_full = entry.archive.to_string_lossy().to_ascii_lowercase();
        if let Some((id, name)) = queue_by_path.get(&arch_full)
            && id.is_some()
        {
            return (*id, file_id, (!name.trim().is_empty()).then(|| name.clone()));
        }
        if let Some(fname) = entry.archive.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()) {
            if let Some((id, name)) = queue_by_path.get(&fname)
                && id.is_some()
            {
                return (*id, file_id, (!name.trim().is_empty()).then(|| name.clone()));
            }
            if let Some(ids) = file_name_mods.get(&fname)
                && ids.len() == 1
            {
                return (ids.iter().next().copied(), file_id, None);
            }
        }
        (None, file_id, None)
    };

    let mut recovered = 0usize;
    let mut identities_dirty = false;
    let mut archived_entries: Vec<import::ArchivedMeta> = Vec::new();
    let mut profile_cache: HashMap<u64, Option<gamebanana::ModProfile>> = HashMap::new();
    let mut api_calls = 0usize;

    for (slot, file, size_bytes) in unknown {
        let folder = deadlock_core::addons::slot_folder(&addons, *slot);
        let path = folder.join(file);
        if !path.is_file() {
            continue;
        }
        let sha256 = identify::sha256_file(&path).ok();
        let (orig_size, orig_sha_opt) =
            compat_repair::original_of(&aliases, *size_bytes, sha256.as_deref());
        let orig_sha: Option<String> = orig_sha_opt;

        // 1. Core offline sources (archive, embedded, DMM stamp, mod-identity, journal sha, extras (slot, size)).
        let mut found = import::recover_slot_offline(
            *slot,
            &path,
            *size_bytes,
            &archive,
            &extras,
            &identities,
            &journal,
        );

        // 1b. library-extra.json: scan all entries with a GameBanana id for this (slot, size),
        //     in case a newer blank entry (gamebanana_id: None) shadows an older one.
        if found.is_none()
            && let Some(id) = extras
                .mods
                .iter()
                .rev()
                .find(|m| {
                    m.slot == *slot
                        && (m.size_bytes == *size_bytes || m.size_bytes == orig_size)
                        && m.gamebanana_id.is_some()
                })
                .and_then(|m| m.gamebanana_id)
        {
            found = Some(import::RecoveredSlot::NeedsProfile {
                gamebanana_id: id,
                file_id: None,
                name: None,
                author: None,
                source: "browse".to_string(),
                sha256: sha256.clone(),
            });
        }

        // 2. If compatibility-repaired, retry archive / identities / extras with original size & sha.
        if found.is_none() && (orig_size != *size_bytes || orig_sha.is_some()) {
            if let Some(hit) = archive.find(*slot, orig_size, orig_sha.as_deref()) {
                found = Some(import::RecoveredSlot::Full {
                    meta: hit.clone().into_meta(*slot, *size_bytes),
                    sha256: sha256.clone(),
                });
            } else if let Some(ref osha) = orig_sha
                && let Some(known) = identities.find(osha, orig_size)
                && let Some(id) = known.gamebanana_id
            {
                found = Some(import::RecoveredSlot::NeedsProfile {
                    gamebanana_id: id,
                    file_id: known.file_id,
                    name: known.name.clone(),
                    author: None,
                    source: "browse".to_string(),
                    sha256: sha256.clone(),
                });
            } else if let Some(extra) = extras.find(*slot, orig_size)
                && let Some(id) = extra.gamebanana_id
            {
                found = Some(import::RecoveredSlot::NeedsProfile {
                    gamebanana_id: id,
                    file_id: None,
                    name: None,
                    author: None,
                    source: "browse".to_string(),
                    sha256: sha256.clone(),
                });
            }
        }

        // 3. mod_data snapshots & trash manifests (exact (slot, size) or unique size).
        if found.is_none() && !historical_metas.is_empty() {
            let exact = historical_metas
                .iter()
                .rev()
                .find(|m| {
                    m.slot == *slot
                        && (m.size_bytes == *size_bytes || m.size_bytes == orig_size)
                        && !m.name.trim().is_empty()
                })
                .cloned();
            let by_size = exact.or_else(|| {
                let matches: Vec<&ModMeta> = historical_metas
                    .iter()
                    .filter(|m| {
                        *size_bytes > 0
                            && (m.size_bytes == *size_bytes || m.size_bytes == orig_size)
                            && !m.name.trim().is_empty()
                    })
                    .collect();
                let first = matches.first()?;
                let same = matches
                    .iter()
                    .all(|m| m.name == first.name && m.gamebanana_id == first.gamebanana_id);
                same.then(|| (*first).clone())
            });
            if let Some(mut meta) = by_size {
                meta.slot = *slot;
                meta.size_bytes = *size_bytes;
                found = Some(import::RecoveredSlot::Full {
                    meta,
                    sha256: sha256.clone(),
                });
            }
        }

        // 4. Profiles, profile snapshots and profiles/sources.json (exact file fingerprint).
        if found.is_none()
            && !fp_index.is_empty()
            && let Ok(fp) = profiles::fingerprint_file(&path)
            && let Some((gb_id, file_id, name)) = fp_index.get(&fp)
        {
            if let Some(id) = *gb_id {
                found = Some(import::RecoveredSlot::NeedsProfile {
                    gamebanana_id: id,
                    file_id: *file_id,
                    name: name.clone(),
                    author: None,
                    source: "browse".to_string(),
                    sha256: sha256.clone(),
                });
            } else if let Some(title) = name.as_ref().filter(|n| !n.trim().is_empty()) {
                found = Some(import::RecoveredSlot::Full {
                    meta: ModMeta {
                        slot: *slot,
                        size_bytes: *size_bytes,
                        name: title.clone(),
                        author: None,
                        thumbnail_url: None,
                        gamebanana_id: None,
                        source: "local".to_string(),
                        recorded_at: String::new(),
                    },
                    sha256: sha256.clone(),
                });
            }
        }

        // 5. Extended install journal lookup (including direct /dl/ URLs via mod-updates.json,
        //    download-queue.json, archive filenames, and repair aliases).
        if found.is_none() {
            let matching_entry = journal
                .iter()
                .rev()
                .find(|entry| {
                    sha256.as_deref().is_some_and(|s| entry.vpk_sha256 == s)
                        || orig_sha.as_deref().is_some_and(|s| entry.vpk_sha256 == s)
                })
                .or_else(|| {
                    journal.iter().rev().find(|entry| {
                        entry.slot == *slot
                            && (entry.vpk_bytes == *size_bytes || entry.vpk_bytes == orig_size)
                    })
                })
                .or_else(|| {
                    let candidates: Vec<&deadlock_core::install::InstallJournalEntry> = journal
                        .iter()
                        .filter(|entry| {
                            *size_bytes > 0
                                && (entry.vpk_bytes == *size_bytes || entry.vpk_bytes == orig_size)
                        })
                        .collect();
                    let mut ids: HashSet<u64> = HashSet::new();
                    for entry in &candidates {
                        if let Some(id) = resolve_journal_id(entry).0 {
                            ids.insert(id);
                        }
                    }
                    (ids.len() == 1).then(|| candidates.last().copied()).flatten()
                });
            if let Some(entry) = matching_entry {
                let (gb_id, file_id, q_name) = resolve_journal_id(entry);
                if let Some(id) = gb_id {
                    found = Some(import::RecoveredSlot::NeedsProfile {
                        gamebanana_id: id,
                        file_id,
                        name: q_name,
                        author: None,
                        source: "browse".to_string(),
                        sha256: sha256.clone(),
                    });
                }
            }
        }

        // 6. library-extra.json by unique size_bytes (handles mods reordered to another slot).
        if found.is_none() && *size_bytes > 0 {
            let ids: HashSet<u64> = extras
                .mods
                .iter()
                .filter(|m| m.size_bytes == *size_bytes || m.size_bytes == orig_size)
                .filter_map(|m| m.gamebanana_id)
                .collect();
            if ids.len() == 1
                && let Some(&id) = ids.iter().next()
            {
                found = Some(import::RecoveredSlot::NeedsProfile {
                    gamebanana_id: id,
                    file_id: None,
                    name: None,
                    author: None,
                    source: "browse".to_string(),
                    sha256: sha256.clone(),
                });
            }
        }

        // 7. Extracted VPKs still cached under `<workspace>/downloads/gamebanana-<id>/`.
        if found.is_none()
            && let Some(ref want_sha) = sha256
        {
            for size_key in [*size_bytes, orig_size] {
                if let Some(candidates) = downloads_by_size.get(&size_key) {
                    for (id, cand_path) in candidates {
                        if let Ok(cand_sha) = identify::sha256_file(cand_path)
                            && (cand_sha == *want_sha
                                || orig_sha.as_deref() == Some(cand_sha.as_str()))
                        {
                            found = Some(import::RecoveredSlot::NeedsProfile {
                                gamebanana_id: *id,
                                file_id: None,
                                name: None,
                                author: None,
                                source: "browse".to_string(),
                                sha256: sha256.clone(),
                            });
                            break;
                        }
                    }
                }
                if found.is_some() {
                    break;
                }
            }
        }

        // 8. Optional opt-in telemetry hash lookup.
        if found.is_none() && !offline && hash_lookup
            && let Some(ref sha) = sha256
            && let Some(best) = deadlock_core::telemetry::identify(sha, *size_bytes)
                .ok()
                .and_then(|list| list.into_iter().next())
        {
            found = Some(import::RecoveredSlot::NeedsProfile {
                gamebanana_id: best.gamebanana_mod_id,
                file_id: Some(best.file_id),
                name: None,
                author: None,
                source: "browse".to_string(),
                sha256: sha256.clone(),
            });
        }

        let Some(found) = found else { continue };
        match found {
            import::RecoveredSlot::Full { meta, sha256 } => {
                if import::record_meta(&library_path, meta.clone()).is_ok() {
                    archived_entries.push(import::ArchivedMeta::from_meta(meta, sha256));
                    recovered += 1;
                }
            }
            import::RecoveredSlot::NeedsProfile {
                gamebanana_id,
                file_id,
                name,
                author,
                source,
                sha256,
            } => {
                // Local catalog mirror first: zero HTTP calls, zero rate limits, has name, author,
                // thumbnail and category for every cached GameBanana mod and sound.
                let mirrored = mirror_by_id.get(&gamebanana_id).copied();
                let mirror_complete = mirrored.is_some_and(|m| {
                    !m.name.trim().is_empty() && !m.author.trim().is_empty() && m.thumbnail_url.is_some()
                });
                let profile = if offline || mirror_complete {
                    None
                } else {
                    profile_cache
                        .entry(gamebanana_id)
                        .or_insert_with(|| {
                            if api_calls > 0 {
                                std::thread::sleep(std::time::Duration::from_millis(120));
                            }
                            api_calls += 1;
                            gamebanana::fetch_mod_profile(gamebanana_id).or_else(|_| {
                                gamebanana::fetch_profile(
                                    gamebanana::BrowseSection::Sounds,
                                    gamebanana_id,
                                )
                            })
                            .ok()
                        })
                        .clone()
                };

                let meta = if let Some(ref profile) = profile {
                    let title = if !profile.name.trim().is_empty() {
                        profile.name.clone()
                    } else if let Some(m) = mirrored {
                        m.name.clone()
                    } else {
                        name.unwrap_or_else(|| format!("Mod {gamebanana_id}"))
                    };
                    ModMeta {
                        slot: *slot,
                        size_bytes: *size_bytes,
                        name: title,
                        author: profile
                            .submitter
                            .as_ref()
                            .map(|m| m.name.clone())
                            .or_else(|| mirrored.map(|m| m.author.clone()).filter(|a| !a.is_empty()))
                            .or(author),
                        thumbnail_url: profile
                            .images
                            .first()
                            .map(|img| img.url.clone())
                            .or_else(|| mirrored.and_then(|m| m.thumbnail_url.clone())),
                        gamebanana_id: Some(gamebanana_id),
                        source,
                        recorded_at: String::new(),
                    }
                } else if let Some(m) = mirrored {
                    ModMeta {
                        slot: *slot,
                        size_bytes: *size_bytes,
                        name: m.name.clone(),
                        author: (!m.author.trim().is_empty()).then(|| m.author.clone()).or(author),
                        thumbnail_url: m.thumbnail_url.clone(),
                        gamebanana_id: Some(gamebanana_id),
                        source,
                        recorded_at: String::new(),
                    }
                } else if let Some(title) = name.filter(|t| !t.trim().is_empty()) {
                    ModMeta {
                        slot: *slot,
                        size_bytes: *size_bytes,
                        name: title,
                        author,
                        thumbnail_url: None,
                        gamebanana_id: Some(gamebanana_id),
                        source,
                        recorded_at: String::new(),
                    }
                } else {
                    continue;
                };

                if import::record_meta(&library_path, meta.clone()).is_ok() {
                    archived_entries.push(import::ArchivedMeta::from_meta(meta.clone(), sha256.clone()));
                    if let Some(sha) = sha256 {
                        identities.remember(identify::IdentityEntry {
                            sha256: sha,
                            size_bytes: *size_bytes,
                            gamebanana_id: Some(gamebanana_id),
                            file_id,
                            name: Some(meta.name.clone()),
                            source: "recovered".to_string(),
                        });
                        identities_dirty = true;
                    }
                    let key = mod_extras::SlotKey {
                        slot: *slot,
                        size_bytes: *size_bytes,
                        gamebanana_id: Some(gamebanana_id),
                    };
                    if let Some(ref profile) = profile {
                        let _ = mod_extras::edit_extras(&extras_path, |store| {
                            let entry = store.entry(key);
                            entry.gamebanana_id = Some(gamebanana_id);
                            notes::apply_profile(entry, profile, &heroes);
                        });
                    } else if let Some(m) = mirrored {
                        let (hero, cat, root) = mod_extras::classify(&m.subcategory, &m.category, &heroes);
                        let _ = mod_extras::edit_extras(&extras_path, |store| {
                            let entry = store.entry(key);
                            entry.gamebanana_id = Some(gamebanana_id);
                            if entry.hero.is_none() {
                                entry.hero = hero;
                            }
                            if entry.category.is_none() {
                                entry.category = cat;
                            }
                            if entry.root_category.is_none() {
                                entry.root_category = root;
                            }
                            entry.remote_nsfw |= m.nsfw;
                        });
                    }
                    recovered += 1;
                }
            }
        }
    }

    if !archived_entries.is_empty() {
        let _ = import::remember_in_archive(&library_path, &archived_entries);
    }
    if identities_dirty {
        let _ = identify::write_identities(&identities_path, &identities);
    }
    crate::screens::settings::log::info(format!(
        "Metadata recovery checked {} unknown slot(s), recovered {} (mirror entries: {}, journal: {}, extras: {}, profiles/fp: {})",
        unknown.len(),
        recovered,
        mirror_by_id.len(),
        journal.len(),
        extras.mods.len(),
        fp_index.len(),
    ));
    recovered
}

/// Index extracted `.vpk` files inside `<workspace>/downloads/gamebanana-<id>/` whose byte size
/// is in `wanted_sizes`, so exact SHA-256 checks only hash matching-size candidates.
fn index_downloaded_vpks(
    workspace: &std::path::Path,
    wanted_sizes: &std::collections::HashSet<u64>,
) -> std::collections::HashMap<u64, Vec<(u64, PathBuf)>> {
    let mut out: std::collections::HashMap<u64, Vec<(u64, PathBuf)>> = std::collections::HashMap::new();
    if wanted_sizes.is_empty() {
        return out;
    }
    let downloads = workspace.join(deadlock_core::install::DOWNLOADS_DIR_NAME);
    let Ok(entries) = std::fs::read_dir(downloads) else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(id) = name
            .strip_prefix("gamebanana-")
            .and_then(|rest| rest.parse::<u64>().ok())
        else {
            continue;
        };
        let mut stack = vec![entry.path()];
        while let Some(dir) = stack.pop() {
            let Ok(children) = std::fs::read_dir(dir) else {
                continue;
            };
            for child in children.flatten() {
                let p = child.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("vpk"))
                    && let Ok(meta) = child.metadata()
                    && wanted_sizes.contains(&meta.len())
                {
                    out.entry(meta.len()).or_default().push((id, p));
                }
            }
        }
    }
    out
}

/// Previews come from GameBanana's image hosts only, the one image source on the network
/// allowlist. Another manager's record could name any URL; those stay placeholders.
fn allowed_image(url: &str) -> bool {
    deadlock_core::gamebanana::is_gamebanana_url(url)
}

// --- fixtures ----------------------------------------------------------------------

/// Names and previews for the demo library. Previews are read from the local image cache so
/// the scene needs no network; with an empty cache the cards show placeholders.
pub fn stage_demo(st: &mut State) {
    let names: [(u16, &str, Option<&str>); 10] = [
        (1, "Chromamancer Violet", Some("tselky")),
        (2, "Asa Mitaka over Paige", Some("toast068")),
        (3, "Random Respawn Dances", Some("Bailey31")),
        (4, "The Rebelcapin Collection", Some("dunder_duck")),
        (5, "Mirage Sinclair", Some("MOJKQUEIRA")),
        (7, "Celeste Strawberries over Healing Snacks", Some("Aceman3000")),
        (9, "Taokaka over Drifter", Some("_Elar_")),
        (11, "Kurumi Tokisaki over Paradox", Some("10385")),
        (12, "Soul Container but it is my friend", None),
        (18, "", None),
    ];
    let thumbs = demo_thumbs(st, 9);
    let mut library = Library::default();
    for (n, (slot, name, author)) in names.into_iter().enumerate() {
        if name.is_empty() {
            continue;
        }
        let size = st
            .addons
            .addons
            .iter()
            .find(|addon| addon.slot == slot)
            .map(|addon| addon.size_bytes)
            .unwrap_or(0);
        library.mods.push(ModMeta {
            slot,
            size_bytes: size,
            name: name.to_string(),
            author: author.map(str::to_string),
            thumbnail_url: thumbs.get(n).cloned(),
            gamebanana_id: Some(600_000 + u64::from(slot)),
            source: "browse".to_string(),
            recorded_at: String::new(),
        });
    }
    st.installed.library = library;
    stage_extras(st);
}

/// Hero, category, tags, a pin and a named list for the demo library.
fn stage_extras(st: &mut State) {
    use deadlock_core::mod_extras::{Extras, ModExtra, ModList};
    type Fact<'a> = (u16, &'a str, &'a str, &'a str, &'a [&'a str], bool);
    let facts: [Fact; 9] = [
        (1, "Violet", "Skins", "Violet", &["main"], false),
        (2, "Paige", "Skins", "Paige", &[], true),
        (3, "Yamato", "Skins", "Yamato", &["comp"], false),
        (4, "HUD", "HUD", "", &["comp"], false),
        (5, "Sinclair", "Skins", "Sinclair", &[], false),
        (7, "HUD", "HUD", "", &["ranked"], true),
        (9, "Drifter", "Skins", "Drifter", &[], false),
        (11, "Paradox", "Skins", "Paradox", &["comp"], false),
        (12, "Soul containers", "Misc", "", &[], false),
    ];
    let mut extras = Extras::default();
    for (n, (slot, category, root, hero, tags, pinned)) in facts.into_iter().enumerate() {
        let size = st
            .addons
            .addons
            .iter()
            .find(|addon| addon.slot == slot)
            .map(|addon| addon.size_bytes)
            .unwrap_or(0);
        extras.mods.push(ModExtra {
            uid: format!("demo-{n:02}"),
            slot,
            size_bytes: size,
            gamebanana_id: Some(600_000 + u64::from(slot)),
            fetched: true,
            hero: (!hero.is_empty()).then(|| hero.to_string()),
            category: Some(category.to_string()),
            root_category: Some(root.to_string()),
            tags: tags.iter().map(|tag| tag.to_string()).collect(),
            pinned,
            always_first: slot == 1,
            remote_nsfw: slot == 12,
            ..ModExtra::default()
        });
    }
    extras.lists.push(ModList {
        id: "demo-comp".to_string(),
        name: "Comp".to_string(),
        members: vec!["demo-02".to_string(), "demo-03".to_string(), "demo-07".to_string()],
        random_each_launch: false,
        last_pick: None,
    });
    st.installed.notes.extras = extras;
}

/// Up to `count` cached images as `demo-thumb:N` keys, queued for decode in `setup`.
pub fn demo_thumbs(st: &mut State, count: usize) -> Vec<String> {
    let dir = crate::data::data_dir().join("cache").join("images");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| {
                    let name = path.to_string_lossy().to_lowercase();
                    name.ends_with(".jpg") || name.ends_with(".png") || name.ends_with(".webp")
                })
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    let mut keys = Vec::new();
    for (n, path) in files.into_iter().take(count).enumerate() {
        if let Ok(bytes) = std::fs::read(&path) {
            let key = format!("demo-thumb:{n}");
            st.pending_thumbs.push((key.clone(), bytes));
            keys.push(key);
        }
    }
    keys
}

/// The `installed-empty` scene: a detected game with an empty addon folder.
pub fn stage_empty(st: &mut State) {
    st.load_demo();
    st.screen = Screen::Installed;
    st.addons = crate::model::AddonLibrary {
        scanned: true,
        ..Default::default()
    };
    importer::stage_demo_sources(st);
}

// --- folder actions -------------------------------------------------------------------

pub(super) fn addons_folder(s: &State) -> PathBuf {
    s.addons_dir
        .clone()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(&s.paths.game).join("game/citadel/addons"))
}

/// Reveal a file or folder in the system file manager. This is a read-only app
/// action: no game file is renamed, copied or written.
pub(super) fn reveal(status: &mut String, path: PathBuf) {
    if rune::is_headless() {
        *status = format!("Headless run: reveal was not sent for {}.", path.display());
        return;
    }
    if !path.exists() {
        *status = format!("{} does not exist on disk.", path.display());
        return;
    }
    let result = reveal_command(&path);
    *status = match result {
        Ok(()) => format!("Revealed {} in the file manager.", path.display()),
        Err(error) => format!(
            "The file manager could not open {}: {error}",
            path.display()
        ),
    };
}

#[cfg(target_os = "macos")]
fn reveal_command(path: &PathBuf) -> Result<(), String> {
    std::process::Command::new("open")
        .arg("-R")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(target_os = "windows")]
fn reveal_command(path: &PathBuf) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("explorer")
        .raw_arg(deadlock_core::autoexec::windows_select_argument(path))
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn reveal_command(path: &PathBuf) -> Result<(), String> {
    let folder = path.parent().unwrap_or(path);
    std::process::Command::new("xdg-open")
        .arg(folder)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

// --- dialogs ---------------------------------------------------------------------------

/// The import review when one is open; otherwise the enable or disable confirm. A slot toggle
/// is one rename in the addon folder.
pub fn dialog(s: &State, u: &Ui) -> Option<El> {
    if let Some(dialog) = enable::dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = importer::dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = search::recap_dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = notes::dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = tools::scan_dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = safety_review::dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = folder_fix::dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = tools::identify_dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = tools::health_dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = tools::merge_dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = pack_all::dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = tools::fonts_dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = search::search_dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = layout::picker_dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = order::dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = backups::dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = checks::dialog(s, u) {
        return Some(dialog);
    }
    if let Some(dialog) = imprint::dialog(s, u) {
        return Some(dialog);
    }
    if s.installed.trash.open {
        return Some(trash_dialog(s, u));
    }
    if let Some(dialog) = waiting::dialog(s, u) {
        return Some(dialog);
    }
    if let Some(confirm) = &s.installed.confirm {
        return Some(confirm_dialog(s, u, confirm));
    }
    if let Some(enable) = s.installed.bulk {
        return Some(bulk_dialog(s, u, enable));
    }
    let (slot, enable) = s.addon_dialog?;
    let addon = s.addons.addons.iter().find(|addon| addon.slot == slot);
    let name = addon
        .and_then(|addon| meta_for(s, addon))
        .map(|meta| meta.name.clone())
        .unwrap_or_else(|| format!("slot {}", deadlock_core::addons::slot_label(slot)));
    let file = addon
        .map(|addon| addon.file.clone())
        .unwrap_or_else(|| format!("pak{slot:02}_dir.vpk"));
    let title = if enable { "Turn on" } else { "Turn off" };
    let close = |st: &mut State| st.addon_dialog = None;
    Some(
        u.dialog_shell()
            .key("addon-toggle-dialog")
            .role("dialog")
            .label(format!("{title} {name}"))
            .w(440.0)
            .padding(24.0)
            .gap(16.0)
            .modal(true, close)
            .child(text(format!("{title} {name}?")).font(H1).color(u.ink).wrap())
            .child(
                text(if enable {
                    "The game loads it the next time it starts."
                } else {
                    "The game stops loading it. You can turn it back on any time."
                })
                .font(BODY)
                .color(u.muted)
                .wrap(),
            )
            .child(u.kv("Slot", &format!("{slot:02}"), u.ink))
            .child(u.kv("File", &file, u.muted))
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .child(spacer())
                    .child(
                        u.action("Cancel", ActionKind::Ghost)
                            .cursor(rune::Cursor::Pointer)
                            .on_press(close),
                    )
                    .child(
                        u.action(title, ActionKind::Primary)
                            .cursor(rune::Cursor::Pointer)
                            .on_press(move |st: &mut State| toggle_one(st, slot, enable)),
                    ),
            ),
    )
}

/// The confirm for a bulk switch: how many slot files it renames, and which.
fn bulk_dialog(s: &State, u: &Ui, enable: bool) -> El {
    let targets: Vec<&AddonRow> = bulk_targets(s, enable);
    let count = targets.len();
    let title = format!(
        "Turn {} {count} mod{}?",
        if enable { "on" } else { "off" },
        if count == 1 { "" } else { "s" }
    );
    let close = |st: &mut State| st.installed.bulk = None;
    let mut names = col().w_full().gap(4.0);
    for addon in targets.iter().take(6) {
        names = names.child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(text(deadlock_core::addons::slot_label(addon.slot)).font(MICRO).color(u.faint).w(28.0))
                .child(text(display_name(s, addon)).font(BODY).color(u.prose).truncate()),
        );
    }
    if count > 6 {
        names = names.child(text(format!("and {} more", count - 6)).font(SMALL).color(u.faint));
    }
    u.dialog_shell()
        .key("installed-bulk-dialog")
        .role("dialog")
        .label(title.clone())
        .w(460.0)
        .padding(24.0)
        .gap(16.0)
        .modal(true, close)
        .child(text(title.clone()).font(H1).color(u.ink).wrap())
        .child(
            text(if enable {
                "The game loads them the next time it starts."
            } else {
                "The game stops loading them. You can turn them back on any time."
            })
            .font(BODY)
            .color(u.muted)
            .wrap(),
        )
        .child(names)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(dont_ask_row(s, u))
                .child(spacer())
                .child(
                    u.action("Cancel", ActionKind::Ghost)
                        .cursor(rune::Cursor::Pointer)
                        .on_press(close),
                )
                .child(
                    u.action(if enable { "Turn on" } else { "Turn off" }, ActionKind::Primary)
                        .key("installed-bulk-confirm")
                        .cursor(rune::Cursor::Pointer)
                        .on_press(move |st: &mut State| {
                            remember_dont_ask(st, SKIP_BULK);
                            apply_bulk(st, enable);
                        }),
                ),
        )
}

/// Disabled only, sorted by name, with the bulk confirm open.
pub fn scene_bulk(s: &mut State) {
    crate::app::scene_demo_installed(s);
    s.installed.show = Show::Disabled;
    s.installed.sort = Sort::Name;
    s.installed.bulk = Some(true);
}

/// The source dropdown open.
pub fn scene_source_menu(s: &mut State) {
    crate::app::scene_demo_installed(s);
    s.installed.menu = Some(Menu::Source);
}

/// Files dragged over the page.
pub fn scene_drop(s: &mut State) {
    crate::app::scene_demo_installed(s);
    s.installed.drop_hover = true;
}

/// A hero and a tag filter on, with the filter chips.
pub fn scene_filters(s: &mut State) {
    crate::app::scene_demo_installed(s);
    s.installed.notes.hero = Some("Paradox".to_string());
    s.installed.notes.tags_in = vec![(deadlock_core::mod_extras::TagKind::Custom, "comp".to_string())];
}

/// The list look.
pub fn scene_list(s: &mut State) {
    crate::app::scene_demo_installed(s);
    s.installed.layout = layout::Layout::List;
    s.installed.hovered = Some(3);
}

/// Two files of one GameBanana mod as a variant card, its picker open.
pub fn scene_variants(s: &mut State) {
    crate::app::scene_demo_installed(s);
    let size = |st: &State, slot: u16| {
        st.addons
            .addons
            .iter()
            .find(|addon| addon.slot == slot)
            .map(|addon| addon.size_bytes)
            .unwrap_or(0)
    };
    // Slot 11 and 18 are the same mod in the demo, so the card has two files.
    if let Some(meta) = s.installed.library.mods.iter_mut().find(|meta| meta.slot == 11) {
        meta.gamebanana_id = Some(640_018);
    }
    let size_18 = size(s, 18);
    s.installed.library.mods.push(ModMeta {
        slot: 18,
        size_bytes: size_18,
        name: "Kurumi Tokisaki over Paradox".to_string(),
        author: Some("10385".to_string()),
        thumbnail_url: None,
        gamebanana_id: Some(640_018),
        source: "browse".to_string(),
        recorded_at: String::new(),
    });
    stage_extras(s);
    use deadlock_core::mod_extras::ModExtra;
    s.installed.notes.extras.mods.push(ModExtra {
        uid: "demo-18".to_string(),
        slot: 18,
        size_bytes: size_18,
        gamebanana_id: Some(640_018),
        fetched: true,
        variant_label: Some("4K textures".to_string()),
        category: Some("Paradox".to_string()),
        root_category: Some("Skins".to_string()),
        hero: Some("Paradox".to_string()),
        ..ModExtra::default()
    });
    for entry in &mut s.installed.notes.extras.mods {
        if entry.slot == 11 {
            entry.variant_label = Some("2K textures".to_string());
        }
    }
    layout::open_picker(s, Some("gb:640018".to_string()));
}

/// The tags dialog for one card.
pub fn scene_tags(s: &mut State) {
    crate::app::scene_demo_installed(s);
    s.installed.notes.text = TextEdit::new("comp, ranked");
    s.installed.notes.dialog = Some(notes::Dialog::Tags(3));
}

/// The one tag menu open, one tag included and one excluded.
pub fn scene_tag_menu(s: &mut State) {
    use deadlock_core::mod_extras::TagKind;
    crate::app::scene_demo_installed(s);
    s.installed.notes.tags_in = vec![(TagKind::Custom, "comp".to_string())];
    s.installed.notes.tags_out = vec![(TagKind::Base, "Skins".to_string())];
    s.installed.menu = Some(Menu::Tag);
}

/// Repair the mods folder, with a finding in every section.
pub fn scene_folder_fix(s: &mut State) {
    crate::app::scene_demo_installed(s);
    folder_fix::stage_scene(s);
}

/// The mod lists dialog with the selection behind it.
pub fn scene_lists(s: &mut State) {
    crate::app::scene_demo_installed(s);
    s.installed.selected = [2, 3, 9].into_iter().collect();
    s.installed.notes.dialog = Some(notes::Dialog::Lists);
}

/// The local mod editor.
pub fn scene_edit(s: &mut State) {
    crate::app::scene_demo_installed(s);
    s.installed.notes.text = TextEdit::new("Chromamancer Violet");
    s.installed.notes.dialog = Some(notes::Dialog::EditLocal(1));
}

/// The card menu's "More actions" page.
pub fn scene_card_more(s: &mut State) {
    crate::app::scene_demo_installed(s);
    s.installed.menu = Some(Menu::CardMore(2));
    s.installed.hovered = Some(2);
}

/// The card menu's tools page.
pub fn scene_tools_menu(s: &mut State) {
    crate::app::scene_demo_installed(s);
    s.installed.menu = Some(Menu::Tools(2));
    s.installed.hovered = Some(2);
}

/// A safety scan report with a program and a script in it.
pub fn scene_safety(s: &mut State) {
    crate::app::scene_demo_installed(s);
    use deadlock_core::mod_safety::{Finding, Risk, ScanReport};
    let report = ScanReport {
        findings: vec![
            Finding {
                path: "bin/helper.exe".to_string(),
                risk: Risk::Program,
                call: String::new(),
            },
            Finding {
                path: "panorama/layout/hud.xml".to_string(),
                risk: Risk::Remote,
                call: "fetch(".to_string(),
            },
            Finding {
                path: "scripts/hello.js".to_string(),
                risk: Risk::Script,
                call: String::new(),
            },
        ],
        more: 0,
        entries: 214,
        error: None,
    };
    if let Some(addon) = s.addons.addons.iter().find(|addon| addon.slot == 2) {
        s.installed
            .tools
            .scans
            .insert((2, addon.size_bytes), report.clone());
    }
    s.installed.tools.scan = Some(tools::ScanUi {
        slot: 2,
        report: Some(report),
    });
}

/// The identify dialog for an unknown file, after a failed lookup.
pub fn scene_identify(s: &mut State) {
    crate::app::scene_demo_installed(s);
    s.installed.tools.identify = Some(tools::IdentifyUi {
        slot: 18,
        link: TextEdit::new("https://gamebanana.com/mods/"),
        found: None,
        stage: tools::Stage::Failed,
        error: None,
        job: Job::default(),
        pending: None,
    });
}

/// The compatibility review with two mods to look at.
pub fn scene_health(s: &mut State) {
    crate::app::scene_demo_installed(s);
    use deadlock_core::mod_health::{Issue, IssueKind, SlotReview};
    s.installed.tools.health = Some(tools::HealthUi {
        reviews: vec![
            SlotReview {
                slot: 2,
                issues: vec![
                    Issue {
                        kind: IssueKind::Moved,
                        path: "models/heroes/paige/paige_body.vmdl_c".to_string(),
                        now_at: Some("models/heroes_paige/paige_body.vmdl_c".to_string()),
                    },
                    Issue {
                        kind: IssueKind::Gone,
                        path: "materials/heroes/paige/old.vmat_c".to_string(),
                        now_at: None,
                    },
                ],
                more: 0,
                entries: 340,
                missing: 2,
                error: None,
            },
            SlotReview {
                slot: 9,
                issues: vec![Issue {
                    kind: IssueKind::Skeleton,
                    path: "models/heroes_wip/drifter/drifter.vmdl_c".to_string(),
                    now_at: None,
                }],
                more: 0,
                entries: 120,
                missing: 1,
                error: None,
            },
        ],
        running: false,
        confirm_off: false,
        error: None,
        job: Job::default(),
        checked: 7,
    });
}

/// The merge dialog with three mods picked and a preview.
pub fn scene_merge(s: &mut State) {
    crate::app::scene_demo_installed(s);
    s.installed.tools.merge = Some(tools::MergeUi {
        picked: [1, 2, 3].into_iter().collect(),
        name: TextEdit::new("All my skins"),
        strict: false,
        preview: Some(deadlock_core::mod_merge::MergePreview {
            sources: Vec::new(),
            paths: 612,
            collisions: vec![(
                "materials/models/heroes/atlas/atlas_body.vmat_c".to_string(),
                vec![3, 2, 1],
            )],
            bytes: 48 * 1024 * 1024,
            error: None,
        }),
        stage: tools::MergeStage::Picking,
        error: None,
    });
}

/// The solo test line above the cards.
pub fn scene_solo(s: &mut State) {
    crate::app::scene_demo_installed(s);
    s.installed.solo = Some(search::Solo {
        name: "Asa Mitaka over Paige".to_string(),
        others: vec![
            (1, 0, "demo-00".to_string()),
            (3, 0, "demo-02".to_string()),
            (4, 0, "demo-03".to_string()),
        ],
    });
}

/// The broken mod search in its second round.
pub fn scene_bisect(s: &mut State) {
    crate::app::scene_demo_installed(s);
    search::search_open(s);
    let picked: Vec<u16> = s.installed.search.picked.iter().copied().collect();
    let original = s.installed.search.original.clone();
    let mut bisect = deadlock_core::bisect::Bisect::new(&original, &picked);
    bisect.judge(deadlock_core::bisect::Verdict::Works);
    s.installed.search.search = Some(bisect);
}

/// The recap after a bulk switch.
pub fn scene_recap(s: &mut State) {
    crate::app::scene_demo_installed(s);
    let mut recap = search::Recap::new("Turned off 4 mods");
    recap.done = vec![
        "Asa Mitaka over Paige".to_string(),
        "Random Respawn Dances".to_string(),
        "Mirage Sinclair".to_string(),
    ];
    recap.failed = vec![(
        "Celeste Strawberries".to_string(),
        "Slot 07 is in use.".to_string(),
    )];
    recap.skipped = vec!["09 Taiga".to_string()];
    recap.stopped = Some("Stopped after the first failure.".to_string());
    s.installed.recap = Some(recap);
}

/// The fonts prompt for a mod that ships one.
pub fn scene_fonts(s: &mut State) {
    crate::app::scene_demo_installed(s);
    s.installed.tools.fonts = Some(tools::FontUi {
        slot: 2,
        fonts: vec![deadlock_core::fonts::Font {
            file_name: "Brotherhood.ttf".to_string(),
            family: "Brotherhood".to_string(),
            bytes: 92_000,
        }],
        stage: tools::Stage::Found,
        error: None,
        installed: false,
    });
}

// --- icons not in the generated set (Lucide, ISC) -------------------------------------

static ARROW_DOWN: rune::Icon = rune::Icon {
    name: "sigil-installed-arrow-down",
    view: 24.0,
    body: r#"<g fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14"/><path d="m19 12-7 7-7-7"/></g>"#,
};
static ARROW_UP_TO_LINE: rune::Icon = rune::Icon {
    name: "sigil-installed-arrow-up-to-line",
    view: 24.0,
    body: r#"<g fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M5 3h14"/><path d="m18 13-6-6-6 6"/><path d="M12 7v14"/></g>"#,
};
static ARROW_RIGHT: rune::Icon = rune::Icon {
    name: "sigil-installed-arrow-right",
    view: 24.0,
    body: r#"<g fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="m12 5 7 7-7 7"/></g>"#,
};

pub(super) fn menu_rule(u: &Ui) -> El {
    el().w_full().h(1.0).my(4.0).fill(u.hair)
}

/// A menu row for a destructive action: rose icon and label.
fn danger_item(u: &Ui, key: &str, label: &str) -> El {
    row()
        .key(key)
        .w_full()
        .h(crate::ui::CONTROL_L)
        .px(10.0)
        .gap(10.0)
        .center_y()
        .radius(crate::ui::r(6.0))
        .role("menuitem")
        .label(label)
        .focusable(true)
        .hover(u.rose.alpha(0.10))
        .press(u.rose.alpha(0.16))
        .cursor(rune::Cursor::Pointer)
        .child(icon(&icons::TRASH_2, 16.0).color(u.rose).a11y_hidden())
        .child(text(label.to_string()).font(BODY).color(u.rose).a11y_hidden())
}

// --- selection -------------------------------------------------------------------------

/// Pick or unpick one card. With Shift, everything shown between the last pick and this
/// card is picked.
pub(super) fn pick(st: &mut State, slot: u16, shift: bool) {
    let v = &st.installed;
    if shift && let Some(anchor) = v.anchor {
        let order: Vec<u16> = shown_order(st);
        let a = order.iter().position(|&s| s == anchor);
        let b = order.iter().position(|&s| s == slot);
        if let (Some(a), Some(b)) = (a, b) {
            let (lo, hi) = (a.min(b), a.max(b));
            let range: Vec<u16> = order[lo..=hi].to_vec();
            st.installed.selected.extend(range);
            st.installed.anchor = Some(slot);
            return;
        }
    }
    if !st.installed.selected.remove(&slot) {
        st.installed.selected.insert(slot);
    }
    st.installed.anchor = Some(slot);
}

/// The shown cards in the order they are drawn: the Enabled group, then Disabled.
fn shown_order(s: &State) -> Vec<u16> {
    let shown = shown_addons(s);
    let held = hold::active(s);
    let mut order: Vec<u16> = shown.iter().filter(|a| hold::group_of(held, a)).map(|a| a.slot).collect();
    order.extend(shown.iter().filter(|a| !hold::group_of(held, a)).map(|a| a.slot));
    order
}

fn select_all_shown(st: &mut State) {
    let order = shown_order(st);
    st.installed.selected.extend(order);
}

/// The selection bar: an overlay at the bottom of the page while mods are picked, so the
/// toolbar, the status row and the list never move. Buttons that do not apply are disabled in
/// place.
fn selection_bar(s: &State, u: &Ui, idx: &index::Index) -> El {
    let count = s.installed.selected.len();
    let shown = shown_order(s);
    let all = shown.iter().all(|slot| s.installed.selected.contains(slot));
    let on = bulk_targets(s, true).len();
    let off = bulk_targets(s, false).len();
    let available = available_updates_in(s, idx);
    let updates: Vec<u16> = s
        .installed
        .selected
        .iter()
        .copied()
        .filter(|slot| available.contains(slot))
        .collect();
    let small = |label: &str, key: &str, enabled: bool| {
        u.off(u.action_m(label, ActionKind::Secondary).key(key.to_string()).cursor(rune::Cursor::Pointer), !enabled)
    };
    let lead = vec![
        u.close_button(tr("Clear the selection"))
            .key("installed-select-clear")
            .cursor(rune::Cursor::Pointer)
            .on_press(|st: &mut State| {
                st.installed.selected.clear();
                st.installed.anchor = None;
            }),
        // The count rolls as cards are picked (`Ui::count`), in a fixed box.
        row()
            .min_w(96.0)
            .gap(4.0)
            .center_y()
            .label(fill(tr("{} selected"), &[&count.to_string()]))
            .child(u.count("installed-selected-count", count, crate::ui::BODY_NUM, u.ink, 28.0).a11y_hidden())
            .child(text(tr("selected")).font(BODY).color(u.ink).a11y_hidden()),
        u.off(u.action_m(&fill(tr("Select all {}"), &[&shown.len().to_string()]), ActionKind::Ghost).key("installed-select-all").cursor(rune::Cursor::Pointer), all)
            .on_press(move |st: &mut State| {
                if !all {
                    select_all_shown(st)
                }
            }),
    ];
    let has_updates = !updates.is_empty();
    let update_label = if has_updates { fill(tr("Update {}"), &[&updates.len().to_string()]) } else { tr("Update").to_string() };
    let mut actions = vec![
        small(&update_label, "installed-selection-update", has_updates).on_press(move |st: &mut State| {
            if !updates.is_empty() {
                ask(st, Confirm::UpdateAll(updates.clone()))
            }
        }),
        small(tr("Turn on"), "installed-selection-on", off > 0).on_press(move |st: &mut State| {
            if off > 0 {
                ask_bulk(st, true)
            }
        }),
        small(tr("Turn off"), "installed-selection-off", on > 0).on_press(move |st: &mut State| {
            if on > 0 {
                ask_bulk(st, false)
            }
        }),
    ];
    if crate::ui::fit() == crate::ui::Fit::Full {
        actions.push(
            small(tr("Copy"), "installed-selection-copy", true)
                .label(tr("Copy the selected mods as a list"))
                .on_press_tx(|st: &mut State, tx: &mut Tx| {
                    let picked = st.installed.selected.clone();
                    tx.copy(copy_lines_of(st, Some(&picked)));
                    st.status = tr("Mod list copied.").to_string();
                }),
        );
    }
    actions.push(
        u.action_m(tr("Delete"), ActionKind::Danger)
            .key("installed-selection-delete")
            .cursor(rune::Cursor::Pointer)
            .on_press(|st: &mut State| {
                let slots: Vec<u16> = st.installed.selected.iter().copied().collect();
                ask(st, Confirm::Delete(slots));
            }),
    );
    actions.push(
        u.icon_block(&icons::ELLIPSIS, tr("More for the selection"))
            .size(28.0, 28.0)
            .key("installed-selection-more")
            .cursor(rune::Cursor::Pointer)
            .on_press(|st: &mut State| open_menu(st, Menu::Selection)),
    );
    u.selection_bar("installed-selection", lead, actions)
}

// --- writes ----------------------------------------------------------------------------

pub(super) fn trash_dir() -> PathBuf {
    trash::trash_root(&crate::data::data_dir())
}

pub(super) fn library_file() -> PathBuf {
    import::library_path(&crate::data::data_dir())
}

/// Read the addon folder again, now and on the worker, and the library after it.
pub(super) fn rescan(st: &mut State) {
    st.installed.library_sig = None;
    crate::data::scan_addons_now(st);
    crate::data::start_addon_scan(st);
}

/// The game folder, or `None` with the reason in the status line (and in the demo).
pub(super) fn writable_game(st: &mut State) -> Option<PathBuf> {
    if st.demo {
        st.status = "Demo library: nothing was changed.".to_string();
        return None;
    }
    let root = st.game_root.clone();
    if root.is_none() {
        st.status = "Set the game folder in Settings first.".to_string();
    }
    root
}

/// Switch several slots with one Undo, then warn when every slot is in use.
pub(super) fn apply_switch(
    st: &mut State,
    game_root: &std::path::Path,
    wanted: &BTreeMap<u16, bool>,
    line: String,
) {
    // While the game holds the files: only turning off can wait (each mod its own change);
    // a mix of on and off cannot, or half of it would land now.
    if waiting::must_wait(st) && wanted.values().any(|on| !on) {
        let on_now: std::collections::BTreeSet<u16> =
            st.addons.addons.iter().filter(|a| a.enabled).map(|a| a.slot).collect();
        let offs: Vec<u16> = wanted.iter().filter(|(slot, on)| !**on && on_now.contains(slot)).map(|(slot, _)| *slot).collect();
        let ons = wanted.iter().any(|(slot, on)| *on && !on_now.contains(slot));
        if ons {
            waiting::refuse_held(st, waiting::HELD_MIXED);
        } else {
            waiting::offer(st, deadlock_core::pending::PendingKind::TurnOff, offs, false);
        }
        return;
    }
    if crate::screens::settings::watch::refuse_while_running(st) {
        return;
    }
    match deadlock_core::addons::set_many(game_root, wanted, true) {
        Ok(report) => {
            crate::screens::settings::product::switched(st, report.done.iter().map(|done| done.slot), &wanted);
            // The rows follow the renames now; the overlaps are read again on the worker.
            crate::data::addons_switched(st, &report.done);
            if !report.done.is_empty() {
                st.installed.last_undo = Some(Undo::Toggle(report.done));
                st.installed.undo_fresh = true;
            }
            st.status = if report.failed.is_empty() {
                line
            } else {
                format!("{line} {} could not be switched.", report.failed.len())
            };
        }
        Err(error) => {
            st.status = error.to_string();
            rescan(st);
        }
    }
    warn_at_cap(st);
}

/// The slot cap. Past 99 mods Sigil fills extra addon folders (`sigil-addons2` and on), so the
/// cap is [`deadlock_core::addons::MAX_SLOT`]; say so when it is reached.
pub(super) fn warn_at_cap(st: &mut State) {
    let used = st.addons.addons.len();
    if used >= usize::from(deadlock_core::addons::MAX_SLOT) {
        crate::notify::push(
            st,
            crate::notify::Notice::warning("Every addon slot is in use")
                .detail(format!(
                    "All {} slots hold a mod. Remove one before adding another.",
                    deadlock_core::addons::MAX_SLOT
                )),
        );
    }
}

/// The card switch: one rename, remembered for Undo.
pub(super) fn toggle_one(st: &mut State, slot: u16, enable: bool) {
    st.addon_dialog = None;
    hold::hold(st, &[slot]);
    // Turning back on a mod that waits to turn off only takes it out of the queue.
    if let Some(change) = waiting::for_slot(st, slot)
        && change.kind == deadlock_core::pending::PendingKind::TurnOff
        && enable
    {
        let id = change.id;
        waiting::cancel(st, id);
        return;
    }
    // The game holds an enabled mod's file open: turning it off waits for the game to close.
    // Turning on renames a file the game never opened, so it runs now.
    if !enable && waiting::must_wait(st) {
        waiting::offer(st, deadlock_core::pending::PendingKind::TurnOff, vec![slot], false);
        return;
    }
    if crate::screens::settings::watch::refuse_while_running(st) {
        return;
    }
    let Some(game_root) = writable_game(st) else {
        return;
    };
    match deadlock_core::addons::set_enabled(&game_root, slot, enable, true) {
        Ok(result) => {
            crate::screens::settings::product::toggled(st, result.slot, enable);
            st.status = format!("Slot {:02} turned {}.", result.slot, if enable { "on" } else { "off" });
            // One rename: the row follows it now, and the overlap read of every enabled mod
            // runs on the scan worker, so the switch flips in the press's own commit.
            crate::data::addons_switched(st, std::slice::from_ref(&result));
            st.installed.last_undo = Some(Undo::Toggle(vec![result]));
            st.installed.undo_fresh = true;
            warn_at_cap(st);
        }
        Err(error) if !enable && deadlock_core::error::mentions_in_use(&error.to_string()) => {
            st.status = error.to_string();
            waiting::offer(st, deadlock_core::pending::PendingKind::TurnOff, vec![slot], true);
        }
        // Another program switched, moved or removed the file since Sigil read the folder.
        Err(error) => {
            if !crate::data::switch_refused(st, &game_root, slot, enable) {
                st.status = error.to_string();
            }
        }
    }
}

/// Open a confirm, or run the change at once when the user said not to ask.
pub(super) fn ask(st: &mut State, confirm: Confirm) {
    st.installed.menu = None;
    // While the game runs a delete would fail on its open files: ask to wait instead.
    if let Confirm::Delete(slots) = &confirm
        && waiting::must_wait(st)
    {
        waiting::offer(st, deadlock_core::pending::PendingKind::Delete, slots.clone(), false);
        return;
    }
    // A load order change or an update cannot wait faithfully: say so before the confirm.
    let held = match &confirm {
        Confirm::Reorder(_) => Some(waiting::HELD_ORDER),
        Confirm::UpdateAll(_) => Some(waiting::HELD_UPDATE),
        Confirm::Delete(_) => None,
    };
    if let Some(reason) = held
        && waiting::refuse_held(st, reason)
    {
        return;
    }
    if st.prefs.skip_confirm.contains(confirm.id()) {
        run_confirm(st, confirm);
    } else {
        st.installed.dont_ask = false;
        st.installed.confirm = Some(confirm);
    }
}

fn run_confirm(st: &mut State, confirm: Confirm) {
    st.installed.confirm = None;
    match confirm {
        Confirm::Delete(slots) => delete(st, slots),
        Confirm::Reorder(plan) => reorder(st, plan),
        Confirm::UpdateAll(slots) => {
            let slots = scoped(st, &slots);
            queue_updates(st, slots)
        }
    }
}

/// Persist "Don't ask again" for this kind of confirm when it is ticked.
fn remember_dont_ask(st: &mut State, id: &'static str) {
    if st.installed.dont_ask {
        crate::prefs::edit(st, |p| {
            p.skip_confirm.insert(id.to_string());
        });
        st.installed.dont_ask = false;
    }
}

fn dont_ask_row(s: &State, u: &Ui) -> El {
    let on = s.installed.dont_ask;
    row()
        .key("installed-dont-ask")
        .h(32.0)
        .gap(8.0)
        .center_y()
        .focusable(true)
        .role("checkbox")
        .checked(on)
        .label("Don't ask again")
        .cursor(rune::Cursor::Pointer)
        .on_press(|st: &mut State| st.installed.dont_ask = !st.installed.dont_ask)
        .child(check_box(u, on, false))
        .child(text("Don't ask again").font(BODY).color(u.muted).a11y_hidden())
}

/// Move the slots' files to Sigil's trash (`deadlock_core::trash::trash_slots`) and drop
/// their library entries; Undo restores both.
fn delete(st: &mut State, slots: Vec<u16>) {
    if crate::screens::settings::watch::refuse_while_running(st) {
        return;
    }
    let Some(game_root) = writable_game(st) else {
        return;
    };
    let items: Vec<(u16, Option<ModMeta>)> = slots
        .iter()
        .map(|&slot| {
            let meta = st
                .addons
                .addons
                .iter()
                .find(|addon| addon.slot == slot)
                .and_then(|addon| meta_for(st, addon).cloned());
            (slot, meta)
        })
        .collect();
    if st.demo || rune::is_headless() {
        let (entries, errors) = trash::trash_slots(&game_root, &trash_dir(), &items, true);
        finish_delete(st, entries, errors);
        return;
    }
    // Moving several files, and dropping their library entries, is disk work: it runs on the
    // worker, never in a frame.
    let trash_root = trash_dir();
    let library = library_file();
    let wake = st.wake.clone();
    st.installed.trash_job.start(wake, move || {
        let (entries, errors) = trash::trash_slots(&game_root, &trash_root, &items, true);
        if !entries.is_empty() {
            let mut store = import::read_library(&library).unwrap_or_default();
            store
                .mods
                .retain(|meta| !entries.iter().any(|entry| entry.manifest.slot == meta.slot));
            let _ = import::write_library(&library, &store);
        }
        Ok((entries, errors))
    });
    st.status = format!(
        "Moving {} mod{} to the trash.",
        slots.len(),
        if slots.len() == 1 { "" } else { "s" }
    );
}

/// Take the worker's result: drop the library entries, keep the Undo and say what happened.
fn finish_delete(
    st: &mut State,
    entries: Vec<TrashEntry>,
    errors: Vec<(u16, String)>,
) {
    if !entries.is_empty() {
        st.installed.last_undo = Some(Undo::Delete(entries.iter().map(|e| e.dir.clone()).collect()));
        st.installed.undo_fresh = true;
    }
    for entry in &entries {
        st.installed.selected.remove(&entry.manifest.slot);
        crate::screens::settings::product::removed(st, entry.manifest.meta.as_ref());
    }
    // Slots whose files were held open can wait for the game to close instead.
    let locked: Vec<u16> = errors
        .iter()
        .filter(|(_, error)| deadlock_core::error::mentions_in_use(error))
        .map(|(slot, _)| *slot)
        .collect();
    if !locked.is_empty() && !st.demo {
        waiting::offer(st, deadlock_core::pending::PendingKind::Delete, locked, true);
    }
    let n = entries.len();
    st.status = if errors.is_empty() {
        format!("Moved {n} mod{} to the trash.", if n == 1 { "" } else { "s" })
    } else {
        // The count is the title; each slot's reason follows as the detail, one per slot.
        format!(
            "Moved {n} to the trash; {} failed. Slot {}",
            errors.len(),
            errors
                .iter()
                .map(|(slot, error)| format!("{slot:02}: {error}"))
                .collect::<Vec<_>>()
                .join("; slot ")
        )
    };
    rescan(st);
}

/// A change that can be put back shows its result as a toast with Undo, instead of the plain
/// status toast. `notify::poll` calls this after every page's poll, so a change marked late in
/// a frame still gets one toast (issue #4): the handler's status line with Undo, or the toast
/// it pushed itself with Undo added.
pub fn offer_undo(st: &mut State) -> bool {
    if !std::mem::take(&mut st.installed.undo_fresh) {
        return false;
    }
    let Some(undo) = st.installed.last_undo.clone() else { return false };
    let line = std::mem::take(&mut st.status);
    if line.trim().is_empty() {
        let again = undo.clone();
        if st.notices.undo_on_last_push(move |st: &mut State| apply_undo(st, again)) {
            return true;
        }
        let notice = crate::notify::Notice::success("Done").undo(move |st: &mut State| apply_undo(st, undo));
        crate::notify::push(st, notice);
        return true;
    }
    let notice = crate::notify::from_status::<State>(&line).undo(move |st: &mut State| apply_undo(st, undo));
    crate::notify::push(st, notice);
    true
}

pub fn apply_undo(st: &mut State, undo: Undo) {
    // An Undo renames or restores files in the addon folder like the change it reverses.
    // Restoring from the trash and turning mods back on only write names the game has not
    // opened; anything else waits for the game to close.
    let held = match &undo {
        Undo::Delete(_) => false,
        Undo::Toggle(results) => results.iter().any(|r| !r.to.ends_with(deadlock_core::addons::DISABLED_SUFFIX)),
        _ => true,
    };
    if held && waiting::refuse_held(st, waiting::HELD_UNDO) {
        return;
    }
    if crate::screens::settings::watch::refuse_while_running(st) {
        return;
    }
    let Some(game_root) = writable_game(st) else {
        return;
    };
    let library = library_file();
    let result: Result<String, String> = match undo {
        Undo::Delete(dirs) => {
            let mut back = 0;
            let mut errors = Vec::new();
            for dir in dirs {
                match trash::restore(&dir, true) {
                    Ok(report) => {
                        back += 1;
                        if let Some(meta) = report.meta {
                            let _ = import::record_meta(&library, meta);
                        }
                    }
                    Err(error) => errors.push(error.to_string()),
                }
            }
            if errors.is_empty() {
                Ok(format!("Put back {back} mod{}.", if back == 1 { "" } else { "s" }))
            } else {
                Err(format!("Put back {back}; {}", errors.join("; ")))
            }
        }
        Undo::Toggle(results) => deadlock_core::addons::revert_toggles(&game_root, &results, true)
            .map(|done| format!("Switched {} back.", done.len()))
            .map_err(|error| error.to_string()),
        Undo::Reorder(plan) => {
            let reverse = load_order::reverse_plan(&plan);
            load_order::apply_reorder(&reverse, true)
                .map(|report| {
                    let mut lib = import::read_library(&library).unwrap_or_default();
                    load_order::remap_library(&mut lib, &report.moves);
                    let _ = import::write_library(&library, &lib);
                    "Load order put back.".to_string()
                })
                .map_err(|error| error.to_string())
        }
        Undo::Unmerge(merged) => {
            tools::unmerge(st, &merged);
            return;
        }
        Undo::FontsInstalled(slot) => {
            let backups = crate::data::data_dir().join("backups");
            deadlock_core::fonts::remove_fonts(&game_root, slot, &backups, true)
                .map(|report| {
                    format!(
                        "Took {} font{} out again.",
                        report.removed.len(),
                        if report.removed.len() == 1 { "" } else { "s" }
                    )
                })
                .map_err(|error| error.to_string())
        }
        Undo::FontsRemoved(slot) => {
            let backups = crate::data::data_dir().join("backups");
            let file = st
                .addons
                .addons
                .iter()
                .find(|addon| addon.slot == slot)
                .map(|addon| addon.path(&addons_folder(st)));
            match file {
                Some(vpk) => deadlock_core::fonts::install_fonts(
                    &game_root, &vpk, slot, &backups, true,
                )
                .map(|report| {
                    format!(
                        "Put {} font{} back.",
                        report.installed.len(),
                        if report.installed.len() == 1 { "" } else { "s" }
                    )
                })
                .map_err(|error| error.to_string()),
                None => Err(format!("Slot {} is gone, so its fonts cannot come back.", deadlock_core::addons::slot_label(slot))),
            }
        }
        Undo::Update {
            slot,
            backups,
            meta,
        } => trash::undo_update(&game_root, &trash_dir(), slot, &backups, true)
            .map(|_| {
                if let Some(meta) = meta {
                    let _ = import::record_meta(&library, meta);
                }
                format!("Slot {} is back to the version before the update.", deadlock_core::addons::slot_label(slot))
            })
            .map_err(|error| error.to_string()),
    };
    st.status = match result {
        Ok(message) | Err(message) => message,
    };
    rescan(st);
}

fn undo_label(undo: &Undo) -> String {
    match undo {
        Undo::Delete(dirs) if dirs.len() == 1 => "Undo delete".to_string(),
        Undo::Delete(dirs) => format!("Undo delete of {}", dirs.len()),
        Undo::Toggle(_) => "Undo switch".to_string(),
        Undo::Reorder(_) => "Undo load order".to_string(),
        Undo::Update { .. } => "Undo update".to_string(),
        Undo::Unmerge(_) => "Undo merge".to_string(),
        Undo::FontsInstalled(_) => "Undo the fonts".to_string(),
        Undo::FontsRemoved(_) => "Put the fonts back".to_string(),
    }
}

// --- load order --------------------------------------------------------------------------

/// The slots of every mod that is on (or off), in load order.
fn group_slots(s: &State, enabled: bool) -> Vec<u16> {
    let mut slots: Vec<u16> = s
        .addons
        .addons
        .iter()
        .filter(|addon| addon.enabled == enabled)
        .map(|addon| addon.slot)
        .collect();
    slots.sort_unstable();
    slots
}

/// Plan the renames that give `group` the order `wanted`, then confirm. The demo plans
/// from the scan; a real folder is read again so the plan sees every file of each slot.
pub(super) fn ask_reorder(st: &mut State, group: &[u16], wanted: &[u16]) {
    if let Some(plan) = plan_order(st, group, wanted) {
        ask(st, Confirm::Reorder(plan));
    }
}

/// Plan and apply an order the player already confirmed (the load order dialog's Apply): the
/// same plan and write as [`ask_reorder`], without a second confirm.
pub(super) fn apply_order(st: &mut State, group: &[u16], wanted: &[u16]) {
    if let Some(plan) = plan_order(st, group, wanted) {
        reorder(st, plan);
    }
}

/// The renames that give `group` the order `wanted`, or `None` with the reason in the status
/// line (or nothing to do).
fn plan_order(st: &mut State, group: &[u16], wanted: &[u16]) -> Option<ReorderPlan> {
    plan_moves(st, load_order::moves_for_order(group, wanted))
}

/// Apply slot moves through the same plan, renames, library remap and Undo as a drag. The
/// requirement order fix uses it.
pub(super) fn apply_moves(st: &mut State, moves: Vec<load_order::SlotMove>) {
    if st.demo {
        st.status = "Demo library: nothing was changed.".to_string();
        return;
    }
    if let Some(plan) = plan_moves(st, moves) {
        reorder(st, plan);
    }
}

/// The renames for `moves`, or `None` with the reason in the status line (or nothing to do).
fn plan_moves(st: &mut State, moves: Vec<load_order::SlotMove>) -> Option<ReorderPlan> {
    if moves.is_empty() {
        return None;
    }
    let dir = addons_folder(st);
    let files = if st.demo {
        st.addons
            .addons
            .iter()
            .map(|addon| {
                let mut names = vec![addon.file.clone()];
                names.extend(addon.chunk_files.iter().cloned());
                (addon.slot, names)
            })
            .collect()
    } else {
        match load_order::read_slot_files(&dir) {
            Ok(files) => files,
            Err(error) => {
                st.status = error.to_string();
                return None;
            }
        }
    };
    match load_order::plan_reorder(&dir, &files, &moves, &load_order::new_token()) {
        Ok(plan) => Some(plan),
        Err(error) => {
            st.status = error.to_string();
            None
        }
    }
}

/// Apply a reorder plan (`deadlock_core::load_order::apply_reorder`) and move the library
/// entries with their slots.
fn reorder(st: &mut State, plan: ReorderPlan) {
    if crate::screens::installed::waiting::refuse_held(st, crate::screens::installed::waiting::HELD_ORDER) {
        return;
    }
    if crate::screens::settings::watch::refuse_while_running(st) {
        return;
    }
    if writable_game(st).is_none() {
        return;
    }
    match load_order::apply_reorder(&plan, true) {
        Ok(report) => {
            let path = library_file();
            let mut library = import::read_library(&path).unwrap_or_default();
            load_order::remap_library(&mut library, &report.moves);
            let _ = import::write_library(&path, &library);
            let n = report.moves.len();
            st.status = format!("Load order changed for {n} mod{}.", if n == 1 { "" } else { "s" });
            st.installed.selected.clear();
            st.installed.updates.failed.clear();
            st.installed.last_undo = Some(Undo::Reorder(plan));
            st.installed.undo_fresh = true;
        }
        Err(error) => st.status = error.to_string(),
    }
    rescan(st);
}

// --- updates ---------------------------------------------------------------------------

/// The newer GameBanana file for a slot, when the last check found one. One call builds an
/// [`index::Index`]; a loop over mods builds one and calls [`update_for_in`].
pub fn update_for(s: &State, addon: &AddonRow) -> Option<RemoteFile> {
    update_for_in(s, &index::Index::new(s), addon)
}

/// [`update_for`] with the lookups an index has made, the answer kept in it.
pub(crate) fn update_for_in(s: &State, idx: &index::Index, addon: &AddonRow) -> Option<RemoteFile> {
    idx.update(addon.slot, || update_from(s, addon, |a| idx.meta(s, a), |id| idx.variant_slots(s, id), |a| idx.extra(s, a)))
}

/// The answer as it was worked out before the index, kept for tests to hold the index to.
#[cfg(test)]
pub(crate) fn update_for_linear(s: &State, addon: &AddonRow) -> Option<RemoteFile> {
    update_from(s, addon, |a| meta_for(s, a), |id| variant_slots(s, id), |a| notes::extra(s, a))
}

fn update_from<'a>(
    s: &'a State,
    addon: &AddonRow,
    meta_of: impl Fn(&AddonRow) -> Option<&'a ModMeta>,
    slots_of: impl Fn(u64) -> Vec<&'a AddonRow>,
    extra_of: impl Fn(&AddonRow) -> deadlock_core::mod_extras::ModExtra,
) -> Option<RemoteFile> {
    let meta = meta_of(addon)?;
    let id = meta.gamebanana_id?;
    if crate::screens::browse::update_ignored(s, id) {
        return None;
    }
    let updates = &s.installed.updates;
    let remote = updates.cache.mods.get(&id)?;
    let file = match slots_of(id).as_slice() {
        // Several files of this mod: each is matched to its own successor.
        siblings if siblings.len() > 1 => {
            let installed: Vec<update_match::Installed> = siblings
                .iter()
                .map(|other| {
                    let recorded = meta_of(other).map(|m| m.recorded_at.clone()).unwrap_or_default();
                    let base = mod_updates::baseline_for_repaired(&updates.journal, &updates.aliases, id, other.size_bytes, None, &recorded);
                    update_match::Installed {
                        slot: other.slot,
                        file_id: base.file_id,
                        installed_at: base.installed_at,
                    }
                })
                .collect();
            let match_remaining = crate::screens::settings::options::match_update_files();
            update_match::pair(&installed, remote, match_remaining).remove(&addon.slot)?
        }
        _ => {
            let baseline =
                mod_updates::baseline_for_repaired(&updates.journal, &updates.aliases, id, addon.size_bytes, None, &meta.recorded_at);
            match mod_updates::compare(baseline, remote) {
                UpdateState::Available(file) => file,
                _ => return None,
            }
        }
    };
    let ignored = extra_of(addon).ignored_update;
    match ignored {
        Some(ignored) if ignored == 0 || ignored == file.file_id => None,
        _ => Some(file),
    }
}

/// The slots on disk that hold GameBanana mod `id`.
fn variant_slots<'a>(s: &'a State, id: u64) -> Vec<&'a AddonRow> {
    s.addons
        .addons
        .iter()
        .filter(|addon| meta_for(s, addon).and_then(|meta| meta.gamebanana_id) == Some(id))
        .collect()
}

/// Slots with an update, in load order, not already queued or running.
/// The notes and lists store (`mod_extras`), for the launch's random lists.
/// When a slot's file was installed: the newest journal entry for the slot at this size, else
/// the library entry's date, in the chosen date format.
pub fn install_date(s: &State, addon: &AddonRow) -> Option<String> {
    install_date_meta(s, addon, meta_for(s, addon))
}

pub(super) fn install_date_in(s: &State, idx: &index::Index, addon: &AddonRow) -> Option<String> {
    install_date_meta(s, addon, idx.meta(s, addon))
}

fn install_date_meta(s: &State, addon: &AddonRow, meta: Option<&ModMeta>) -> Option<String> {
    // C16: slot and size, then size alone for a moved mod; a repaired file maps back first.
    let (bytes, _) = deadlock_core::compat_repair::original_of(&s.installed.updates.aliases, addon.size_bytes, None);
    let journal = deadlock_core::library_facts::install_date(&s.installed.updates.journal, addon.slot, bytes);
    let stamp = journal.or_else(|| meta.map(|meta| meta.recorded_at.clone()))?;
    short_date(&stamp)
}

/// The date of an RFC 3339 stamp in the chosen format (Settings > General > Dates).
pub fn short_date(stamp: &str) -> Option<String> {
    crate::prefs::show_stamp_date(stamp)
}

/// The picture a slot shows (its own image, else its GameBanana preview), for other pages:
/// the Locker draws the same picture on its rows.
pub fn preview_key_for_slot(s: &State, slot: u16) -> Option<String> {
    let addon = s.addons.addons.iter().find(|a| a.slot == slot)?;
    notes::preview_key(s, addon)
}

/// The library extras key of a slot, for scenes and other pages.
pub fn extras_key(s: &State, addon: &AddonRow) -> deadlock_core::mod_extras::SlotKey {
    notes::key_with_id(s, addon)
}

/// Open Installed's name and picture editor for a slot, from another page.
pub fn open_editor(st: &mut State, slot: u16) {
    notes::open_edit(st, slot);
}

/// GameBanana files this mod under Maps (its root or leaf category), from the library extras.
pub fn in_maps_category(s: &State, addon: &AddonRow) -> bool {
    let extra = notes::extra(s, addon);
    maps_category(extra.root_category.as_deref(), extra.category.as_deref())
}

pub fn maps_category(root: Option<&str>, leaf: Option<&str>) -> bool {
    [root, leaf]
        .into_iter()
        .flatten()
        .any(|name| matches!(name.trim().to_ascii_lowercase().as_str(), "maps" | "map"))
}

pub fn extras_path() -> PathBuf {
    notes::extras_file()
}

/// How many installed mods have an update waiting, for the status bar and Browse's strip.
pub fn pending_update_count(s: &State) -> usize {
    available_updates(s).len()
}

fn available_updates(s: &State) -> Vec<u16> {
    available_updates_in(s, &index::Index::new(s))
}

fn available_updates_in(s: &State, idx: &index::Index) -> Vec<u16> {
    let updates = &s.installed.updates;
    s.addons
        .addons
        .iter()
        .filter(|addon| update_for_in(s, idx, addon).is_some())
        .map(|addon| addon.slot)
        .filter(|slot| updates.running != Some(*slot) && !updates.queue.contains(slot))
        .collect()
}


/// GameBanana ids of the slots on disk that have a library entry with one.
fn gamebanana_ids(s: &State) -> Vec<u64> {
    let mut ids: Vec<u64> = s
        .addons
        .addons
        .iter()
        .filter_map(|addon| meta_for(s, addon).and_then(|meta| meta.gamebanana_id))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Read the cache once; check GameBanana when it is six hours old, a mod is new to it, or
/// `force` (the menu's "Check for updates"). Never in the demo or a headless run.
pub(crate) fn check_updates(st: &mut State, force: bool) {
    if st.demo || rune::is_headless() || !st.addons.scanned {
        return;
    }
    let data = crate::data::data_dir();
    let workspace = crate::data::workspace_dir();
    if !st.installed.updates.loaded {
        st.installed.updates.cache = mod_updates::read_cache(&mod_updates::cache_path(&data));
        st.installed.updates.journal =
            deadlock_core::install::read_journal(&workspace).unwrap_or_default();
        st.installed.updates.aliases = repair::aliases();
        st.installed.updates.loaded = true;
    }
    let ids = gamebanana_ids(st);
    let updates = &mut st.installed.updates;
    if updates.check.is_running() || ids.is_empty() {
        return;
    }
    if !force && updates.checked.as_ref() == Some(&ids) {
        return;
    }
    let now = deadlock_core::gamebanana::now_unix();
    if !force && !mod_updates::is_due(&updates.cache, &ids, now) {
        updates.checked = Some(ids);
        return;
    }
    updates.checked = Some(ids.clone());
    let previous = updates.cache.clone();
    if force {
        st.status = "Checking for mod updates.".to_string();
    }
    st.installed.updates.check.start(st.wake.clone(), move || {
        let cache = mod_updates::check_all(&previous, &ids, now, mod_updates::fetch_remote_mod);
        let _ = mod_updates::write_cache(&mod_updates::cache_path(&data), &cache);
        let journal = deadlock_core::install::read_journal(&workspace).unwrap_or_default();
        Ok((cache, journal))
    });
}

/// Queue slots for update and start the first. Each one is a button press or the Update all
/// confirm.
pub(super) fn queue_updates(st: &mut State, slots: Vec<u16>) {
    if crate::screens::installed::waiting::refuse_held(st, crate::screens::installed::waiting::HELD_UPDATE) {
        return;
    }
    if crate::screens::settings::watch::refuse_while_running(st) {
        return;
    }
    if writable_game(st).is_none() {
        return;
    }
    for slot in slots {
        let updates = &mut st.installed.updates;
        if updates.running != Some(slot) && !updates.queue.contains(&slot) {
            updates.failed.remove(&slot);
            updates.queue.push(slot);
        }
    }
    start_next_update(st);
}

/// Install anyway on an update that brings a skeleton or gameplay data the installed file did
/// not have: the same update again, allowed this once.
pub fn retry_update_allowed(st: &mut State, slot: u16, target: Option<String>) {
    if let Some(target) = target {
        st.installed.updates.targets.insert(slot, target);
    }
    st.installed.updates.allow_once.insert(slot);
    queue_updates(st, vec![slot]);
}

/// Reinstall (A4, Deadlock Mod Manager's Reinstall): the same file again into the same slot,
/// through the update queue's install path (`plan_install` with the slot and force, the old
/// files backed up, landing on or off as the slot was). The file comes from the install journal
/// entry for this slot and size; without one, the mod's newest file.
pub fn reinstall(st: &mut State, slot: u16) {
    st.installed.menu = None;
    if st.demo {
        st.status = tr("Demo library: nothing was changed.").to_string();
        return;
    }
    let Some(addon) = st.addons.addons.iter().find(|a| a.slot == slot).cloned() else { return };
    let Some(id) = meta_for(st, &addon).and_then(|meta| meta.gamebanana_id) else {
        crate::notify::push(
            st,
            crate::notify::Notice::warning(tr("This mod cannot be reinstalled"))
                .detail(tr("Link it with Check this mod first.")),
        );
        return;
    };
    let journal = deadlock_core::install::read_journal(&crate::data::workspace_dir()).unwrap_or_default();
    let target = journal
        .iter()
        .rev()
        .find(|entry| entry.slot == slot && entry.vpk_bytes == addon.size_bytes)
        .and_then(|entry| entry.download_url.clone())
        .unwrap_or_else(|| id.to_string());
    st.installed.updates.targets.insert(slot, target);
    st.installed.updates.reinstall.insert(slot);
    queue_updates(st, vec![slot]);
}

/// Delete and reinstall (DMM's nuke): the slot's files go to the trash, then the same file
/// installs fresh into the empty slot. A failure puts the old files back; Undo too.
pub fn nuke_and_reinstall(st: &mut State, slot: u16) {
    if st.demo {
        st.installed.menu = None;
        st.status = tr("Demo library: nothing was changed.").to_string();
        return;
    }
    st.installed.updates.nuke.insert(slot);
    reinstall(st, slot);
    if !st.installed.updates.queue.contains(&slot) && st.installed.updates.running != Some(slot) {
        st.installed.updates.nuke.remove(&slot);
    }
}

/// Take one slot out of the update queue, or stop it while it downloads (A5). Once its files
/// are being written the update finishes: the install step itself is not cut in half.
pub fn cancel_update(st: &mut State, slot: u16) {
    let updates = &mut st.installed.updates;
    updates.queue.retain(|&queued| queued != slot);
    updates.targets.remove(&slot);
    if updates.running != Some(slot) {
        updates.reinstall.remove(&slot);
        updates.nuke.remove(&slot);
    }
    if updates.running == Some(slot) {
        updates.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Cancel the whole queue: the running update and every waiting one.
pub fn cancel_updates(st: &mut State) {
    let updates = &mut st.installed.updates;
    let waiting = std::mem::take(&mut updates.queue);
    for slot in waiting {
        updates.targets.remove(&slot);
    }
    if updates.running.is_some() {
        updates.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The running update was asked to stop.
pub fn update_cancelling(s: &State) -> bool {
    s.installed.updates.running.is_some() && s.installed.updates.cancel.load(std::sync::atomic::Ordering::Relaxed)
}

/// Run the next queued update on a worker: the install pipeline into the same slot, with the
/// old files backed up (`plan_install` with the slot and force, then `apply_install_with`),
/// landing on or off as the slot was. The library entry keeps its name and preview.
fn start_next_update(st: &mut State) {
    if st.installed.updates.job.is_running() || st.installed.updates.queue.is_empty() {
        return;
    }
    // The game started while updates were queued: stop before the next file is touched.
    if waiting::refuse_held(st, waiting::HELD_UPDATE) {
        st.installed.updates.queue.clear();
        return;
    }
    let slot = st.installed.updates.queue.remove(0);
    let Some(addon) = st.addons.addons.iter().find(|addon| addon.slot == slot) else {
        return start_next_update(st);
    };
    let enabled = addon.enabled;
    let meta = meta_for(st, addon).cloned();
    let Some(id) = meta.as_ref().and_then(|meta| meta.gamebanana_id) else {
        return start_next_update(st);
    };
    let Some(game_root) = st.game_root.clone() else {
        st.installed.updates.queue.clear();
        return;
    };
    let name = meta.as_ref().map(|m| m.name.clone()).unwrap_or_else(|| format!("slot {}", deadlock_core::addons::slot_label(slot)));
    // A Replace from Browse names its archive; a matched variant its own file; else the newest.
    let target = match st.installed.updates.targets.remove(&slot) {
        Some(target) => target,
        None if variant_slots(st, id).len() > 1 => {
            // One file of several: only its matched successor, never the mod's newest file.
            match st.addons.addons.iter().find(|a| a.slot == slot).and_then(|a| update_for(st, a)) {
                Some(file) => format!("https://gamebanana.com/dl/{}", file.file_id),
                None => return start_next_update(st),
            }
        }
        None => id.to_string(),
    };
    let workspace = crate::data::workspace_dir();
    let library = library_file();
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    st.installed.updates.cancel = cancel.clone();
    st.installed.updates.running = Some(slot);
    st.installed.updates.running_target = Some(target.clone());
    let allow_risky_once = st.installed.updates.allow_once.remove(&slot);
    let nuke = st.installed.updates.nuke.remove(&slot);
    let trash_root = trash_dir();
    st.status = format!("Updating {name}.");
    st.installed.updates.job.start(st.wake.clone(), move || {
        use deadlock_core::install::{
            ApplyOptions, InstallRequest, PlanOptions, apply_install_with, plan_install, read_journal,
            store_plan,
        };
        let fail = |error: deadlock_core::Error| format!("{slot:02}: {error}");
        // Delete and reinstall: the slot's files go to the trash first (the existing delete,
        // `trash::trash_slot` with approve); any failure below puts them back.
        let nuked = if nuke {
            Some(trash::trash_slot(&game_root, &trash_root, slot, meta.clone(), true).map_err(fail)?)
        } else {
            None
        };
        let put_back = |error: String| -> String {
            match &nuked {
                Some(entry) => match trash::restore(&entry.dir, true) {
                    Ok(_) => format!("{error} The old files are back."),
                    Err(again) => format!("{error} The old files are in Sigil's trash ({again})."),
                },
                None => error,
            }
        };
        let run = || -> Result<deadlock_core::install::InstallRecord, String> {
            let request = InstallRequest::new(target, workspace.clone())
                .map_err(fail)?
                .with_slot(Some(slot))
                .with_force(true);
            let plan = plan_install(
                &request,
                &PlanOptions {
                    game_root: Some(game_root.clone()),
                    cancel: Some(cancel.clone()),
                    allow_risky_once,
                    ..Default::default()
                },
            )
            .map_err(fail)?;
            if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                return Err(format!("{}: cancelled. Nothing was written.", deadlock_core::addons::slot_label(slot)));
            }
            if plan.slot != slot {
                return Err(format!("{slot:02}: the plan picked slot {:02}. Nothing was written.", plan.slot));
            }
            store_plan(&plan).map_err(fail)?;
            apply_install_with(&plan, true, ApplyOptions { land_disabled: !enabled }).map_err(fail)
        };
        let record = run().map_err(put_back)?;
        // The Undo of a delete-and-reinstall puts the trashed files back over the new ones.
        let backups = match &nuked {
            Some(entry) => entry.manifest.files.iter().map(|name| entry.dir.join(name)).collect(),
            None => record.backups.clone(),
        };
        let bytes = std::fs::metadata(&record.target).map(|m| m.len()).unwrap_or(0);
        if let Some(old) = meta.clone() {
            let _ = import::record_meta(
                &library,
                ModMeta {
                    slot,
                    size_bytes: bytes,
                    recorded_at: String::new(),
                    ..old
                },
            );
        }
        Ok(UpdateDone {
            slot,
            name,
            backups,
            old_meta: meta,
            journal: read_journal(&workspace).unwrap_or_default(),
        })
    });
}

/// Results of the update check and the update queue, every frame the app polls.
fn poll_changes(st: &mut State) -> bool {
    let mut changed = false;
    if let Some(result) = st.installed.trash_job.try_take() {
        if let Ok((entries, errors)) = result {
            finish_delete(st, entries, errors);
        } else if let Err(error) = result {
            st.status = format!("The delete failed: {error}");
        }
        changed = true;
    }
    if st.addons.scanned && !st.installed.selected.is_empty() {
        let on_disk: BTreeSet<u16> = st.addons.addons.iter().map(|addon| addon.slot).collect();
        let before = st.installed.selected.len();
        st.installed.selected.retain(|slot| on_disk.contains(slot));
        changed |= before != st.installed.selected.len();
    }
    if st.screen == Screen::Installed {
        check_updates(st, false);
    }
    changed |= poll_changelog(st);
    if let Some(result) = st.installed.updates.check.try_take() {
        if let Ok((cache, journal)) = result {
            let n = cache.errors.len();
            st.installed.updates.cache = cache;
            st.installed.updates.journal = journal;
            st.installed.updates.aliases = repair::aliases();
            if n > 0 && st.screen == Screen::Installed {
                st.status = format!("{n} mod{} could not be checked for updates.", if n == 1 { "" } else { "s" });
            }
        }
        changed = true;
    }
    if let Some(result) = st.installed.updates.job.try_take() {
        let slot = st.installed.updates.running.take();
        match result {
            Ok(done) => {
                st.status = if st.installed.updates.reinstall.remove(&done.slot) {
                    fill(tr("Reinstalled {}. The old file is backed up."), &[&done.name])
                } else {
                    format!("Updated {}. The old file is backed up.", done.name)
                };
                st.installed.updates.journal = done.journal;
                crate::screens::settings::product::action(st, done.old_meta.as_ref().and_then(|m| m.gamebanana_id), deadlock_core::product_data::ModAction::Updated);
                repair::after_update(st, done.slot);
                st.installed.last_undo = Some(Undo::Update {
                    slot: done.slot,
                    backups: done.backups,
                    meta: done.old_meta,
                });
                st.installed.undo_fresh = true;
            }
            Err(_) if st.installed.updates.cancel.load(std::sync::atomic::Ordering::Relaxed) => {
                crate::notify::push(
                    st,
                    crate::notify::Notice::info(tr("Update cancelled")),
                );
            }
            Err(error) => {
                let target = st.installed.updates.running_target.take();
                let asked = slot.is_some_and(|slot| {
                    let name = st
                        .addons
                        .addons
                        .iter()
                        .find(|addon| addon.slot == slot)
                        .and_then(|addon| meta_for(st, addon))
                        .map(|meta| meta.name.clone())
                        .unwrap_or_else(|| format!("slot {}", deadlock_core::addons::slot_label(slot)));
                    crate::screens::install_ask::offer(st, &name, &error, crate::screens::install_ask::Retry::Update { slot, target })
                });
                if !asked {
                    if let Some(slot) = slot {
                        st.installed.updates.failed.insert(slot, error.clone());
                    }
                    st.status = format!("Update failed: {error}");
                }
            }
        }
        if let Some(slot) = slot {
            st.installed.updates.reinstall.remove(&slot);
        }
        rescan(st);
        start_next_update(st);
        changed = true;
    }
    changed
}

/// Changelogs for the mods in the open update confirm: read once each, three entries a mod.
fn poll_changelog(st: &mut State) -> bool {
    let mut changed = false;
    if let Some(Ok(found)) = st.installed.updates.changelog_job.try_take() {
        for (id, log) in found {
            st.installed.updates.changelog.insert(id, log);
        }
        changed = true;
    }
    let Some(Confirm::UpdateAll(slots)) = st.installed.confirm.as_ref() else {
        return changed;
    };
    if st.demo || rune::is_headless() || st.prefs.offline || st.installed.updates.changelog_job.is_running() {
        return changed;
    }
    let mut ids: Vec<u64> = slots
        .iter()
        .filter_map(|slot| st.addons.addons.iter().find(|a| a.slot == *slot))
        .filter_map(|addon| meta_for(st, addon).and_then(|meta| meta.gamebanana_id))
        .filter(|id| !st.installed.updates.changelog.contains_key(id))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids.truncate(6);
    if ids.is_empty() {
        return changed;
    }
    for id in &ids {
        st.installed.updates.changelog.insert(*id, Ok(Vec::new()));
    }
    st.installed.updates.changelog_job.start(st.wake.clone(), move || {
        Ok(ids
            .into_iter()
            .map(|id| {
                let log = deadlock_core::gamebanana::fetch_updates(deadlock_core::gamebanana::BrowseSection::Mods, id, 3)
                    .map(|page| page.items)
                    .map_err(|e| e.to_string());
                (id, log)
            })
            .collect())
    });
    changed
}

/// The newest changelog entry of a mod, as two short lines for the update confirm.
fn changelog_lines(s: &State, u: &Ui, slot: u16) -> Option<El> {
    let id = s.addons.addons.iter().find(|a| a.slot == slot).and_then(|a| meta_for(s, a)).and_then(|m| m.gamebanana_id)?;
    let entry = s.installed.updates.changelog.get(&id)?.as_ref().ok()?.first()?;
    let mut head = entry.title.clone();
    if let Some(version) = entry.version.as_ref().filter(|v| !v.is_empty()) {
        head = format!("{head}  ·  {version}");
    }
    let mut c = col().w_full().pl(32.0).gap(2.0).child(text(head).font(SMALL).color(u.prose).truncate());
    let lines: Vec<String> = if entry.changes.is_empty() {
        entry.text.lines().map(str::trim).filter(|l| !l.is_empty()).take(2).map(str::to_string).collect()
    } else {
        entry.changes.iter().take(3).map(|(label, line)| if label.is_empty() { line.clone() } else { format!("{label}: {line}") }).collect()
    };
    for line in lines {
        c = c.child(text(line).font(SMALL).color(u.faint).truncate());
    }
    Some(c)
}

// --- trash -------------------------------------------------------------------------------

fn open_trash(st: &mut State) {
    if !st.demo {
        st.installed.trash.entries = trash::list_trash(&trash_dir());
    }
    st.installed.trash.confirm_empty = false;
    st.installed.trash.open = true;
}

fn trash_dialog(s: &State, u: &Ui) -> El {
    let entries = &s.installed.trash.entries;
    let close = |st: &mut State| {
        st.installed.trash.open = false;
        st.installed.trash.confirm_empty = false;
    };
    let mut list = col().w_full();
    if entries.is_empty() {
        list = list.child(text("Nothing in the trash.").font(BODY).color(u.faint));
    }
    for entry in entries.iter().take(8) {
        let manifest = &entry.manifest;
        let name = if manifest.loose {
            tr("Leftover files").to_string()
        } else {
            manifest
                .meta
                .as_ref()
                .map(|meta| meta.name.clone())
                .filter(|name| !name.trim().is_empty())
                .unwrap_or_else(|| format!("pak{:02}_dir.vpk", manifest.slot))
        };
        let detail = if manifest.loose {
            format!(
                "{}  ·  {}",
                crate::model::format_size(manifest.bytes),
                crate::prefs::show_stamp_date(&manifest.trashed_at).unwrap_or_default()
            )
        } else {
            format!(
                "Slot {:02}  ·  {}  ·  {}",
                manifest.slot,
                crate::model::format_size(manifest.bytes),
                crate::prefs::show_stamp_date(&manifest.trashed_at).unwrap_or_default()
            )
        };
        let dir = entry.dir.clone();
        list = list.child(
            row()
                .key(format!("installed-trash-{}", entry.id))
                .w_full()
                .h(52.0)
                .gap(12.0)
                .center_y()
                .border_sides([0.0, 0.0, 1.0, 0.0], u.hair)
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(text(name).font(BODY_MED).color(u.ink).truncate())
                        .child(text(detail).font(SMALL).color(u.faint).truncate()),
                )
                .child(
                    u.action("Restore", ActionKind::Secondary)
                        .key(format!("installed-restore-{}", entry.id))
                        .cursor(rune::Cursor::Pointer)
                        .on_press(move |st: &mut State| {
                            apply_undo(st, Undo::Delete(vec![dir.clone()]));
                            if !st.demo {
                                st.installed.trash.entries = trash::list_trash(&trash_dir());
                            }
                        }),
                ),
        );
    }
    if entries.len() > 8 {
        list = list.child(
            text(format!("and {} more", entries.len() - 8))
                .font(SMALL)
                .color(u.faint)
                .pt(8.0),
        );
    }
    let bytes: u64 = entries.iter().map(|e| e.manifest.bytes).sum();
    let confirm_empty = s.installed.trash.confirm_empty;
    let mut footer = row().w_full().gap(8.0).center_y();
    if !entries.is_empty() {
        footer = footer.child(
            u.action(
                if confirm_empty { "Delete for good" } else { "Empty trash" },
                ActionKind::Danger,
            )
            .key("installed-empty-trash")
            .cursor(rune::Cursor::Pointer)
            .on_press(move |st: &mut State| {
                if !st.installed.trash.confirm_empty {
                    st.installed.trash.confirm_empty = true;
                    return;
                }
                st.installed.trash.confirm_empty = false;
                if st.demo {
                    st.status = "Demo library: nothing was changed.".to_string();
                    return;
                }
                match trash::empty_trash(&trash_dir(), true) {
                    Ok(report) => {
                        st.status = format!(
                            "Deleted {} mod{} for good, {}.",
                            report.entries,
                            if report.entries == 1 { "" } else { "s" },
                            crate::model::format_size(report.bytes)
                        );
                        // A delete in the trash can no longer be undone.
                        if matches!(st.installed.last_undo, Some(Undo::Delete(_))) {
                            st.installed.last_undo = None;
                        }
                    }
                    Err(error) => st.status = error.to_string(),
                }
                st.installed.trash.entries = trash::list_trash(&trash_dir());
            }),
        );
        if confirm_empty {
            footer = footer.child(
                text(format!("{} can't be restored after this.", crate::model::format_size(bytes)))
                    .font(SMALL)
                    .color(u.muted),
            );
        }
    }
    footer = footer.child(spacer()).child(
        u.action("Done", ActionKind::Ghost)
            .key("installed-trash-done")
            .cursor(rune::Cursor::Pointer)
            .on_press(close),
    );
    u.dialog_shell()
        .key("installed-trash-dialog")
        .role("dialog")
        .label("Trash")
        .w(500.0)
        .padding(24.0)
        .gap(16.0)
        .modal(true, close)
        .child(text("Trash").font(H1).color(u.ink))
        .child(
            text("Deleted mods wait here. Restore puts one back in its slot.")
                .font(BODY)
                .color(u.muted)
                .wrap(),
        )
        .child(list)
        .child(footer)
}

// --- confirms ------------------------------------------------------------------------------

fn confirm_dialog(s: &State, u: &Ui, confirm: &Confirm) -> El {
    let close = |st: &mut State| st.installed.confirm = None;
    let name_of = |slot: u16| {
        s.addons
            .addons
            .iter()
            .find(|addon| addon.slot == slot)
            .map(|addon| display_name(s, addon))
            .unwrap_or_else(|| format!("Slot {}", deadlock_core::addons::slot_label(slot)))
    };
    let plural = |n: usize| if n == 1 { "" } else { "s" };
    let (key, title, body, list, label, kind): (&str, String, &str, El, String, ActionKind) =
        match confirm {
            Confirm::Delete(slots) => {
                let title = match slots.as_slice() {
                    [one] => format!("Delete {}?", name_of(*one)),
                    many => format!("Delete {} mods?", many.len()),
                };
                let mut list = col().w_full().gap(8.0);
                for &slot in slots.iter().take(6) {
                    let files = s
                        .addons
                        .addons
                        .iter()
                        .find(|addon| addon.slot == slot)
                        .map(|addon| {
                            let mut names = vec![addon.file.clone()];
                            names.extend(addon.chunk_files.iter().cloned());
                            names.join(", ")
                        })
                        .unwrap_or_default();
                    list = list.child(
                        row()
                            .w_full()
                            .gap(12.0)
                            .items_start()
                            .child(text(deadlock_core::addons::slot_label(slot)).font(MICRO).color(u.faint).w(28.0).pt(3.0))
                            .child(
                                col()
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .gap(2.0)
                                    .child(text(name_of(slot)).font(BODY).color(u.prose).truncate())
                                    .child(text(files).font(SMALL).color(u.faint).truncate()),
                            ),
                    );
                }
                if slots.len() > 6 {
                    list = list.child(text(format!("and {} more", slots.len() - 6)).font(SMALL).color(u.faint));
                }
                (
                    "installed-delete-dialog",
                    title,
                    "The files move to Sigil's trash. You can restore them until you empty it.",
                    list,
                    "Delete".to_string(),
                    ActionKind::Danger,
                )
            }
            Confirm::Reorder(plan) => {
                let mut list = col().w_full().gap(4.0);
                // In the new order: the mod that takes the lowest number first.
                let mut moves = plan.moves.clone();
                moves.sort_by_key(|m| m.to);
                for m in moves.iter().take(8) {
                    list = list.child(
                        row()
                            .w_full()
                            .h(28.0)
                            .gap(8.0)
                            .center_y()
                            .child(text(name_of(m.from)).font(BODY).color(u.prose).truncate().grow(1.0).min_w(0.0))
                            .child(text(deadlock_core::addons::slot_label(m.from)).font(MICRO).color(u.faint))
                            .child(icon(&ARROW_RIGHT, 12.0).color(u.faint).a11y_hidden())
                            .child(text(deadlock_core::addons::slot_label(m.to)).font(MICRO).color(u.ink)),
                    );
                }
                if plan.moves.len() > 8 {
                    list = list.child(text(format!("and {} more", plan.moves.len() - 8)).font(SMALL).color(u.faint));
                }
                (
                    "installed-reorder-dialog",
                    "Change the load order?".to_string(),
                    "Lower numbers load first and win when two mods change the same file.",
                    list,
                    "Apply".to_string(),
                    ActionKind::Primary,
                )
            }
            Confirm::UpdateAll(all) => {
                let slots = &scoped(s, all);
                let mut list = col().w_full().gap(4.0);
                // DMM's Only enabled / Only disabled.
                let mut scope_row = row().w_full().gap(6.0).pb(4.0);
                for (scope, words) in [
                    (UpdateScope::All, tr("All")),
                    (UpdateScope::Enabled, tr("Only enabled")),
                    (UpdateScope::Disabled, tr("Only disabled")),
                ] {
                    let on = s.installed.update_scope == scope;
                    scope_row = scope_row.child(
                        u.action(words, if on { ActionKind::Secondary } else { ActionKind::Ghost })
                            .key(format!("update-scope-{scope:?}"))
                            .cursor(rune::Cursor::Pointer)
                            .on_press(move |st: &mut State| st.installed.update_scope = scope),
                    );
                }
                list = list.child(scope_row);
                for &slot in slots.iter().take(6) {
                    list = list.child(
                        row()
                            .w_full()
                            .h(28.0)
                            .gap(12.0)
                            .center_y()
                            .child(text(deadlock_core::addons::slot_label(slot)).font(MICRO).color(u.faint).w(28.0))
                            .child(text(name_of(slot)).font(BODY).color(u.prose).truncate()),
                    );
                    // What changed, from the mod's GameBanana changelog.
                    if let Some(log) = changelog_lines(s, u, slot) {
                        list = list.child(log.pb(6.0));
                    }
                }
                if slots.len() > 6 {
                    list = list.child(text(format!("and {} more", slots.len() - 6)).font(SMALL).color(u.faint));
                }
                (
                    "installed-update-dialog",
                    format!("Update {} mod{}?", slots.len(), plural(slots.len())),
                    "Each one downloads again into its own slot. The old files are backed up first, and on or off stays as it is.",
                    list,
                    "Update".to_string(),
                    ActionKind::Primary,
                )
            }
        };
    let confirm = confirm.clone();
    let id = confirm.id();
    u.dialog_shell()
        .key(key)
        .role("dialog")
        .label(title.clone())
        .w(460.0)
        .padding(24.0)
        .gap(16.0)
        .modal(true, close)
        .child(text(title).font(H1).color(u.ink).wrap())
        .child(text(body).font(BODY).color(u.muted).wrap())
        .child(list)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(dont_ask_row(s, u))
                .child(spacer())
                .child(
                    u.action("Cancel", ActionKind::Ghost)
                        .cursor(rune::Cursor::Pointer)
                        .on_press(close),
                )
                .child(
                    u.action(&label, kind)
                        .key("installed-confirm")
                        .cursor(rune::Cursor::Pointer)
                        .on_press(move |st: &mut State| {
                            remember_dont_ask(st, id);
                            run_confirm(st, confirm.clone());
                        }),
                ),
        )
}

// --- scenes ---------------------------------------------------------------------------------

/// Three cards picked, one hovered.
pub fn scene_select(s: &mut State) {
    crate::app::scene_demo_installed(s);
    s.installed.selected = [2, 3, 9].into_iter().collect();
    s.installed.anchor = Some(9);
    s.installed.hovered = Some(4);
}

/// The delete confirm for two picked mods.
pub fn scene_delete(s: &mut State) {
    crate::app::scene_demo_installed(s);
    s.installed.selected = [3, 9].into_iter().collect();
    s.installed.confirm = Some(Confirm::Delete(vec![3, 9]));
}

/// "Load first" on slot 05: the reorder confirm.
pub fn scene_reorder(s: &mut State) {
    crate::app::scene_demo_installed(s);
    let group = group_slots(s, true);
    let wanted = load_order::move_to_index(&group, 5, 0);
    ask_reorder(s, &group, &wanted);
}

/// Two mods with an update on GameBanana, one updating.
pub fn scene_updates(s: &mut State) {
    crate::app::scene_demo_installed(s);
    stage_updates(s);
    s.installed.updates.running = Some(4);
}

/// The Update all confirm.
pub fn scene_update_all(s: &mut State) {
    crate::app::scene_demo_installed(s);
    stage_updates(s);
    let slots = available_updates(s);
    s.installed.confirm = Some(Confirm::UpdateAll(slots));
}

/// The card menu with update and load order items.
pub fn scene_card_menu(s: &mut State) {
    crate::app::scene_demo_installed(s);
    stage_updates(s);
    s.installed.menu = Some(Menu::Card(2));
    s.installed.hovered = Some(2);
}

/// The trash with two entries.
pub fn scene_trash(s: &mut State) {
    crate::app::scene_demo_installed(s);
    let addons = PathBuf::from("/Deadlock/game/citadel/addons");
    s.installed.trash.entries = [(6u16, "Viscous Goo Recolor", 7_340_032u64), (14, "", 1_204_224)]
        .into_iter()
        .map(|(slot, name, bytes)| TrashEntry {
            id: format!("20261117-101500-000-pak{slot:02}"),
            dir: PathBuf::from(format!("/trash/{slot}")),
            manifest: trash::TrashManifest {
                schema: trash::TRASH_SCHEMA,
                slot,
                addons_dir: addons.clone(),
                files: vec![format!("pak{slot:02}_dir.vpk")],
                bytes,
                trashed_at: "2026-11-17T10:15:00.000Z".to_string(),
                enabled: true,
                meta: (!name.is_empty()).then(|| ModMeta {
                    slot,
                    name: name.to_string(),
                    ..Default::default()
                }),
                loose: false,
            },
        })
        .collect();
    s.installed.trash.open = true;
}

/// Updates on GameBanana for slots 02, 04 and 07 of the demo library.
/// The update fixture, for scenes outside this page (Browse's quick stats strip).
pub fn stage_updates_for_scene(s: &mut State) {
    stage_updates(s);
}

fn stage_updates(s: &mut State) {
    let now = deadlock_core::gamebanana::now_unix();
    let mut cache = UpdateCache {
        checked_at: now,
        ..UpdateCache::default()
    };
    for meta in &mut s.installed.library.mods {
        let id = meta.gamebanana_id.unwrap_or(0);
        meta.recorded_at = "2026-10-01T00:00:00.000Z".to_string();
        let added = if [2, 4, 7].contains(&meta.slot) { now - 86_400 } else { 1_700_000_000 };
        cache.mods.insert(
            id,
            mod_updates::RemoteMod {
                files: vec![RemoteFile {
                    file_id: id * 10,
                    file_name: format!("mod-{id}.zip"),
                    added,
                    archived: false,
                }],
            },
        );
    }
    s.installed.updates.checked = Some(gamebanana_ids(s));
    s.installed.updates.cache = cache;
    s.installed.updates.loaded = true;
}

#[cfg(test)]
mod w4a_tests {
    use super::*;

    #[test]
    fn install_dates_read_in_the_chosen_format() {
        // The chosen date format; the default is day.month.year.
        assert_eq!(short_date("2026-11-17T21:04:11Z").as_deref(), Some("17.11.2026"));
        assert_eq!(short_date("2025-03-02T09:00:00Z").as_deref(), Some("02.03.2025"));
        assert_eq!(short_date(""), None);
        assert_eq!(short_date("2026-13-01"), None);
    }

    #[test]
    fn hero_sort_is_listed() {
        assert!(Sort::ALL.contains(&Sort::Hero));
    }
}

/// A mod's details opened over Installed from its picture.
pub fn scene_open_page(s: &mut State) {
    crate::app::scene_demo_installed(s);
    open_page(s, 2);
}

/// The page driven headless: a press on a mod's picture opens its details over Installed.
#[cfg(test)]
mod open_page_tests {
    use rune::{Env, Key, KeyEvent, Runtime};

    use crate::app::State;
    use crate::model::Screen;
    use crate::screens::installed::layout;

    /// Slot 2 has a GameBanana id in the demo library; slot 18 was put there by hand.
    const KNOWN: u16 = 2;
    const UNKNOWN: u16 = 18;

    fn page(prepare: impl FnOnce(&mut State)) -> Runtime<State> {
        let mut s = crate::data::init_state();
        s.prefs.reduce_motion = true;
        crate::app::scene_demo_installed(&mut s);
        prepare(&mut s);
        let mut rt = Runtime::new(s, crate::app::view, (1280.0, 900.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        settle(&mut rt);
        rt
    }

    fn settle(rt: &mut Runtime<State>) {
        for _ in 0..60 {
            if !rt.frame(1.0 / 60.0) {
                break;
            }
        }
    }

    fn rect(rt: &Runtime<State>, key: &str) -> Option<[f32; 4]> {
        rt.elements()
            .into_iter()
            .filter(|e| !e.exiting)
            .find(|e| e.key.as_deref() == Some(key))
            .map(|e| e.rect)
    }

    /// A press low on the picture, clear of the grip, the box and the marks on its top row.
    fn press(rt: &mut Runtime<State>, key: &str) {
        let r = rect(rt, key).unwrap_or_else(|| panic!("{key} is not on screen"));
        let (x, y) = (r[0] + r[2] / 2.0, r[1] + r[3] * 0.6);
        rt.pointer_move(x, y);
        rt.frame(1.0 / 60.0);
        rt.pointer_down(x, y);
        rt.frame(1.0 / 60.0);
        rt.pointer_up(x, y);
        settle(rt);
    }

    fn open_id(rt: &Runtime<State>) -> Option<u64> {
        rt.state.browse_view.details.as_ref().map(|d| d.id)
    }

    fn opens_and_closes(mut rt: Runtime<State>, picture: &str) {
        let card = format!("addon-{KNOWN:02}");
        let row = format!("addon-row-{KNOWN:02}");
        let before = rect(&rt, &card).or_else(|| rect(&rt, &row));
        press(&mut rt, picture);
        assert_eq!(open_id(&rt), Some(600_000 + u64::from(KNOWN)), "the picture opens its details");
        assert!(rt.state.screen == Screen::Installed, "over Installed, not Browse");
        assert!(rect(&rt, "browse-details").is_some(), "as the dialog");
        press(&mut rt, "details-close");
        assert_eq!(open_id(&rt), None, "Close closes it");
        assert!(rt.state.screen == Screen::Installed, "back on Installed");
        let after = rect(&rt, &card).or_else(|| rect(&rt, &row));
        assert_eq!(before, after, "where the page was");
    }

    #[test]
    fn a_card_picture_opens_the_mod_over_installed() {
        let rt = page(|_| {});
        opens_and_closes(rt, &format!("installed-media-{KNOWN:02}"));
    }

    #[test]
    fn a_small_card_picture_opens_the_mod_over_installed() {
        let rt = page(|s| s.installed.layout = layout::Layout::Compact);
        opens_and_closes(rt, &format!("installed-media-{KNOWN:02}"));
    }

    #[test]
    fn a_list_picture_opens_the_mod_over_installed() {
        let rt = page(|s| s.installed.layout = layout::Layout::List);
        opens_and_closes(rt, &format!("installed-row-thumb-{KNOWN:02}"));
    }

    #[test]
    fn docked_details_still_open_as_a_dialog_over_installed() {
        let mut rt = page(|s| s.browse_view.docked = true);
        press(&mut rt, &format!("installed-media-{KNOWN:02}"));
        assert!(rect(&rt, "browse-details").is_some(), "no grid to dock beside");
        assert!(rect(&rt, "details-dock").is_none(), "and no dock button");
    }

    #[test]
    fn an_unknown_mod_picture_opens_nothing() {
        let mut rt = page(|_| {});
        press(&mut rt, &format!("installed-media-{UNKNOWN:02}"));
        assert_eq!(open_id(&rt), None, "a mod with no page opens no dialog");
        let mut rt = page(|s| s.installed.layout = layout::Layout::List);
        assert!(rect(&rt, &format!("installed-row-thumb-{UNKNOWN:02}")).is_none(), "its list picture is no button");
        assert!(rect(&rt, &format!("addon-row-{UNKNOWN:02}")).is_some());
        let r = rect(&rt, &format!("addon-row-{UNKNOWN:02}")).expect("row");
        rt.pointer_move(r[0] + 110.0, r[1] + r[3] / 2.0);
        rt.pointer_down(r[0] + 110.0, r[1] + r[3] / 2.0);
        rt.pointer_up(r[0] + 110.0, r[1] + r[3] / 2.0);
        settle(&mut rt);
        assert_eq!(open_id(&rt), None);
    }

    #[test]
    fn the_card_menu_opens_the_mod_page() {
        let mut rt = page(|s| s.installed.menu = Some(super::Menu::Card(KNOWN)));
        press(&mut rt, "menu-details");
        assert_eq!(open_id(&rt), Some(600_000 + u64::from(KNOWN)));
        assert_eq!(rt.state.installed.menu, None, "the menu closes");
        let rt = page(|s| s.installed.menu = Some(super::Menu::Card(UNKNOWN)));
        assert!(rect(&rt, "menu-details").is_none(), "no page, no item");
    }

    #[test]
    fn enter_on_a_focused_picture_opens_the_mod() {
        let mut rt = page(|_| {});
        let key = format!("installed-media-{KNOWN:02}");
        // Tab through the page to the picture.
        for _ in 0..300 {
            if rt.elements().iter().any(|e| e.focused && e.key.as_deref() == Some(key.as_str())) {
                break;
            }
            rt.key(KeyEvent { key: Key::Tab, mods: Default::default() });
            rt.frame(1.0 / 60.0);
        }
        assert!(
            rt.elements().iter().any(|e| e.focused && e.key.as_deref() == Some(key.as_str())),
            "Tab reaches the picture"
        );
        rt.key(KeyEvent { key: Key::Enter, mods: Default::default() });
        settle(&mut rt);
        assert_eq!(open_id(&rt), Some(600_000 + u64::from(KNOWN)));
    }

    #[test]
    fn leaving_installed_closes_the_mod() {
        let mut rt = page(|_| {});
        press(&mut rt, &format!("installed-media-{KNOWN:02}"));
        assert!(open_id(&rt).is_some());
        rt.state.go(Screen::Browse);
        assert_eq!(open_id(&rt), None, "Browse does not inherit it");
    }
}
