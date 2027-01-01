//! Fixture scenes for the Browse and details states.

use super::*;

// --- scenes ------------------------------------------------------------------

const FIXTURE_SUBFEED: &str = include_str!("../../../fixtures/browse/subfeed.json");
const FIXTURE_PROFILE: &str = include_str!("../../../fixtures/browse/profile.json");
const FIXTURE_POSTS: &str = include_str!("../../../fixtures/browse/posts.json");
const FIXTURE_UPDATES: &str = include_str!("../../../fixtures/browse/updates.json");
const FIXTURE_CATEGORIES: &str = include_str!("../../../fixtures/browse/categories.json");
const FIXTURE_TOP: &str = include_str!("../../../fixtures/browse/top.json");
const FIXTURE_COLLECTIONS: &str = include_str!("../../../fixtures/browse/collections.json");
/// Haze under Skins on GameBanana.
const HAZE: u64 = 33311;

/// The fixture grid with stored categories and the given filters, read for those filters.
pub(crate) fn scene_with(s: &mut State, edit: impl FnOnce(&mut Filters)) {
    s.screen = crate::model::Screen::Browse;
    if let Ok(list) = serde_json::from_str::<Vec<BrowseCategory>>(FIXTURE_CATEGORIES) {
        if rune::is_headless() {
            for url in list
                .iter()
                .flat_map(|root| root.children.iter())
                .filter_map(|child| child.icon_url.clone())
            {
                if let Some(bytes) = crate::data::fetch_thumb_bytes(&url) {
                    s.pending_thumbs.push((url, bytes));
                }
            }
        }
        s.browse_view.categories = vec![(BrowseSection::Mods, list)];
    }
    s.browse_view.favorites = Some(Vec::new());
    s.browse_view.tab = Tab::Mods;
    edit(&mut s.browse_view.filters);
    scene_fixture(s);
}

/// Filters on: the chip row, active dropdowns and the dimmed count.
pub fn scene_filters(s: &mut State) {
    scene_with(s, |f| {
        f.category = Some(Pick { id: 33295, name: "Skins".into() });
        f.sub = Some(Pick { id: HAZE, name: "Haze".into() });
        f.period = BrowsePeriod::Week;
        f.featured = true;
        f.hide_outdated = true;
        f.order = Some(BrowseOrder::MostLiked);
    });
    s.browse_view.applied_search = "hair".into();
    s.browse_query = TextEdit::new("hair");
    // The fixture page stands for these filters.
    let key = query_key(s, &current_query(s));
    if let Some(page) = s.browse.page.as_mut() {
        page.key = key;
    }
}

/// Filtering everything out: the same picks with the match mode inverted.
pub fn scene_filters_exclude(s: &mut State) {
    scene_with(s, |f| {
        f.category = Some(Pick { id: 33295, name: "Skins".into() });
        f.hero = Some("Haze".into());
        f.exclude = true;
        f.date_field = DateField::Updated;
        f.period = BrowsePeriod::Month;
    });
}

/// The hero picker open under Skins.
pub fn scene_hero_menu(s: &mut State) {
    scene_with(s, |f| {
        f.category = Some(Pick { id: 33295, name: "Skins".into() });
    });
    s.browse_view.menu = Some(FilterMenu::Sub);
}

pub fn scene_sort_menu(s: &mut State) {
    scene_with(s, |_| {});
    s.browse_view.menu = Some(FilterMenu::Sort);
}

pub fn scene_more_menu(s: &mut State) {
    scene_with(s, |f| f.owned = Owned::NotInstalled);
    s.browse_view.menu = Some(FilterMenu::More);
}

/// The date menu: field, window and a custom range.
pub fn scene_date_menu(s: &mut State) {
    scene_with(s, |f| {
        f.date_field = DateField::Updated;
        f.period = BrowsePeriod::Month;
    });
    s.browse_view.menu = Some(FilterMenu::Date);
}

/// The view menu: layout, card size, pages, volume and the saved catalog.
pub fn scene_view_menu(s: &mut State) {
    scene_with(s, |_| {});
    s.browse_view.mirror_summary = "3,204 mods saved, 1 of 3 sections read in full".into();
    s.browse_view.menu = Some(FilterMenu::View);
}

/// The card context menu over the fixture grid.
pub fn scene_context_menu(s: &mut State) {
    scene_with(s, |_| {});
    if let Some(card) = s
        .browse
        .page
        .as_ref()
        .and_then(|page| page.mods.first())
    {
        s.browse_view.context = Some(card.id);
    }
}

/// The list layout over the fixture grid.
pub fn scene_list(s: &mut State) {
    scene_with(s, |_| {});
    s.browse_view.layout = Layout::List;
}

/// Numbered pages with the fixture as page 2 of 40.
pub fn scene_paged(s: &mut State) {
    scene_with(s, |_| {});
    s.browse_view.paged = true;
    if let Some(page) = s.browse.page.as_mut() {
        page.page = 2;
        page.page_count = 40;
        page.total = 2000;
        page.complete = false;
    }
}

/// SGL-PM2Y-Y4TA: a filter that answers with as many cards as the grid showed. The grid starts
/// on the fixture's first half; a second and a half later a read lands with the second half (the same
/// count, the same page, the same search), whose pictures come through the image crew as on a
/// real PC. Snap with `--realtime` at 3 seconds: every new card shows its picture.
pub fn scene_refilter(s: &mut State) {
    scene_with(s, |f| f.hide_outdated = true);
    if !rune::is_headless() {
        return;
    }
    let Some(page) = s.browse.page.as_mut() else { return };
    let half = page.mods.len() / 2;
    let later: Vec<BrowseCard> = page.mods.drain(half..).take(half).collect();
    page.per_page = half;
    page.total = half;
    let key = page.key;
    let later_urls: HashSet<String> = later.iter().filter_map(|card| card.thumbnail_url.clone()).collect();
    s.pending_thumbs.retain(|(url, _)| !later_urls.contains(url));
    s.browse_view.in_flight = Some(key);
    s.browse_job.start(None, move || {
        std::thread::sleep(Duration::from_millis(1500));
        Ok(BrowsePageView { key, page: 1, per_page: half, total: half, complete: true, page_count: 1, mods: later })
    });
}

