//! Hold place (`spec.md` A1): a mod the player switches stays where it is, in the group it was
//! in (Enabled or Disabled), until they leave the page or change what the page shows (Show,
//! source, sort, search, the Filters, the layout, a group header). The switch, the dim look and
//! the counts follow the press at once; only the card's place waits, so an accidental toggle
//! can be pressed back where it was and nothing reflows under the pointer. Turning several on or
//! off at once holds nothing: the groups are the result the player asked for ([`release`]).

use std::collections::BTreeMap;

use crate::app::State;
use crate::model::{AddonRow, Screen};

use super::notes::TagRef;
use super::{Show, Sort, Source, layout};

/// The slots held, each with the group it was in, and what the page showed when they were.
#[derive(Default)]
pub struct Held {
    view: Option<View>,
    groups: BTreeMap<u16, bool>,
}

/// What decides the page's groups and order. Any change lets the held slots go.
#[derive(Clone, PartialEq)]
struct View {
    show: Show,
    source: Source,
    sort: Sort,
    query: String,
    hero: Option<String>,
    category: Option<String>,
    tags_in: Vec<TagRef>,
    tags_out: Vec<TagRef>,
    list: Option<String>,
    by_list: bool,
    collapsed: (bool, bool),
    layout: layout::Layout,
}

impl View {
    fn of(s: &State) -> View {
        let v = &s.installed;
        View {
            show: v.show,
            source: v.source,
            sort: v.sort,
            query: s.installed_query.text.trim().to_lowercase(),
            hero: v.notes.hero.clone(),
            category: v.notes.category.clone(),
            tags_in: v.notes.tags_in.clone(),
            tags_out: v.notes.tags_out.clone(),
            list: v.notes.list.clone(),
            by_list: v.by_list,
            collapsed: (v.collapsed_enabled, v.collapsed_disabled),
            layout: v.layout,
        }
    }
}

/// Hold `slots` where they are now, before a switch. A slot already held keeps the group it
/// was first held in; a held set from another view of the page is dropped first.
pub fn hold(st: &mut State, slots: &[u16]) {
    let view = View::of(st);
    if st.installed.held.view.as_ref() != Some(&view) {
        st.installed.held = Held { view: Some(view), groups: BTreeMap::new() };
    }
    for &slot in slots {
        if let Some(on) = st.addons.addons.iter().find(|a| a.slot == slot).map(|a| a.enabled) {
            st.installed.held.groups.entry(slot).or_insert(on);
        }
    }
}

/// Let every held slot go, so the page groups by the switches as they are.
pub fn release(st: &mut State) {
    st.installed.held = Held::default();
}

/// The held groups when they still apply to what the page shows.
pub fn active(s: &State) -> Option<&BTreeMap<u16, bool>> {
    let held = &s.installed.held;
    (!held.groups.is_empty() && s.screen == Screen::Installed && held.view.as_ref() == Some(&View::of(s))).then_some(&held.groups)
}

/// The group a mod is drawn in: the one it was held in, else where its switch is.
pub fn group_of(held: Option<&BTreeMap<u16, bool>>, addon: &AddonRow) -> bool {
    held.and_then(|h| h.get(&addon.slot)).copied().unwrap_or(addon.enabled)
}

/// Lets the held slots go once the page is left or shows something else. Nothing is drawn
/// from a held set that no longer applies, so this commits nothing.
pub fn poll(st: &mut State) {
    if !st.installed.held.groups.is_empty() && active(st).is_none() {
        release(st);
    }
}
