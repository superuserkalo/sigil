//! Banners never drop the page under the reader (`spec.md` A2). The update banner, the
//! gameinfo.gi banner and Installed's "mods set aside" banner sit in page flow above the page,
//! and they become due from a poll (a check landing), not from a press. A banner that becomes
//! due while a page is showing waits: until the next page switch or the window coming back to
//! the front it shows as a status bar chip, and a press on that chip mounts it (the player's
//! own press, so the page may move then). A banner due when a page is entered mounts with it,
//! so one present at launch is there in the first frame.
//!
//! What may mount is kept per page: `Held` names the page it was taken on and which banners
//! were due then. A page entered without `State::go` (a direct `screen` write) is caught by
//! the poll, which takes the set again before it applies anything, so a page that is not yet
//! synced shows every due banner, as it would have on entry.

use crate::app::State;
use crate::model::Screen;
use crate::ui::Ui;

pub const UPDATE: u8 = 1;
pub const GAMEINFO: u8 = 2;
pub const RESTORE: u8 = 4;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Held {
    /// The page `shown` was taken on. None until the first poll: everything due shows.
    screen: Option<Screen>,
    /// The banners that may mount on that page.
    shown: u8,
}

/// The banners that would show now, held or not.
pub fn due(s: &State) -> u8 {
    let mut bits = 0;
    if crate::shell_w4::update_due(s) {
        bits |= UPDATE;
    }
    if crate::banner::due(s) {
        bits |= GAMEINFO;
    }
    if s.screen == Screen::Installed && crate::screens::launch_restore::banner(s, &Ui::new()).is_some() {
        bits |= RESTORE;
    }
    bits
}

/// Whether the banner `bit` may mount in page flow this frame.
pub fn allows(s: &State, bit: u8) -> bool {
    let held = s.shell.banners;
    held.screen != Some(s.screen) || held.shown & bit != 0
}

/// The banners that are due but waiting for the next page switch (their status bar chips).
pub fn held(s: &State) -> u8 {
    let held = s.shell.banners;
    if held.screen != Some(s.screen) {
        return 0;
    }
    due(s) & !held.shown
}

/// A page was entered or the window came back to the front: every banner due now mounts.
pub fn mount_due(st: &mut State) {
    st.shell.banners = Held { screen: Some(st.screen), shown: due(st) };
}

/// From the top of the poll, before it applies anything: a page entered without `go` takes
/// its set now, so what the poll makes due next waits.
pub fn sync(st: &mut State) {
    if st.shell.banners.screen != Some(st.screen) {
        mount_due(st);
    }
}

/// The player pressed a held banner's chip: it mounts now.
pub fn reveal(st: &mut State, bit: u8) {
    if st.shell.banners.screen != Some(st.screen) {
        mount_due(st);
    }
    st.shell.banners.shown |= bit;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gameinfo_off(s: &mut State) {
        s.gameinfo.state = crate::banner::Gameinfo::NotListed { path: "gameinfo.gi".into() };
    }

    #[test]
    fn a_banner_due_on_entry_mounts_and_one_due_later_waits() {
        let mut s = State::default();
        s.screen = Screen::Browse;
        // Not synced yet: what is due shows (a banner present at launch).
        gameinfo_off(&mut s);
        assert!(allows(&s, GAMEINFO));
        sync(&mut s);
        assert!(allows(&s, GAMEINFO));
        assert_eq!(held(&s), 0);

        // Synced with nothing due, then the check lands: it waits as a chip.
        let mut s = State::default();
        s.screen = Screen::Browse;
        sync(&mut s);
        gameinfo_off(&mut s);
        assert!(!allows(&s, GAMEINFO));
        assert_eq!(held(&s), GAMEINFO);

        // The next page shows it (entered by a direct write here, which the poll syncs).
        s.screen = Screen::Installed;
        sync(&mut s);
        assert!(allows(&s, GAMEINFO));
        assert_eq!(held(&s), 0);
    }

    #[test]
    fn the_chip_press_mounts_it_and_focus_mounts_everything_due() {
        let mut s = State::default();
        s.screen = Screen::Browse;
        sync(&mut s);
        gameinfo_off(&mut s);
        reveal(&mut s, GAMEINFO);
        assert!(allows(&s, GAMEINFO));

        let mut s = State::default();
        s.screen = Screen::Browse;
        sync(&mut s);
        gameinfo_off(&mut s);
        mount_due(&mut s);
        assert!(allows(&s, GAMEINFO));
    }
}