/// Live: Skins for one hero, past month, most viewed. Reads the network like `browse`.
pub fn scene_live_filtered(s: &mut State) {
    s.screen = crate::model::Screen::Browse;
    s.browse_view.tab = Tab::Mods;
    s.browse_view.filters.category = Some(Pick { id: 33295, name: "Skins".into() });
    s.browse_view.filters.sub = Some(Pick { id: HAZE, name: "Haze".into() });
    s.browse_view.filters.period = BrowsePeriod::Month;
    s.browse_view.filters.order = Some(BrowseOrder::MostViewed);
    if rune::is_headless() {
        crate::data::browse_now(s, 1);
    }
}

/// Live: sounds, most liked, searched.
pub fn scene_live_sounds(s: &mut State) {
    s.screen = crate::model::Screen::Browse;
    s.browse_view.tab = Tab::Sounds;
    s.browse_view.filters.section = BrowseSection::Sounds;
    s.browse_view.filters.order = Some(BrowseOrder::MostLiked);
    s.browse_view.applied_search = "haze".into();
    s.browse_query = TextEdit::new("haze");
    if rune::is_headless() {
        crate::data::browse_now(s, 1);
    }
}

pub fn scene_category_menu(s: &mut State) {
    scene_with(s, |_| {});
    s.browse_view.menu = Some(FilterMenu::Category);
}

/// Favorites on with nothing saved.
pub fn scene_favorites_empty(s: &mut State) {
    scene_with(s, |f| f.favorites = true);
    let key = query_key(s, &current_query(s));
    s.browse.page = local_page(s, key);
}

/// The grid from a stored GameBanana page, so it renders without the network. Thumbnails
/// still come from the disk cache or the network when either answers.
pub fn scene_fixture(s: &mut State) {
    s.screen = crate::model::Screen::Browse;
    if rune::is_headless() {
        crate::data::browse_from_body(s, FIXTURE_SUBFEED);
        // Stored data: there is no later page to read in a snapshot.
        if let Some(page) = s.browse.page.as_mut() {
            page.complete = true;
        }
    }
}

/// The landing dashboard: trending rails and browse by hero over the fixture grid.
pub fn scene_dashboard(s: &mut State) {
    scene_with(s, |_| {});
    if let Ok(top) = gamebanana::parse_top_subs(FIXTURE_TOP) {
        let urls: Vec<String> = top.iter().filter_map(|top| top.image_url.clone()).collect();
        for url in urls {
            if rune::is_headless()
                && let Some(bytes) = crate::data::fetch_thumb_bytes(&url)
            {
                s.pending_thumbs.push((url, bytes));
            }
        }
        s.browse_view.top = Some(top);
    }
    // The reads, made from the stored page: four copies of its mods spread over the last 28
    // days with varied likes stand in for the 30-day read, and the page itself for the all-time
    // list. The images are the page's own, so the scene needs no other download.
    if let Some(page) = s.browse.page.as_ref() {
        let now = gamebanana::now_unix();
        let base: Vec<BrowseCard> = page.mods.iter().filter(|c| c.thumbnail_url.is_some()).map(super::store::clone_card).collect();
        let mut recent = Vec::new();
        for (i, card) in base.iter().enumerate() {
            let mut c = super::store::clone_card(card);
            let k = i as u64;
            c.added_ts = now - ((k * 3) % 7) as i64 * 86_400 - 3_600;
            c.likes = 400 - (k * 37) % 390;
            // One mature mod, veiled under the default Blur.
            c.nsfw = k == 12;
            recent.push(c);
        }
        let mut liked = base;
        // The top list's mods stand in for the rest of the all-time list (their images are
        // fetched above).
        if let Some(top) = s.browse_view.top.as_ref() {
            liked.extend(top.iter().filter(|t| t.model.eq_ignore_ascii_case("mod")).map(super::top::card_of));
        }
        liked.sort_by(|a, b| b.likes.cmp(&a.likes));
        s.browse_view.shelves.feeds = Some(super::shelf::Feeds { recent, liked, featured: Vec::new() });
        // Three weekly category picks for the billboard's later slides.
        // One pick per category, as the weekly picks are.
        let mut seen = std::collections::HashSet::new();
        let picks: Vec<(String, BrowseCard)> = page
            .mods
            .iter()
            .filter(|c| c.thumbnail_url.is_some() && !c.nsfw && seen.insert(super::top::root_category(c).to_string()))
            .take(4)
            .map(|c| (super::top::root_category(c).to_string(), super::store::clone_card(c)))
            .collect();
        s.browse_view.w4.featured = picks;
    }
}

/// The landing's four reads as GameBanana answered them on 2026-11-26 (trimmed to the fields the
/// parser reads): the 200 newest mods, the all-time most liked, the featured mods and the top list.
const TODAY_RECENT: &str = include_str!("../../../fixtures/browse/today-recent.json");
const TODAY_LIKED: &str = include_str!("../../../fixtures/browse/today-liked.json");
const TODAY_FEATURED: &str = include_str!("../../../fixtures/browse/today-featured.json");
const TODAY_TOP: &str = include_str!("../../../fixtures/browse/today-top.json");
/// When the reads above were made, unix seconds.
const TODAY_CAPTURED: i64 = 1_795_666_381;
/// Dragon Blood Silver under Skins: the billboard's slide in `browse-today`.
const DRAGON_BLOOD_SILVER: u64 = 743956;

/// The landing as it read on the capture day, for the site's screenshot: the real Top 10, Rising
/// and featured billboard, held on Dragon Blood Silver. Every stamp is moved forward by the time
/// since the capture, so the plan ranks the same mods on any later day. Pictures come from the
/// disk cache or the network, as in `browse-dashboard`.
pub fn scene_today(s: &mut State) {
    scene_with(s, |_| {});
    // A player who has opened every page: no "New" marks in the sidebar.
    s.shell.w4.seen_pages.extend(crate::shell_w4::NEW_PAGES.iter().map(|screen| screen.key().to_string()));
    let shift = gamebanana::now_unix() - TODAY_CAPTURED;
    let read = |body: &str| -> Vec<BrowseCard> {
        // Every row: the app reads these as several pages of 50.
        let Ok(page) = gamebanana::parse_browse(body, 1, usize::MAX) else {
            return Vec::new();
        };
        page.mods
            .iter()
            .map(|row| {
                let mut card = card_from_browse(row);
                if card.added_ts > 0 {
                    card.added_ts += shift;
                }
                if card.updated_ts > 0 {
                    card.updated_ts += shift;
                }
                card
            })
            .collect()
    };
    let feeds = super::shelf::Feeds {
        recent: read(TODAY_RECENT),
        liked: read(TODAY_LIKED),
        featured: read(TODAY_FEATURED),
    };
    let now = gamebanana::now_unix();
    let fresh: Vec<BrowseCard> = feeds.recent.iter().chain(feeds.liked.iter()).map(clone_card).collect();
    s.browse_view.shelves.for_you.rising = super::foryou::rising(&fresh, &super::foryou::Memory::default(), &HashSet::new(), now);
    s.browse_view.shelves.feeds = Some(feeds);
    s.browse_view.top = gamebanana::parse_top_subs(TODAY_TOP).ok();
    s.browse_view.w4.featured.clear();
    // Hold the billboard on the slide the site shows.
    let p = super::top::plan(s, super::top::per_page(1000.0), now);
    let spot = p.billboard.iter().position(|slide| slide.card.id == DRAGON_BLOOD_SILVER).unwrap_or(0);
    let mut urls: Vec<String> = Vec::new();
    if let Some(slide) = p.billboard.get(spot) {
        urls.extend(slide.small.clone());
        urls.extend(slide.image.clone());
    }
    for row in &p.rows {
        urls.extend(row.cards.iter().filter_map(|c| c.thumbnail_url.clone()));
    }
    s.browse_view.shelves.spot = spot;
    if rune::is_headless() {
        for url in urls {
            let source = url.strip_suffix(crate::data::BILLBOARD_MARK).unwrap_or(&url);
            if let Some(bytes) = crate::data::fetch_thumb_bytes(source) {
                s.pending_thumbs.push((url, bytes));
            }
        }
    }
}

/// The landing with its plan known and no image landed yet: every tile shows its title and a
/// glyph on the plain fill, the billboard its text and actions.
pub fn scene_top_loading(s: &mut State) {
    scene_dashboard(s);
    s.pending_thumbs.clear();
    s.thumbnails.clear();
}

/// Two covers that came back empty: their tiles keep the title, up to two lines, and a glyph.
pub fn scene_top_failed(s: &mut State) {
    scene_dashboard(s);
    let urls: Vec<String> = s
        .browse_view
        .shelves
        .feeds
        .as_ref()
        .map(|f| f.recent.iter().skip(1).step_by(3).take(2).filter_map(|c| c.thumbnail_url.clone()).collect())
        .unwrap_or_default();
    for url in urls {
        s.pending_thumbs.retain(|(u, _)| *u != url);
        s.thumbnails.remove(&url);
        s.thumb_crew.mark_failed(&url);
    }
}

/// The landing to snap with the pointer over a tile (`--script` moves it there): the hover
/// layer with Install and the star.
pub fn scene_top_hover(s: &mut State) {
    scene_dashboard(s);
}

/// The default Blur setting with several mature mods in the rows: each a veiled tile.
pub fn scene_top_blur(s: &mut State) {
    scene_dashboard(s);
    s.prefs.mature = crate::prefs::Mature::Blur;
    if let Some(feeds) = s.browse_view.shelves.feeds.as_mut() {
        for (i, c) in feeds.recent.iter_mut().enumerate() {
            c.nsfw = i % 4 == 1;
        }
    }
}

/// The mirror with a few rows, for the creator rail and the saved catalog row.
pub fn scene_mirror(s: &mut State) {
    scene_dashboard(s);
    let mut mirror = Mirror::default();
    for (id, name, author, author_id) in [
        (741478, "Long Hair Haze", "747shove", 5544023),
        (741608, "Random Respawn Dances", "747shove", 5544023),
        (741500, "Haze jacket", "hazel", 22),
    ] {
        mirror.upsert(catalog_mirror::MirrorEntry {
            id,
            model: "Mod".into(),
            name: name.into(),
            author: author.into(),
            author_id,
            category: "Skins".into(),
            subcategory: "Haze".into(),
            profile_url: format!("https://gamebanana.com/mods/{id}"),
            added_ts: 1_780_000_000,
            updated_ts: 1_790_000_000,
            likes: id % 100,
            views: 10_000,
            comments: 12,
            downloads: Some(4_000 + id % 1000),
            ..catalog_mirror::MirrorEntry::default()
        });
    }
    mirror.meta.steps = 4;
    s.browse_view.mirror_summary = mirror.summary();
    s.browse_view.download_counts = mirror
        .entries
        .iter()
        .filter_map(|entry| entry.downloads.map(|downloads| (entry.id, downloads)))
        .collect();
    s.browse_view.mirror = Some(mirror);
    s.browse_view.applied_search = "haze".into();
    s.browse_query = TextEdit::new("haze");
    s.browse_view.creator_hits = vec![
        CreatorHit {
            id: 5544023,
            name: "747shove".into(),
            count: 2,
            newest: 1_790_000_000,
        },
        CreatorHit {
            id: 22,
            name: "hazel".into(),
            count: 1,
            newest: 1_790_000_000,
        },
    ];
    // The grid reads the saved copy, so its cards carry download counts.
    let cards: Vec<BrowseCard> = s
        .browse_view
        .mirror
        .as_ref()
        .map(|mirror| mirror.entries.iter().map(mirror_card).collect())
        .unwrap_or_default();
    let key = query_key(s, &current_query(s));
    s.browse.page = Some(BrowsePageView {
        key,
        page: 1,
        per_page: cards.len(),
        total: cards.len(),
        complete: true,
        page_count: 1,
        mods: cards,
    });
    s.browse_view.from_mirror = true;
}

/// The Collections tab from the stored page.
pub fn scene_collections(s: &mut State) {
    s.screen = crate::model::Screen::Browse;
    s.browse_view.tab = Tab::Collections;
    if let Ok(read) = gamebanana::parse_collections(FIXTURE_COLLECTIONS, 1, 6) {
        if rune::is_headless() {
            for url in read.items.iter().filter_map(|item| item.image_url.clone()) {
                if let Some(bytes) = crate::data::fetch_thumb_bytes(&url) {
                    s.pending_thumbs.push((url, bytes));
                }
            }
        }
        s.browse_view.collections = Some(CollectionLoad {
            page: 1,
            total: read.total,
            complete: read.complete,
            items: read.items,
            error: None,
        });
    }
}

/// One collection open, its items taken from the fixture grid.
pub fn scene_collection_open(s: &mut State) {
    scene_collections(s);
    scene_fixture(s);
    let Some(load) = s.browse_view.collections.as_ref() else {
        return;
    };
    let Some(summary) = load.items.first().cloned() else {
        return;
    };
    let items: Vec<BrowseCard> = s
        .browse
        .page
        .as_ref()
        .map(|page| page.mods.iter().map(clone_card).collect())
        .unwrap_or_default();
    s.browse_view.collection = Some(CollectionOpen {
        summary,
        items,
        page: 1,
        complete: true,
        selected: HashSet::new(),
        job: Job::default(),
        error: None,
    });
}

/// The Maps tab, with the Maps category picked.
pub fn scene_maps(s: &mut State) {
    scene_with(s, |f| {
        f.category = Some(Pick {
            id: MAPS_CATEGORY,
            name: "Maps".into(),
        });
    });
    s.browse_view.tab = Tab::Maps;
    let key = query_key(s, &current_query(s));
    if let Some(page) = s.browse.page.as_mut() {
        page.key = key;
    }
}

/// The mixed feed tab: Mods, Sounds and WiPs in one grid.
pub fn scene_combined(s: &mut State) {
    scene_with(s, |_| {});
    s.browse_view.tab = Tab::All;
    let key = query_key(s, &current_query(s));
    if let Some(page) = s.browse.page.as_mut() {
        page.key = key;
    }
}

/// The mod details over the fixture grid, for the mature mod in the fixture.
pub fn scene_details(s: &mut State) {
    scene_with(s, |_| {});
    if !rune::is_headless() {
        return;
    }
    let profile = gamebanana::parse_mod_profile_page(FIXTURE_PROFILE);
    let Ok(profile) = profile else {
        return;
    };
    let Some(card) = card_by_id(s, profile.id) else {
        return;
    };
    let mut details = Details::from_card(card);
    details.loading = false;
    details.profile = Some(profile);
    details.comments = Some(gamebanana::parse_mod_comments(FIXTURE_POSTS).map_err(|e| e.to_string()));
    details.updates = Some(gamebanana::parse_mod_updates(FIXTURE_UPDATES).map_err(|e| e.to_string()));
    if let Some(Ok(updates)) = &details.updates
        && let Some(first) = updates.items.first()
    {
        details.open_updates.insert(first.id);
    }
    s.browse_view.revealed.insert(details.id);
    for url in details_image_urls(&details) {
        if let Some(bytes) = crate::data::fetch_thumb_bytes(&url) {
            s.pending_thumbs.push((url, bytes));
        }
    }
    s.browse_view.details = Some(details);
}

/// SGL-VDXK-DEHF: the details opened from the catalog grid, with the pictures coming through
/// the image crew as on a real PC. The first gallery picture has no 800 px copy, so its preview
/// is the card's 530 px thumbnail, which the grid holds decoded to the card's width. Snap with
/// `--realtime` at 3 seconds: the carousel shows the original fitted to its box, sharp.
pub fn scene_details_from_grid(s: &mut State) {
    scene_details(s);
    let Some(details) = s.browse_view.details.as_ref() else { return };
    let urls = details_image_urls(details);
    let drop: HashSet<String> = urls.iter().cloned().chain(details.thumbnail_url.clone()).collect();
    s.pending_thumbs.retain(|(url, _)| !drop.contains(url));
    crate::data::queue_images(s, urls, true);
}

/// The details with every added panel: notices, requirements, hero, videos, donations,
/// tags and more comments to load.
pub fn scene_details_extras(s: &mut State) {
    scene_details(s);
    let Some(mut details) = s.browse_view.details.take() else {
        return;
    };
    let Some(profile) = details.profile.as_mut() else {
        s.browse_view.details = Some(details);
        return;
    };
    profile.videos = vec![
        "https://www.youtube.com/watch?v=PbThLMeH-tg".into(),
        "https://vimeo.com/1247326746".into(),
    ];
    profile.obsolete = true;
    if let Some(member) = profile.submitter.as_mut() {
        member.donations = vec![gamebanana::ProfileLink {
            title: "Ko-fi".into(),
            url: "https://ko-fi.com/example".into(),
        }];
    }
    details.requirements = Some(Ok(vec![Requirement {
        name: "Base skin pack".into(),
        url: "https://gamebanana.com/mods/741478".into(),
        mod_id: Some(741478),
    }]));
    details.hero = Some("Haze".into());
    details.hero_override = None;
    // An installed slot and an offered update, so the tag row shows every state.
    s.installed.library.mods.push(deadlock_core::import::ModMeta {
        slot: 7,
        size_bytes: 1,
        name: details.name.clone(),
        author: Some(details.author.clone()),
        thumbnail_url: None,
        gamebanana_id: Some(details.id),
        source: "browse".into(),
        recorded_at: "2026-11-01T10:00:00Z".into(),
    });
    let mut remote = deadlock_core::mod_updates::RemoteMod::default();
    remote.files.push(deadlock_core::mod_updates::RemoteFile {
        file_id: 99,
        file_name: "newer.zip".into(),
        added: 1_800_000_000,
        archived: false,
    });
    s.installed.updates.cache.mods.insert(details.id, remote);
    s.browse_view.details = Some(details);
}

/// The details docked beside the grid.
pub fn scene_docked(s: &mut State) {
    scene_details(s);
    s.browse_view.docked = true;
    s.browse_view.revealed.clear();
}

/// The hero picker over the details.
pub fn scene_hero_picker(s: &mut State) {
    scene_details(s);
    s.browse_view.hero_picker = Some(HeroTarget::Details);
}

/// SGL-SZNV-L6VR: the hero picker after a new grid page cleared the image queue while the
/// portraits were still on their way, so none of them is in the image store. Snap with
/// `--realtime` at 2 seconds: every hero shows its portrait, not its first letter.
pub fn scene_hero_picker_cleared(s: &mut State) {
    scene_with(s, |_| {});
    let icons: HashSet<String> = s
        .browse_view
        .categories
        .iter()
        .flat_map(|(_, list)| list.iter())
        .flat_map(|root| root.children.iter())
        .filter_map(|child| child.icon_url.clone())
        .collect();
    s.pending_thumbs.retain(|(url, _)| !icons.contains(url));
    s.browse_view.hero_picker = Some(HeroTarget::Filter);
}

/// Hidden mods and creators, with the management list open.
pub fn scene_hidden(s: &mut State) {
    scene_with(s, |_| {});
    s.browse_view.hidden_mods = [741478, 83198].into_iter().collect();
    s.browse_view
        .hidden_names
        .insert(741478, "Long Hair Haze".into());
    s.browse_view
        .hidden_names
        .insert(83198, "Drifter Flow".into());
    s.browse_view.hidden_authors = ["someone".to_string()].into_iter().collect();
    s.browse_view.panel = Some(Panel::Hidden);
}

/// Ignored updates, with their list open.
pub fn scene_ignored(s: &mut State) {
    scene_with(s, |_| {});
    s.browse_view.ignored_updates = vec![741478, 741608];
    s.browse_view.panel = Some(Panel::Ignored);
}

/// The install dialog on an archive that holds several mods.
pub fn scene_vpk_picker(s: &mut State) {
    scene_with(s, |_| {});
    if let Some(card) = s.browse.page.as_ref().and_then(|page| page.mods.first()) {
        s.install = InstallView::for_mod(card.id, &card.name);
        s.install.vpks = vec![
            VpkChoice {
                path: "pak01_dir.vpk".into(),
                bytes: 42_000_000,
                chunks: 3,
                ..Default::default()
            },
            VpkChoice {
                path: "pak02_dir.vpk".into(),
                bytes: 12_000_000,
                chunks: 1,
                ..Default::default()
            },
        ];
        s.install.log = Some("2 files".into());
        s.install.tone = Tone::Info;
    }
}

/// A few sound rows without the network, so the section, its hero filter and the inline
/// player all have something to show.
pub fn scene_sounds(s: &mut State) {
    scene_with(s, |f| {
        f.section = BrowseSection::Sounds;
        f.hero = Some("Haze".into());
        f.order = Some(BrowseOrder::MostLiked);
    });
    s.browse_view.tab = Tab::Sounds;
    s.browse_view.applied_search.clear();
    s.browse_query = TextEdit::new("");
    let names = [
        "Haze kill sound",
        "Haze ability sounds",
        "Haze footsteps",
        "Haze ult chime",
        "Haze reload",
        "Haze dash",
    ];
    let cards: Vec<BrowseCard> = names
        .iter()
        .enumerate()
        .map(|(index, name)| BrowseCard {
            id: 83000 + index as u64,
            name: name.to_string(),
            author: "Someone".into(),
            category: "Killsounds".into(),
            updated_at: String::new(),
            likes: 40 - index as u64,
            views: 20_000,
            profile_url: format!("https://gamebanana.com/sounds/{}", 83000 + index),
            thumbnail_url: None,
            version: None,
            added_ts: 1_780_000_000,
            updated_ts: 1_790_000_000,
            nsfw: false,
            model: "Sound".into(),
            audio_url: Some(format!("https://files.gamebanana.com/preview/sounds/{index}.mp3")),
            featured: false,
            comments: 3,
            author_id: 77,
            obsolete: false,
            sub_category_id: 0,
        })
        .collect();
    let key = query_key(s, &current_query(s));
    s.browse.page = Some(BrowsePageView {
        key,
        page: 1,
        per_page: cards.len(),
        total: cards.len(),
        complete: true,
        page_count: 1,
        mods: cards,
    });
}

/// A sound playing in the grid.
pub fn scene_audio(s: &mut State) {
    scene_sounds(s);
    if let Some(sound) = s
        .browse
        .page
        .as_ref()
        .and_then(|page| page.mods.first())
    {
        s.browse_view.audio.playing = Some(sound.id);
        s.browse_view.audio.volume = 0.65;
    }
}

// --- one-press installs ------------------------------------------------------------------

/// The fixture grid's first `n` mod cards, as (id, name).
fn first_mods(s: &State, n: usize) -> Vec<(u64, String)> {
    s.browse
        .page
        .as_ref()
        .map(|page| {
            page.mods
                .iter()
                .filter(|card| card.model.eq_ignore_ascii_case("mod"))
                .take(n)
                .map(|card| (card.id, card.name.clone()))
                .collect()
        })
        .unwrap_or_default()
}

/// Mod `id` installed in `slot` with a newer file on GameBanana since.
fn stage_update(s: &mut State, id: u64, name: &str, slot: u16) {
    use deadlock_core::mod_updates::{RemoteFile, RemoteMod};
    s.installed.library.mods.push(deadlock_core::import::ModMeta {
        slot,
        size_bytes: 1,
        name: name.to_string(),
        author: None,
        thumbnail_url: None,
        gamebanana_id: Some(id),
        source: "browse".into(),
        recorded_at: "2025-01-01T00:00:00Z".into(),
    });
    s.installed.updates.cache.mods.insert(
        id,
        RemoteMod {
            files: vec![RemoteFile {
                file_id: 1,
                file_name: "newer.zip".into(),
                added: 1_790_000_000,
                archived: false,
            }],
        },
    );
}

/// The grid with the first card downloading at 40% and the second untouched: one press
/// changes one card.
pub fn scene_install_downloading(s: &mut State) {
    scene_with(s, |_| {});
    if let Some((id, name)) = first_mods(s, 1).into_iter().next() {
        super::quick::stage(s, id, &name, super::quick::Step::Downloading(Some(0.4)));
    }
}

/// The grid with the first card installing and the rest as they were.
pub fn scene_install_installing(s: &mut State) {
    scene_with(s, |_| {});
    if let Some((id, name)) = first_mods(s, 1).into_iter().next() {
        super::quick::stage(s, id, &name, super::quick::Step::Installing);
    }
}

/// The grid with the first card installed.
pub fn scene_install_installed(s: &mut State) {
    scene_with(s, |_| {});
    if let Some((id, name)) = first_mods(s, 1).into_iter().next() {
        super::quick::stage(s, id, &name, super::quick::Step::Done);
    }
}

/// The grid with the first card installed and a newer file out.
pub fn scene_install_update(s: &mut State) {
    scene_with(s, |_| {});
    if let Some((id, name)) = first_mods(s, 1).into_iter().next() {
        stage_update(s, id, &name, 4);
    }
}

/// Every state at once: downloading, installing, installed, update, queued, failed, and an
/// untouched card.
pub fn scene_install_mixed(s: &mut State) {
    scene_with(s, |_| {});
    let mods = first_mods(s, 7);
    use super::quick::Step;
    let steps = [
        Some(Step::Downloading(Some(0.4))),
        Some(Step::Installing),
        Some(Step::Done),
        None,
        Some(Step::Queued),
        Some(Step::Failed("GameBanana returned HTTP 503 for this file.".into())),
    ];
    for (index, (id, name)) in mods.iter().enumerate() {
        match steps.get(index) {
            Some(Some(step)) => super::quick::stage(s, *id, name, step.clone()),
            Some(None) => stage_update(s, *id, name, 6),
            None => {}
        }
    }
}

/// The list layout with the same states.
pub fn scene_install_list(s: &mut State) {
    scene_install_mixed(s);
    s.browse_view.layout = Layout::List;
}

/// The details with its Install button downloading.
pub fn scene_install_details(s: &mut State) {
    scene_details(s);
    if let Some(d) = s.browse_view.details.as_ref() {
        let (id, name) = (d.id, d.name.clone());
        super::quick::stage(s, id, &name, super::quick::Step::Downloading(Some(0.4)));
    }
}

/// The details installed.
pub fn scene_install_details_done(s: &mut State) {
    scene_details(s);
    if let Some(d) = s.browse_view.details.as_ref() {
        let (id, name) = (d.id, d.name.clone());
        super::quick::stage(s, id, &name, super::quick::Step::Done);
    }
}

/// The details' file menu open beside its Install button.
pub fn scene_install_files_menu(s: &mut State) {
    scene_details(s);
    if let Some(d) = s.browse_view.details.as_ref() {
        s.browse_view.installs.files_menu = Some(d.id);
    }
}

// --- parity wave: Enable, Replace and the multi-file picker ----------------------------------

/// Mod `id` installed in `slot`, on or off, as a scanned addon folder shows it.
fn stage_installed(s: &mut State, id: u64, name: &str, slot: u16, enabled: bool) {
    s.installed.library.mods.push(deadlock_core::import::ModMeta {
        slot,
        size_bytes: 1,
        name: name.to_string(),
        author: None,
        thumbnail_url: None,
        gamebanana_id: Some(id),
        source: "browse".into(),
        recorded_at: "2026-11-01T00:00:00Z".into(),
    });
    s.addons.scanned = true;
    s.addons.addons.retain(|addon| addon.slot != slot);
    s.addons.addons.push(crate::model::AddonRow {
        slot,
        file: if enabled { format!("pak{slot:02}_dir.vpk") } else { format!("pak{slot:02}_dir.vpk.disabled") },
        size_bytes: 1,
        chunk_files: Vec::new(),
        entry_count: None,
        enabled,
    });
    // The page's poll rereads the library when the folder changes; this one is the fixture.
    s.installed.library_sig = Some(s.addons.addons.iter().map(|a| (a.slot, a.size_bytes)).collect());
    super::quick::refresh_owned(s);
}

/// The grid with the first card installed but switched off (Enable) and the second on.
pub fn scene_install_enable(s: &mut State) {
    scene_with(s, |_| {});
    let mods = first_mods(s, 2);
    for (n, (id, name)) in mods.iter().enumerate() {
        stage_installed(s, *id, name, 30 + n as u16, n == 1);
    }
}

/// The details of a mod with two files installed: each file row offers Install and Replace,
/// and the Replace confirm asks which installed file it replaces.
pub fn scene_replace(s: &mut State) {
    scene_details(s);
    let Some((id, name)) = s.browse_view.details.as_ref().map(|d| (d.id, d.name.clone())) else {
        return;
    };
    stage_installed(s, id, &name, 6, true);
    stage_installed(s, id, &name, 8, false);
    let file = s
        .browse_view
        .details
        .as_ref()
        .and_then(|d| d.profile.as_ref())
        .and_then(|p| p.files.first())
        .map(|f| (f.id, f.name.clone(), f.download_url.clone()));
    if let Some((file_id, file_name, target)) = file {
        s.browse_view.replace = Some(super::replace::Pending {
            id,
            name,
            target,
            file_id,
            file_name,
            slots: vec![6, 8],
            chosen: 6,
            dont_ask: false,
        });
    }
}

/// The same details with Settings' "Replace first": Replace is the main button on each file.
pub fn scene_replace_first(s: &mut State) {
    scene_replace(s);
    s.browse_view.replace = None;
    crate::screens::settings::options::set(crate::screens::settings::options::Options {
        swap_install_replace: true,
        ..Default::default()
    });
}

/// The multi-file picker with three files, one unchecked and the order changed.
pub fn scene_vpk_unchecked(s: &mut State) {
    scene_vpk_picker(s);
    s.install.vpks.push(VpkChoice {
        path: "voice/pak01_dir.vpk".into(),
        bytes: 3_400_000,
        ..Default::default()
    });
    s.install.vpks.swap(1, 2);
    s.install.unchecked.insert("pak02_dir.vpk".into());
}

/// The picker on an archive with four versions of a map and five extras, as it opens.
pub fn scene_vpk_versions(s: &mut State) {
    scene_vpk_picker(s);
    let file = |path: &str, bytes: u64, version_of: Option<usize>| VpkChoice { path: format!("Map v2.6/{path}"), bytes, chunks: 0, version_of };
    s.install.vpks = vec![
        file("BoostMap_Main/pak01_dir.vpk", 21_400_000, Some(0)),
        file("BoostMap_NoBlackSky/pak01_dir.vpk", 20_900_000, Some(0)),
        file("BoostMap_OriginalCrates/pak01_dir.vpk", 21_200_000, Some(0)),
        file("BoostMap_WithoutSound/pak01_dir.vpk", 18_100_000, Some(0)),
        file("Module_Effects/pak02_dir.vpk", 1_200_000, None),
        file("Module_ColoredCrates/pak03_dir.vpk", 640_000, None),
        file("Module_BlackSky/pak04_dir.vpk", 90_000, None),
        file("Module_MapTextures/pak05_dir.vpk", 9_800_000, None),
        file("Module_OptimizedSounds/pak06_dir.vpk", 4_300_000, None),
    ];
    s.install.unchecked = deadlock_core::install::start_unchecked(&s.install.vpks);
    s.install.log = Some("9 files".into());
}

/// A mod page whose newest upload is a Windows program, with its file menu open.
pub fn scene_file_kinds(s: &mut State) {
    scene_file_kinds_page(s);
    if let Some(d) = s.browse_view.details.as_ref() {
        s.browse_view.installs.files_menu = Some(d.id);
    }
}

/// The same page with the menu closed.
pub fn scene_file_kinds_page(s: &mut State) {
    scene_details(s);
    if let Some(profile) = s.browse_view.details.as_mut().and_then(|d| d.profile.as_mut()) {
        let (files, kinds) = mixed_files();
        profile.files = files;
        s.browse_view.installs.kinds = kinds.into();
    }
}

/// Five uploads of one mod, newest first: a Windows program, the mod, its settings, a second mod
/// and its sources.
pub(super) fn mixed_files() -> (Vec<ModFile>, [(u64, deadlock_core::file_kind::FileKind); 5]) {
    use deadlock_core::file_kind::FileKind;
    let file = |id: u64, name: &str, description: &str, size_bytes: u64, added_ts: i64| ModFile { id, name: name.into(), description: description.into(), size_bytes, downloads: 900 + id, added_ts, download_url: format!("https://gamebanana.com/dl/{id}"), ..Default::default() };
    let files = vec![
        file(6, "boost_tool_21.zip", "Installer (recommended): everything in one click", 52_397_788, 1_798_349_463),
        file(5, "boost_fps.zip", "FPS Boost: simple walls and textures, no snow", 17_674_325, 1_798_349_400),
        file(4, "boost_config_gameinfo.zip", "My FPS config, install by hand", 10_732, 1_798_349_390),
        file(3, "boost_menu.zip", "HUD menu in the game settings", 6_941_916, 1_798_349_380),
        file(2, "boost_source.zip", "", 5_956_844, 1_798_349_370),
    ];
    (files, [(6, FileKind::Program), (5, FileKind::Mod), (4, FileKind::Settings), (3, FileKind::Mod), (2, FileKind::Source)])
}

/// `upstream-hidden`: hidden mods and creators with the date, where a creator was hidden from,
/// and a note (Grimoire #580).
pub fn stage_hidden(s: &mut State) {
    scene_hidden(s);
    let meta = |at: i64, note: &str, from: Option<(u64, &str)>, author: Option<&str>| super::hidden::HiddenMeta {
        hidden_at: at,
        note: note.to_string(),
        from: from.map(|(id, name)| (id, name.to_string())),
        thumb: None,
        author: author.map(str::to_string),
    };
    let views = &mut s.browse_view;
    views.hidden_meta.insert(super::hidden::mod_key(741478), meta(1_763_640_000, "Clashes with my HUD", None, Some("747shove")));
    views.hidden_meta.insert(super::hidden::mod_key(83198), meta(0, "", None, None));
    views.hidden_meta.insert(
        super::hidden::author_key("someone"),
        meta(1_763_400_000, "", Some((741478, "Long Hair Haze")), None),
    );
    views.hidden_note = Some((super::hidden::author_key("someone"), TextEdit::new("Too many reuploads")));
}

/// `upstream-notices`: a mod page GameBanana staff withheld, which its creator also marked
/// obsolete, with both notices in their own words.
pub fn stage_notices(s: &mut State) {
    scene_details(s);
    if let Some(profile) = s.browse_view.details.as_mut().and_then(|d| d.profile.as_mut()) {
        profile.withheld = true;
        profile.obsolete = true;
        profile.obsolete_note = Some("Replaced by Long Hair Haze 2, which keeps the coat.".into());
        profile.withhold = Some(gamebanana::WithholdNotice {
            rules: vec![("R.17".into(), "Broken or misleading downloads".into())],
            notes: "The archive has no VPK in it. Upload the mod file again.".into(),
            by: Some("Staffer".into()),
            at: Some(1_763_640_000),
        });
    }
}

/// The worst cards side by side: long names and authors, big counts, every download count,
/// a sample button, no image, and each install state. The action row must stay inside all of
/// them at every grid width (`--size 1040x680` is the narrowest window).
pub fn scene_card_stress(s: &mut State) {
    scene_with(s, |_| {});
    let long = "Extremely Long Community Skin Name With Several Extra Words For Testing Overflow";
    let author = "AnAuthorNameThatJustKeepsGoingAndGoingWithoutASingleSpace";
    let steps = [
        None,
        Some(quick::Step::Queued),
        Some(quick::Step::Downloading(Some(0.42))),
        Some(quick::Step::Paused(Some(0.42))),
        // Not Installing: its busy mark pulses while mounted, and this scene must come to rest
        // (`core_scenes_come_to_rest`). `browse-install-installing` shows that state.
        Some(quick::Step::Downloading(None)),
        Some(quick::Step::Failed("The file server closed the connection".into())),
        Some(quick::Step::Done),
        None,
    ];
    let Some(page) = s.browse.page.as_mut() else { return };
    let Some(base) = page.mods.first().cloned() else { return };
    let mut mods = Vec::new();
    for (index, step) in steps.into_iter().enumerate() {
        let id = 9_000_000 + index as u64;
        let mut card = base.clone();
        card.id = id;
        card.name = if index % 2 == 0 { long.to_string() } else { "Hat".to_string() };
        card.author = if index % 3 == 0 { author.to_string() } else { "kalo".to_string() };
        card.likes = 1_234_567 + index as u64;
        card.views = 987_654_321;
        card.thumbnail_url = None;
        if index == 7 {
            card.model = "Sound".into();
            card.audio_url = Some("https://example.invalid/sample.mp3".into());
            card.thumbnail_url = base.thumbnail_url.clone();
        }
        // One card the catalog has no download count for: its column must still be there.
        if index != 1 {
            s.browse_view.download_counts.insert(id, 45_678_901);
        }
        if let Some(step) = step {
            let entry = quick::Entry::new(&card.name, id.to_string(), None, Vec::new(), step);
            s.browse_view.installs.items.insert(id, entry);
        }
        mods.push(card);
    }
    page.mods = mods;
    page.total = page.mods.len();
    // The grid itself, not the landing over it: a sort the landing does not show.
    s.browse_view.filters.order = Some(BrowseOrder::MostLiked);
    let key = query_key(s, &current_query(s));
    if let Some(page) = s.browse.page.as_mut() {
        page.key = key;
    }
}

/// The same cards in German, whose install labels are the longest.
pub fn scene_card_stress_de(s: &mut State) {
    s.prefs.language = crate::screens::settings::i18n::Lang::German;
    crate::screens::settings::i18n::set(crate::screens::settings::i18n::Lang::German);
    scene_card_stress(s);
}

/// The stress cards at the Small card size, the narrowest a card gets.
pub fn scene_card_stress_small(s: &mut State) {
    s.browse_view.card_size = CardSize::Small;
    scene_card_stress(s);
}

/// The stress cards at the Large card size.
pub fn scene_card_stress_large(s: &mut State) {
    s.browse_view.card_size = CardSize::Large;
    scene_card_stress(s);
}

/// Filter chips and dropdowns holding names far longer than the row expects.
pub fn scene_long_filters(s: &mut State) {
    let long = "A Category Name That Goes On For Much Longer Than Anyone Planned";
    scene_with(s, |f| {
        f.category = Some(Pick { id: 33295, name: long.into() });
        f.hero = Some("A Hero Name That Also Refuses To End".into());
        f.period = BrowsePeriod::Week;
    });
    s.browse_view.applied_search = long.into();
    s.browse_query = TextEdit::new(long);
    let key = query_key(s, &current_query(s));
    if let Some(page) = s.browse.page.as_mut() {
        page.key = key;
    }
}

/// A search the local catalog index answers: "chainsaw man" is in no title, only in the
/// verified franchise term of the Asa Mitaka skin. Cards come from the stored page, as the
/// saved card rows would.
pub fn scene_search_local(s: &mut State) {
    use deadlock_core::catalog_index::{CachedCard, CatalogIndex, IndexMod, PACK, SUPPORTED_VERSION};
    scene_with(s, |_| {});
    let Ok(page) = gamebanana::parse_browse(FIXTURE_SUBFEED, 1, PAGE_SIZE) else {
        return;
    };
    let strings = vec!["chainsaw man".to_string(), "skins".to_string()];
    let mods = page
        .mods
        .iter()
        .map(|row| IndexMod {
            id: row.id,
            title: row.name.clone(),
            updated: 1,
            // Asa Mitaka is from Chainsaw Man: a verified reference term (class 4).
            fields: if row.id == 733250 { vec![PACK + 1, 4] } else { vec![PACK + 1] },
            ..IndexMod::default()
        })
        .collect();
    let index = CatalogIndex { version: SUPPORTED_VERSION, built: 1, strings, mods };
    s.browse_view.search.ready = Some(super::search::Ready::new(index));
    for row in page.mods {
        s.browse_view.search.cards.insert(row.id, CachedCard { fetched: 1, row });
    }
    s.browse_query = TextEdit::new("chainsaw man");
    s.browse_view.applied_search = "chainsaw man".into();
    super::search::show(s, 1);
}

/// The details with a long About, clamped to its first part with Show more.
pub fn scene_details_about_long(s: &mut State) {
    scene_details(s);
    if let Some(profile) = s.browse_view.details.as_mut().and_then(|d| d.profile.as_mut()) {
        profile.text = LONG_ABOUT.to_string();
    }
}

/// The long About opened with Show more.
pub fn scene_details_about_open(s: &mut State) {
    scene_details_about_long(s);
    if let Some(details) = s.browse_view.details.as_mut() {
        details.about_open = true;
    }
}

/// A creator whose name would not fit one line of the creator box.
pub fn scene_details_long_name(s: &mut State) {
    scene_details(s);
    if let Some(member) = s.browse_view.details.as_mut().and_then(|d| d.profile.as_mut()).and_then(|p| p.submitter.as_mut()) {
        member.name = "TheExtremelyLongCreatorNameThatKeepsGoing_and_going_2026".into();
    }
}

/// A mod whose variants differ only in their file descriptions: the four real files of
/// "Holliday Remodel" (GameBanana 656006), whose names were cut in the narrow Files list
/// (support code SGL-S4MS-LQMD), plus one file with no description and a long archive name.
pub fn scene_details_files_long(s: &mut State) {
    scene_details(s);
    let Some(details) = s.browse_view.details.as_mut() else { return };
    details.name = "Holliday Remodel".into();
    let Some(profile) = details.profile.as_mut() else { return };
    profile.name = "Holliday Remodel".into();
    let file = |id: u64, name: &str, description: &str, size_bytes: u64, downloads: u64, added_ts: i64| gamebanana::ModFile {
        id,
        name: name.into(),
        size_bytes,
        downloads,
        added_ts,
        description: description.into(),
        ..Default::default()
    };
    profile.files = vec![
        file(1, "holliday_basic_colors_791e6.rar", "Original Holliday color scheme", 36_473_072, 112_858, 1_792_374_698),
        file(2, "holliday_duststorm_ranger_7670a.rar", "Duststorm Ranger color scheme", 64_409_882, 49_486, 1_792_374_770),
        file(3, "holliday_midnight_marshal_fe538.rar", "Midnight Marshal color scheme", 68_437_277, 59_488, 1_792_374_781),
        file(4, "holliday_winter_frontier_fddd1.rar", "Winter Frontier color scheme", 70_122_396, 58_394, 1_792_374_784),
        file(5, "holliday_winter_frontier_no_hat_no_scarf_alt_lighting_v2.rar", "", 70_000_000, 1_204, 1_792_374_790),
    ];
}

/// A mod with no change log and no comments yet.
pub fn scene_details_bare(s: &mut State) {
    scene_details(s);
    if let Some(details) = s.browse_view.details.as_mut() {
        details.updates = Some(Ok(gamebanana::ModUpdates::default()));
        details.comments = Some(Ok(gamebanana::ModComments::default()));
        if let Some(profile) = details.profile.as_mut() {
            profile.updates_count = 0;
            profile.post_count = 0;
        }
    }
}

/// The long name and long About docked beside the grid.
pub fn scene_docked_long(s: &mut State) {
    scene_details_about_long(s);
    if let Some(member) = s.browse_view.details.as_mut().and_then(|d| d.profile.as_mut()).and_then(|p| p.submitter.as_mut()) {
        member.name = "TheExtremelyLongCreatorNameThatKeepsGoing_and_going_2026".into();
    }
    s.browse_view.docked = true;
    s.browse_view.revealed.clear();
}

const LONG_ABOUT: &str = "A full rework of the hero's look, built from scratch over three months.\n\n\
What is in it:\n\
New body model with its own rig and physics on the coat and hair.\n\
Four colour variants, each with matching ability effects.\n\
Reworked idle and run poses so nothing clips through the coat.\n\
A custom portrait for the hero picker and the scoreboard.\n\n\
Install notes: pick one variant only. Two variants of the same mod fight over the same files and the lower slot wins, so the one you see may not be the one you picked last. If the hero shows the default look after a game update, Steam probably reset gameinfo.gi; launch through Sigil to fix it.\n\n\
Known issues: the coat can stretch for a frame during the dash animation. The fix needs a new export and lands in the next version.\n\n\
Credits: thanks to everyone in the modding Discord who tested the early builds and sent clips of every broken frame.";
