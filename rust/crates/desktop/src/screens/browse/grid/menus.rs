//! Filter menus, the card context menu and the view menu.

use super::*;

// --- filter menus ------------------------------------------------------------------

/// The open filter dropdown, mounted at the root so it draws over the page and escapes its
/// scroll.
pub fn overlay(s: &State, u: &Ui) -> Option<El> {
    if s.screen != Screen::Browse {
        return None;
    }
    if s.browse_view.context.is_some() {
        return context_menu(s, u);
    }
    // The docked details' file menu; the modal mounts its own over the dialog.
    if s.browse_view.docked
        && let Some(menu) = super::super::quick::files_menu(s, u)
    {
        return Some(menu);
    }
    let menu = s.browse_view.menu?;
    let f = &s.browse_view.filters;
    let (align, width) = match menu {
        FilterMenu::Sort => (Align::Start, 232.0),
        FilterMenu::Sub => (Align::Start, 288.0),
        FilterMenu::Date => (Align::Start, 320.0),
        FilterMenu::More => (Align::Start, 320.0),
        FilterMenu::View => (Align::End, 300.0),
        FilterMenu::Tools => (Align::End, 260.0),
        FilterMenu::Section => (Align::Start, 160.0),
        FilterMenu::Category => (Align::Start, 248.0),
    };
    let mut items = col().w_full().gap(0.0);
    // A panel opened from Filters leads with the way back.
    if s.browse_view.from_filters && matches!(menu, FilterMenu::Category | FilterMenu::Sub | FilterMenu::Date) {
        items = items
            .child(
                menu_item(u, "menu-back", Some(icon(&icons::CHEVRON_LEFT, 14.0).color(u.muted).a11y_hidden()), "Filters", "", false)
                    .on_press(|st: &mut State| {
                        st.browse_view.from_filters = false;
                        st.browse_view.menu = Some(FilterMenu::More);
                    }),
            )
            .child(menu_rule(u));
    }
    match menu {
        FilterMenu::Category => match categories_of(s, f.section) {
            Some(list) => {
                items = items.child(
                    menu_item(u, "menu-cat-all", None, "All categories", "", f.category.is_none())
                        .on_press_tx(|st: &mut State, tx: &mut Tx| {
                            set_filters(st, Some(tx), |f| {
                                f.category = None;
                                f.sub = None;
                            })
                        }),
                );
                for root in list {
                    let pick = Pick {
                        id: root.id,
                        name: root.name.clone(),
                    };
                    let on = f.category.as_ref().is_some_and(|p| p.id == root.id);
                    items = items.child(
                        menu_item(
                            u,
                            &format!("menu-cat-{}", root.id),
                            None,
                            &root.name,
                            &format_count(root.count),
                            on,
                        )
                        .on_press_tx(move |st: &mut State, tx: &mut Tx| {
                            let pick = pick.clone();
                            set_filters(st, Some(tx), move |f| {
                                if f.category.as_ref().map(|p| p.id) != Some(pick.id) {
                                    f.sub = None;
                                }
                                f.category = Some(pick);
                            })
                        }),
                    );
                }
            }
            None => items = items.child(categories_pending(s, u, f.section)),
        },
        FilterMenu::Sub => {
            let root = f.category.as_ref().and_then(|pick| {
                categories_of(s, f.section)?
                    .iter()
                    .find(|root| root.id == pick.id)
            })?;
            let noun = sub_noun(&root.name);
            let filter = s.browse_view.menu_query.text.trim().to_lowercase();
            if root.children.len() > 10 {
                items = items.child(
                    row()
                        .w_full()
                        .h(32.0)
                        .px(10.0)
                        .mb(4.0)
                        .gap(8.0)
                        .center_y()
                        .radius(crate::ui::r(6.0))
                        .fill(u.field)
                        .border(1.0, u.hair)
                        .child(icon(&icons::SEARCH, 14.0).color(u.faint).a11y_hidden())
                        .child(
                            rune::text_input(&s.browse_view.menu_query, SMALL)
                                .key("menu-sub-search")
                                .label(format!("Find a {}", noun.to_lowercase()))
                                .single_line()
                                .grow(1.0)
                                .color(u.ink)
                                .placeholder(format!("Find a {}", noun.to_lowercase()), u.faint)
                                .caret(u.accent, u.accent.alpha(0.20))
                                .on_edit(|st: &mut State| &mut st.browse_view.menu_query),
                        ),
                );
            }
            let mut list = col().w_full();
            let portraits = root.children.iter().any(|child| child.icon_url.is_some());
            if filter.is_empty() {
                list = list.child(
                    menu_item(
                        u,
                        "menu-sub-all",
                        portraits.then(|| el().size(20.0, 20.0)),
                        &format!("Every {}", noun.to_lowercase()),
                        "",
                        f.sub.is_none(),
                    )
                    .on_press_tx(|st: &mut State, tx: &mut Tx| {
                        set_filters(st, Some(tx), |f| f.sub = None)
                    }),
                );
            }
            let named = |node: &BrowseCategory| node.name.to_lowercase().contains(&filter);
            let mut children: Vec<&BrowseCategory> = root
                .children
                .iter()
                .filter(|child| filter.is_empty() || named(child) || child.children.iter().any(named))
                .collect();
            // The picked branch leads, so its third level is on screen when the menu opens.
            children.sort_by_key(|child| {
                (!f.sub.as_ref().is_some_and(|p| child.find(p.id).is_some()), child.name.to_lowercase())
            });
            for child in children {
                let pick = Pick {
                    id: child.id,
                    name: child.name.clone(),
                };
                let on = f.sub.as_ref().is_some_and(|p| p.id == child.id);
                let portrait = child
                    .icon_url
                    .as_ref()
                    .and_then(|url| s.thumbnails.get(url));
                // Every row keeps the portrait slot so the names share one edge.
                let lead = match portrait {
                    Some(pixels) => Some(
                        el().size(20.0, 20.0)
                            .radius(crate::ui::r(4.0))
                            .pixels_fit(pixels, SurfaceFit::Fill)
                            .a11y_hidden(),
                    ),
                    None if portraits => Some(el().size(20.0, 20.0).radius(crate::ui::r(4.0)).fill(u.hover)),
                    None => None,
                };
                let item = menu_item(
                    u,
                    &format!("menu-sub-{}", child.id),
                    lead,
                    &child.name,
                    &format_count(child.count),
                    on,
                );
                list = list.child(item.on_press_tx(move |st: &mut State, tx: &mut Tx| {
                    let pick = pick.clone();
                    set_filters(st, Some(tx), move |f| f.sub = Some(pick))
                }));
                // DMM 2.4.0: the third level (a hero's styles) under the picked branch, or
                // every one the type-ahead finds.
                let open = f.sub.as_ref().is_some_and(|p| child.find(p.id).is_some());
                let mut grand: Vec<&BrowseCategory> = child
                    .children
                    .iter()
                    .filter(|g| if filter.is_empty() { open } else { named(g) })
                    .collect();
                grand.sort_by_key(|g| g.name.to_lowercase());
                for g in grand {
                    let pick = Pick { id: g.id, name: g.name.clone() };
                    let on = f.sub.as_ref().is_some_and(|p| p.id == g.id);
                    let item = menu_item(u, &format!("menu-sub-{}", g.id), None, &g.name, &format_count(g.count), on)
                        .pl(if portraits { 38.0 } else { 26.0 });
                    list = list.child(item.on_press_tx(move |st: &mut State, tx: &mut Tx| {
                        let pick = pick.clone();
                        set_filters(st, Some(tx), move |f| f.sub = Some(pick))
                    }));
                }
            }
            items = items.child(
                u.scroll_area(col()
                    .key("menu-sub-scroll")
                    .w_full()
                    .max_h(360.0)
                    .scroll(ScrollSpec {
                        stick_bottom: false,
                    })
                    .child(list)),
            );
        }
        FilterMenu::Sort => {
            let query = current_query(s);
            let shown = query.shown_order();
            for order in BrowseOrder::ALL {
                // A dated window is ordered here and rows carry no download count.
                let usable = !(order == BrowseOrder::MostDownloaded && f.period != BrowsePeriod::Any);
                let item = menu_item(
                    u,
                    &format!("menu-sort-{}", order.index_token()),
                    None,
                    super::super::tree::tr(order.label()),
                    if usable { "" } else { "Any time only" },
                    order == shown,
                );
                items = items.child(if usable {
                    item.on_press_tx(move |st: &mut State, tx: &mut Tx| {
                        set_filters(st, Some(tx), move |f| f.order = Some(order))
                    })
                } else {
                    item.opacity(0.5)
                });
            }
        }
        FilterMenu::More => {
            let count = f.active();
            let mut head = row()
                .w_full()
                .h(28.0)
                .px(10.0)
                .center_y()
                .child(text(super::super::tree::tr("Filters")).font(LABEL).color(u.muted))
                .child(spacer());
            if count > 0 {
                head = head.child(
                    row()
                        .key("menu-filters-clear")
                        .h(24.0)
                        .px(6.0)
                        .center_y()
                        .radius(crate::ui::r(4.0))
                        .hover(u.hover)
                        .press(u.press_fill())
                        .focusable(true)
                        .role("button")
                        .label("Clear all filters")
                        .cursor(rune::Cursor::Pointer)
                        .on_press_tx(clear_filters)
                        .child(text("Clear all").font(LABEL).color(u.muted).a11y_hidden()),
                );
            }
            let saved = favorites(s).len();
            // Hero first: the landing has no hero shelf, so this row is where a hero is picked.
            // Sounds and WiPs have no hero categories, so a name match stands in. Under
            // Mods > Skins the Type row picks the hero.
            let hero_skins = f
                .category
                .as_ref()
                .is_some_and(|pick| pick.name.eq_ignore_ascii_case("Skins"));
            let hero_usable = s.browse_view.tab != Tab::Collections
                && !(f.favorites || f.for_you || f.rising || f.owned == Owned::Installed)
                && !(s.browse_view.tab == Tab::Mods && hero_skins);
            let hero_row = row()
                .w_full()
                .gap(4.0)
                .center_y()
                .child(
                    picker_row(u, "menu-pick-hero", super::super::tree::tr("Hero"), f.hero.as_deref().unwrap_or(super::super::tree::tr("Any")))
                        .grow(1.0)
                        .min_w(0.0)
                        .on_press(|st: &mut State| {
                            st.browse_view.menu = None;
                            st.browse_view.from_filters = false;
                            st.browse_view.hero_picker = Some(HeroTarget::Filter);
                            st.browse_view.hero_query = TextEdit::new("");
                        }),
                )
                // Wave 4: DMM's random hero, here now that the hero shelf is gone.
                .child(super::super::w4::random_button(u));
            items = items.child(head).child(usable_row(hero_row, hero_usable)).child(menu_rule(u)).child(
                toggle_row(u, "menu-favorites", super::super::tree::tr("Favorites only"), &format_count(saved as u64), f.favorites)
                    .on_press_tx(|st: &mut State, tx: &mut Tx| {
                        ensure_favorites(st);
                        set_filters(st, Some(tx), |f| f.favorites = !f.favorites)
                    }),
            );
            let collecting = s.browse_view.tab == Tab::Collections;
            let local = f.favorites || f.for_you || f.rising || f.owned == Owned::Installed;
            let pickers = !collecting && !local;
            items = items.child(menu_rule(u)).child(usable_row(
                picker_row(
                    u,
                    "menu-pick-category",
                    super::super::tree::tr("Category"),
                    f.category.as_ref().map(|p| p.name.as_str()).unwrap_or(super::super::tree::tr("All categories")),
                )
                .on_press(|st: &mut State| open_panel(st, FilterMenu::Category)),
                pickers && s.browse_view.tab != Tab::Maps,
            ));
            let children = f.category.as_ref().and_then(|pick| {
                categories_of(s, f.section)?
                    .iter()
                    .find(|root| root.id == pick.id)
                    .filter(|root| !root.children.is_empty())
            });
            if let Some(root) = children {
                items = items.child(usable_row(
                    picker_row(
                        u,
                        "menu-pick-sub",
                        sub_noun(&root.name),
                        f.sub.as_ref().map(|p| p.name.as_str()).unwrap_or("Any"),
                    )
                    .on_press(|st: &mut State| open_panel(st, FilterMenu::Sub)),
                    pickers,
                ));
            }
            items = items
                .child(usable_row(
                    picker_row(u, "menu-pick-date", super::super::tree::tr("Date"), &date_label(f))
                        .on_press(|st: &mut State| open_panel(st, FilterMenu::Date)),
                    !collecting,
                ))
                .child(menu_rule(u));
            let mut owned = Vec::new();
            for o in Owned::ALL {
                owned.push(
                    seg_part(&format!("menu-owned-{o:?}"), super::super::tree::tr(o.short()), f.owned == o)
                        .with(move |e| e.on_press_tx(move |st: &mut State, tx: &mut Tx| set_filters(st, Some(tx), move |f| f.owned = o))),
                );
            }
            let mut mature = Vec::new();
            for m in MatureView::ALL {
                mature.push(
                    seg_part(&format!("menu-mature-{m:?}"), super::super::tree::tr(m.short()), f.mature == m)
                        .with(move |e| e.on_press_tx(move |st: &mut State, tx: &mut Tx| set_filters(st, Some(tx), move |f| f.mature = m))),
                );
            }
            let mut matching = Vec::new();
            for exclude in [false, true] {
                matching.push(
                    seg_part(if exclude { "menu-exclude" } else { "menu-include" },
                        super::super::tree::tr(if exclude { "Exclude" } else { "Include" }),
                        f.exclude == exclude,
                    )
                    .with(move |e| e.on_press_tx(move |st: &mut State, tx: &mut Tx| set_filters(st, Some(tx), move |f| f.exclude = exclude))),
                );
            }
            items = items
                .child(seg_row(u, super::super::tree::tr("Installed"), owned))
                .child(seg_row(u, super::super::tree::tr("NSFW"), mature))
                .child(seg_row(u, super::super::tree::tr("Match"), matching))
                .child(menu_rule(u))
                .child(
                    toggle_row(u, "menu-featured", super::super::tree::tr("Featured only"), "", f.featured)
                        .on_press_tx(|st: &mut State, tx: &mut Tx| set_filters(st, Some(tx), |f| f.featured = !f.featured)),
                )
                .child(
                    toggle_row(u, "menu-outdated", super::super::tree::tr("Hide outdated"), super::super::tree::tr("Before Jan 22"), f.hide_outdated).on_press_tx(
                        |st: &mut State, tx: &mut Tx| set_filters(st, Some(tx), |f| f.hide_outdated = !f.hide_outdated),
                    ),
                );
        }
        FilterMenu::Date => {
            items = items.child(menu_label(u, "Show by"));
            for field in DateField::ALL {
                items = items.child(
                    menu_item(
                        u,
                        &format!("menu-date-field-{}", field.id()),
                        None,
                        super::super::tree::tr(field.label()),
                        "",
                        f.date_field == field,
                    )
                    .on_press_tx(move |st: &mut State, tx: &mut Tx| {
                        set_filters(st, Some(tx), move |f| f.date_field = field)
                    }),
                );
            }
            items = items
                .child(el().w_full().h(1.0).my(4.0).fill(u.hair))
                .child(menu_label(u, "Window"));
            for period in BrowsePeriod::ALL {
                items = items.child(
                    menu_item(
                        u,
                        &format!("menu-date-{}", period.id()),
                        None,
                        super::super::tree::tr(period.label()),
                        "",
                        f.period == period && f.date_from == 0 && f.date_to == 0,
                    )
                    .on_press_tx(move |st: &mut State, tx: &mut Tx| {
                        set_filters(st, Some(tx), move |f| {
                            f.period = period;
                            f.date_from = 0;
                            f.date_to = 0;
                        })
                    }),
                );
            }
            let field = |label: &str, edit: &TextEdit, side: &'static str| {
                row()
                    .w(148.0)
                    .h(32.0)
                    .px(10.0)
                    .gap(6.0)
                    .center_y()
                    .radius(crate::ui::r(6.0))
                    .fill(u.field)
                    .border(1.0, u.hair)
                    .child(icon(&CLOCK, 12.0).color(u.faint).a11y_hidden())
                    .child(
                        rune::text_input(edit, SMALL)
                            .key(format!("menu-date-{side}"))
                            .label(label.to_string())
                            .single_line()
                            .grow(1.0)
                            .color(u.ink)
                            .placeholder("YYYY-MM-DD", u.faint)
                            .caret(u.accent, u.accent.alpha(0.20))
                            .on_edit(move |st: &mut State| {
                                if side == "from" {
                                    &mut st.browse_view.date_from_text
                                } else {
                                    &mut st.browse_view.date_to_text
                                }
                            }),
                    )
            };
            let from = field("From", &s.browse_view.date_from_text, "from");
            let to = field("To", &s.browse_view.date_to_text, "to");
            items = items
                .child(el().w_full().h(1.0).my(4.0).fill(u.hair))
                .child(menu_label(u, "Custom range"))
                .child(row().w_full().gap(8.0).child(from).child(to))
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .py(4.0)
                        .child(spacer())
                        .child(
                            u.action("Clear", ActionKind::Ghost)
                                .key("menu-date-clear")
                                .cursor(rune::Cursor::Pointer)
                                .on_press_tx(|st: &mut State, tx: &mut Tx| {
                                    st.browse_view.date_from_text = TextEdit::new("");
                                    st.browse_view.date_to_text = TextEdit::new("");
                                    set_filters(st, Some(tx), |f| {
                                        f.date_from = 0;
                                        f.date_to = 0;
                                        f.period = BrowsePeriod::Any;
                                    })
                                }),
                        )
                        .child(
                            u.action("Apply", ActionKind::Secondary)
                                .key("menu-date-apply")
                                .cursor(rune::Cursor::Pointer)
                                .on_press_tx(|st: &mut State, tx: &mut Tx| {
                                    let from = st.browse_view.date_from_text.text.trim().to_string();
                                    let to = st.browse_view.date_to_text.text.trim().to_string();
                                    let parsed_from = if from.is_empty() {
                                        Some(0)
                                    } else {
                                        parse_date(&from)
                                    };
                                    let parsed_to = if to.is_empty() {
                                        Some(0)
                                    } else {
                                        parse_date(&to)
                                    };
                                    let (Some(from), Some(to)) = (parsed_from, parsed_to) else {
                                        st.status = "Dates read as YYYY-MM-DD, for example 2026-01-22.".to_string();
                                        return;
                                    };
                                    if from > 0 && to > 0 && to < from {
                                        st.status = "The end of the range is before its start.".to_string();
                                        return;
                                    }
                                    set_filters(st, Some(tx), move |f| {
                                        f.date_from = from;
                                        f.date_to = to;
                                        f.period = BrowsePeriod::Any;
                                    });
                                }),
                        ),
                );
        }
        FilterMenu::View => {
            let mut layouts = Vec::new();
            for layout in Layout::ALL {
                layouts.push(
                    seg_part(&format!("menu-layout-{}", layout.id()), super::super::tree::tr(layout.label()), s.browse_view.layout == layout)
                        .with(move |e| e.on_press(move |st: &mut State| {
                            st.browse_view.layout = layout;
                            save_browse_state(st);
                        })),
                );
            }
            let mut sizes = Vec::new();
            for size in CardSize::ALL {
                sizes.push(
                    seg_part(&format!("menu-size-{}", size.id()), super::super::tree::tr(size.label()), s.browse_view.card_size == size)
                        .with(move |e| e.on_press(move |st: &mut State| {
                            st.browse_view.card_size = size;
                            save_browse_state(st);
                        })),
                );
            }
            items = items
                .child(seg_row(u, super::super::tree::tr("Layout"), layouts))
                .child(seg_row(u, super::super::tree::tr("Cards"), sizes))
                .child(menu_rule(u))
                .child(
                    toggle_row(u, "menu-paged", super::super::tree::tr("Numbered pages"), "", s.browse_view.paged).on_press(|st: &mut State| {
                        st.browse_view.paged = !st.browse_view.paged;
                        st.browse_view.auto_streak = 0;
                        save_browse_state(st);
                        if !st.demo {
                            crate::data::start_browse_fetch(st, 1);
                        }
                    }),
                )
                .child(
                    toggle_row(u, "menu-docked", super::super::tree::tr("Details beside the grid"), "", s.browse_view.docked).on_press(
                        |st: &mut State| {
                            crate::prefs::edit(st, |p| p.toggle_flag("docked_details"));
                            st.browse_view.docked = st.prefs.flag("docked_details");
                        },
                    ),
                );
            if crate::screens::browse::toolbar::tier(s) == crate::screens::browse::toolbar::Tier::D {
                items = items.child(menu_rule(u));
            }
        }
        FilterMenu::Section => {
            for tab in Tab::ALL {
                items = items.child(
                    menu_item(u, &format!("menu-section-{}", tab.id()), None, super::super::tree::tr(tab.label()), "", s.browse_view.tab == tab)
                        .on_press_tx(move |st: &mut State, tx: &mut Tx| {
                            st.browse_view.menu = None;
                            set_tab(st, Some(tx), tab);
                        }),
                );
            }
        }
        FilterMenu::Tools => {
            items = items
                .child(
                    menu_item(u, "menu-refresh", Some(icon(&icons::REFRESH_CW, 14.0).color(u.muted).a11y_hidden()), super::super::tree::tr("Refresh"), "", false)
                        .on_press_tx(|st: &mut State, tx: &mut Tx| {
                            st.browse_view.menu = None;
                            refresh(st, tx);
                        }),
                )
                .child(
                    menu_item(u, "menu-paste", Some(icon(&icons::PAPERCLIP, 14.0).color(u.muted).a11y_hidden()), super::super::tree::tr("Paste mod links"), "", false)
                        .on_press(|st: &mut State| {
                            st.browse_view.menu = None;
                            crate::screens::browse::paste::open(st);
                        }),
                );
            if crate::screens::browse::toolbar::tier(s) == crate::screens::browse::toolbar::Tier::D {
                items = items.child(
                    menu_item(u, "menu-view", Some(icon(&icons::LAYOUT_GRID, 14.0).color(u.muted).a11y_hidden()), super::super::tree::tr("View options"), "", false)
                        .on_press(|st: &mut State| st.browse_view.menu = Some(FilterMenu::View)),
                );
            }
            let sources = crate::screens::browse::sources::enabled(s);
            if !sources.is_empty() {
                items = items.child(menu_rule(u)).child(menu_label(u, "Source"));
                let current = s.browse_view.sources.url.clone();
                let choices = std::iter::once((None, "GameBanana".to_string()))
                    .chain(sources.into_iter().map(|(url, name)| (Some(url), name)));
                for (index, (url, name)) in choices.enumerate() {
                    let on = url == current;
                    items = items.child(
                        menu_item(u, &format!("menu-source-{index}"), None, &name, "", on).on_press(move |st: &mut State| {
                            st.browse_view.menu = None;
                            crate::screens::browse::sources::pick(st, url.clone());
                        }),
                    );
                }
            }
            items = items
                .child(menu_rule(u))
                .child(
                    menu_item(
                        u,
                        "menu-hidden",
                        Some(icon(&EYE_OFF, 14.0).color(u.muted).a11y_hidden()),
                        super::super::tree::tr("Hidden items"),
                        &format_count((s.browse_view.hidden_mods.len() + s.browse_view.hidden_authors.len()) as u64),
                        false,
                    )
                    .on_press(|st: &mut State| {
                        st.browse_view.panel = Some(Panel::Hidden);
                        st.browse_view.menu = None;
                    }),
                )
                .child(
                    menu_item(
                        u,
                        "menu-ignored",
                        Some(icon(&icons::REFRESH_CW, 14.0).color(u.muted).a11y_hidden()),
                        super::super::tree::tr("Ignored updates"),
                        &format_count(s.browse_view.ignored_updates.len() as u64),
                        false,
                    )
                    .on_press(|st: &mut State| {
                        st.browse_view.panel = Some(Panel::Ignored);
                        st.browse_view.menu = None;
                    }),
                )
                .child(menu_rule(u))
                .child(menu_label(u, "Preview volume"))
                .child(
                    row()
                        .w_full()
                        .px(10.0)
                        .py(6.0)
                        .gap(10.0)
                        .center_y()
                        .child(audio_slider(s, u, "browse-audio-volume"))
                        .child(
                            text(format!("{}%", (s.browse_view.audio.volume * 100.0).round() as i32))
                                .font(crate::ui::SMALL_NUM)
                                .color(u.muted)
                                .w(40.0),
                        ),
                )
                .child(menu_rule(u))
                .child(
                    row()
                        .w_full()
                        .h(32.0)
                        .pl(10.0)
                        .gap(8.0)
                        .center_y()
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .child(text("Saved catalog").font(BODY).color(u.prose))
                                .child(
                                    text(if s.browse_view.mirror_summary.is_empty() {
                                        "Not saved yet".to_string()
                                    } else {
                                        s.browse_view.mirror_summary.clone()
                                    })
                                    .font(SMALL)
                                    .color(u.muted)
                                    .truncate(),
                                ),
                        )
                        .child(
                            u.action("Save now", ActionKind::Ghost)
                                .key("menu-mirror-sync")
                                .cursor(rune::Cursor::Pointer)
                                .on_press(|st: &mut State| start_mirror_sync(st)),
                        ),
                );
        }
    }
    Some(
        col()
            .key("browse-menu")
            .role("menu")
            .w(width)
            .max_h(MENU_MAX_H)
            .fill(u.raised)
            .radius(crate::ui::r(8.0))
            .border(1.0, u.hair_strong)
            .shadow(12.0, 32.0, crate::ui::soft(Color::BLACK.alpha(0.5)))
            .anchored(crate::screens::browse::toolbar::anchor(s, menu), Side::Bottom, align, 8.0)
            .transition(crate::motion::pop(false))
            .modal(true, |st: &mut State| {
                st.browse_view.menu = None;
                st.browse_view.from_filters = false;
            })
            .on_key(|st: &mut State, ev: &KeyEvent, _| {
                if ev.key == Key::Escape {
                    let back = std::mem::take(&mut st.browse_view.from_filters);
                    st.browse_view.menu = back.then_some(FilterMenu::More);
                    true
                } else {
                    false
                }
            })
            .child(
                u.scroll_area(col()
                    .key("browse-menu-scroll")
                    .w_full()
                    .min_h(0.0)
                    .shrink()
                    .padding(4.0)
                    .scroll(ScrollSpec { stick_bottom: false })
                    .child(items)),
            ),
    )
}

/// The tallest a filter menu gets before it scrolls inside.
const MENU_MAX_H: f32 = 480.0;

/// A hairline between groups of menu rows.
pub(crate) fn menu_rule(u: &Ui) -> El {
    el().w_full().h(1.0).my(4.0).fill(u.hair)
}

/// Open a Filters sub panel (category, type, date) over the Filters menu's place.
pub(crate) fn open_panel(st: &mut State, menu: FilterMenu) {
    st.browse_view.menu = Some(menu);
    st.browse_view.from_filters = true;
    st.browse_view.menu_query = TextEdit::new("");
}

/// A row that names a choice and opens its picker: label, current value, chevron.
pub(crate) fn picker_row(u: &Ui, key: &str, label: &str, value: &str) -> El {
    row()
        .key(key.to_string())
        .w_full()
        .h(32.0)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .radius(crate::ui::r(4.0))
        .hover(u.hover)
        .press(u.press_fill())
        .focusable(true)
        .role("button")
        .label(format!("{label}: {value}"))
        .cursor(rune::Cursor::Pointer)
        .child(text(label.to_string()).font(BODY).color(u.prose).w(72.0).a11y_hidden())
        .child(text(value.to_string()).font(BODY).color(u.muted).truncate().min_w(0.0).grow(1.0).a11y_hidden())
        .child(icon(&icons::CHEVRON_RIGHT, 14.0).color(u.faint).a11y_hidden())
}

/// A menu row with a squared switch at its end, pressed as a whole.
pub(crate) fn toggle_row(u: &Ui, key: &str, label: &str, detail: &str, on: bool) -> El {
    let mut r = row()
        .key(key.to_string())
        .w_full()
        .h(32.0)
        .pl(10.0)
        .pr(4.0)
        .gap(8.0)
        .center_y()
        .radius(crate::ui::r(4.0))
        .hover(u.hover)
        .press(u.press_fill())
        .focusable(true)
        .role("switch")
        .checked(on)
        .label(label.to_string())
        .cursor(rune::Cursor::Pointer)
        .child(text(label.to_string()).font(BODY).color(u.prose).truncate().min_w(0.0).grow(1.0).a11y_hidden());
    if !detail.is_empty() {
        r = r.child(text(detail.to_string()).font(crate::ui::SMALL_NUM).color(u.muted).a11y_hidden());
    }
    r.child(u.toggle_mark(on))
}

/// One part of a menu row's segmented choice.
pub(crate) fn seg_part(key: &str, label: &str, on: bool) -> crate::ui::SegPart {
    crate::ui::SegPart::new(key.to_string(), label.to_string()).on(on)
}

/// A labelled menu row holding the shared segmented selector at 28 points, its parts in
/// equal columns.
pub(crate) fn seg_row(u: &Ui, label: &str, parts: Vec<crate::ui::SegPart>) -> El {
    row()
        .w_full()
        .h(36.0)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .child(text(label.to_string()).font(BODY).color(u.prose).w(72.0))
        .child(
            crate::ui::Segmented::new(format!("menu-seg-{label}"), label.to_string())
                .size(crate::ui::SegSize::M)
                .width(crate::ui::SegWidth::Fill)
                .parts(parts)
                .build(u)
                .grow(1.0),
        )
}

/// A row that does not apply here, greyed in place.
pub(crate) fn usable_row(e: El, on: bool) -> El {
    crate::motion::dims(if on { e } else { e.disabled(true).opacity(0.4) })
}

/// The card's right-click menu, anchored to the card itself so it never leaves the window.
pub(crate) fn context_menu(s: &State, u: &Ui) -> Option<El> {
    let id = s.browse_view.context?;
    let card = card_by_id(s, id)?;
    let url = card.profile_url.clone();
    let image = card.thumbnail_url.clone();
    let name = card.name.clone();
    let author = card.author.clone();
    let is_mod = card.model.eq_ignore_ascii_case("mod");
    let install_name = name.clone();
    let mut items = col().w_full();
    items = items
        .child(
            menu_item(u, "ctx-open", None, "Open", "", false)
                .on_press(move |st: &mut State| open_details(st, id)),
        )
        .child(
            menu_item(
                u,
                "ctx-link",
                Some(icon(&icons::COPY, 14.0).color(u.muted).a11y_hidden()),
                "Copy link",
                "",
                false,
            )
            .on_press_tx(move |st: &mut State, tx: &mut Tx| {
                tx.copy(url.clone());
                st.status = "Link copied.".to_string();
                st.browse_view.context = None;
            }),
        );
    if let Some(image) = image {
        items = items.child(
            menu_item(
                u,
                "ctx-image",
                Some(icon(&icons::COPY, 14.0).color(u.muted).a11y_hidden()),
                "Copy image link",
                "",
                false,
            )
            .on_press_tx({
                let image = image.clone();
                move |st: &mut State, tx: &mut Tx| {
                    tx.copy(image.clone());
                    st.status = "Image link copied.".to_string();
                    st.browse_view.context = None;
                }
            }),
        );
        // Wave 4: Grimoire's Copy image and Open image beside the address.
        items = items.child(
            menu_item(
                u,
                "ctx-image-more",
                Some(icon(&icons::EXTERNAL_LINK, 14.0).color(u.muted).a11y_hidden()),
                crate::screens::settings::i18n::tr("Image..."),
                "",
                false,
            )
            .on_press(move |st: &mut State| {
                st.browse_view.context = None;
                super::super::w4::open_image_menu(st, format!("browse-card-{id}"), image.clone());
            }),
        );
    }
    items = items.child(el().w_full().h(1.0).my(4.0).fill(u.hair));
    if is_mod {
        // The menu says what the card's button would do now.
        let state = super::super::quick::button(s, id);
        let label = match state {
            super::super::quick::Button::Installed => crate::screens::settings::i18n::tr("Open Installed").to_string(),
            other => other.label(),
        };
        items = items.child(
            menu_item(
                u,
                "ctx-install",
                Some(icon(&icons::DOWNLOAD, 14.0).color(u.muted).a11y_hidden()),
                &label,
                "",
                false,
            )
            .on_press(move |st: &mut State| {
                st.browse_view.context = None;
                super::super::quick::press(st, id, &install_name);
            }),
        );
    }
    items = items.child(
        menu_item(
            u,
            "ctx-hide",
            Some(icon(&EYE_OFF, 14.0).color(u.muted).a11y_hidden()),
            &if name.is_empty() {
                "Hide this mod".to_string()
            } else {
                format!("Hide {name}")
            },
            "",
            false,
        )
        .on_press(move |st: &mut State| hide_mod(st, id)),
    );
    let author_id = card.author_id;
    if author_id > 0 && !author.is_empty() {
        let view_name = author.clone();
        items = items.child(
            menu_item(
                u,
                "ctx-view-author",
                Some(icon(&icons::USER, 14.0).color(u.muted).a11y_hidden()),
                &format!("View {author}"),
                "Their page in Sigil",
                false,
            )
            .on_press_tx(move |st: &mut State, tx: &mut Tx| {
                st.browse_view.context = None;
                super::super::creator_page::open_with(st, Some(tx), author_id, view_name.clone());
            }),
        );
    }
    if !author.is_empty() {
        items = items.child(
            menu_item(
                u,
                "ctx-hide-author",
                Some(icon(&EYE_OFF, 14.0).color(u.muted).a11y_hidden()),
                &format!("Hide {author}"),
                "Every mod by this creator",
                false,
            )
            .on_press(move |st: &mut State| hide_author(st, author.clone())),
        );
    }
    Some(
        col()
            .key("browse-context")
            .role("menu")
            .w(240.0)
            .padding(4.0)
            .fill(u.raised)
            .radius(crate::ui::r(10.0))
            .border(1.0, u.hair_strong)
            .shadow(12.0, 32.0, crate::ui::soft(Color::BLACK.alpha(0.5)))
            .anchored(format!("browse-card-{id}"), Side::Bottom, Align::Start, 6.0)
            .transition(crate::motion::pop(false))
            .modal(true, |st: &mut State| st.browse_view.context = None)
            .on_key(|st: &mut State, ev: &KeyEvent, _| {
                if ev.key == Key::Escape {
                    st.browse_view.context = None;
                    true
                } else {
                    false
                }
            })
            .child(items),
    )
}

/// The 120 point preview volume control. The view menu and the status bar both draw it; they
/// move the one volume every preview plays at.
pub(crate) fn audio_slider(s: &State, u: &Ui, key: &str) -> El {
    let width = 120.0;
    let frac = s.browse_view.audio.volume.clamp(0.0, 1.0);
    let knob = 14.0;
    let track_y = 10.0;
    el().key(key.to_string())
        .w(width)
        .h(24.0)
        .focusable(true)
        .role("slider")
        .label("Preview volume")
        .cursor(rune::Cursor::Grab)
        .child(
            el().absolute(0.0, track_y)
                .w(width)
                .h(4.0)
                .radius(crate::ui::r(2.0))
                .fill(u.over.alpha(0.10))
                .a11y_hidden(),
        )
        .child(
            el().absolute(0.0, track_y)
                .w((width * frac).max(0.0))
                .motion(crate::motion::fast())
                .h(4.0)
                .radius(crate::ui::r(2.0))
                .fill(u.muted)
                .a11y_hidden(),
        )
        .child(
            el().absolute((width - knob) * frac, (24.0 - knob) / 2.0)
                .size(knob, knob)
                .motion(crate::motion::fast())
                .radius(knob / 2.0)
                .fill(Color::WHITE)
                .shadow(1.0, 3.0, Color::BLACK.alpha(0.4))
                .a11y_hidden(),
        )
        .on_drag(move |st: &mut State, d: &mut Drag, _tx: &mut Tx| {
            if d.phase == Phase::Up && d.cancelled() {
                return;
            }
            let width = if d.w > 0.0 { d.w } else { width };
            st.browse_view.audio.set_volume((d.x / width).clamp(0.0, 1.0));
            if d.phase == Phase::Up {
                save_browse_state(st);
            }
        })
}

/// The category list has not arrived: loading, or a retry after a failed read.
pub(crate) fn categories_pending(s: &State, u: &Ui, section: BrowseSection) -> El {
    if s.browse_view.categories_failed.contains(&section) {
        let lead = icon(&icons::REFRESH_CW, 14.0).color(u.muted).a11y_hidden();
        return menu_item(u, "menu-cat-retry", Some(lead), "Categories did not load", "Retry", false)
            .on_press(move |st: &mut State| {
                st.browse_view.categories_failed.retain(|s| *s != section);
                start_categories(st, section);
            });
    }
    row()
        .w_full()
        .h(32.0)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .child(icon(&icons::LOADER, 14.0).color(u.faint).a11y_hidden())
        .child(text("Loading categories").font(SMALL).color(u.faint))
}

pub(crate) fn menu_label(u: &Ui, label: &str) -> El {
    row()
        .w_full()
        .h(28.0)
        .px(10.0)
        .center_y()
        .child(text(label.to_string()).font(SMALL).color(u.faint))
}

/// One 32 point menu row: an optional icon, the label, a quiet detail and a check when it
/// is the current choice.
pub(crate) fn menu_item(
    u: &Ui,
    key: &str,
    lead: Option<El>,
    label: &str,
    detail: &str,
    on: bool,
) -> El {
    let mut r = row()
        .key(key.to_string())
        .w_full()
        .h(32.0)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .radius(crate::ui::r(6.0))
        .hover(u.hover)
        .press(u.press_fill())
        .focusable(true)
        .role("menuitemradio")
        .label(label.to_string())
        .cursor(rune::Cursor::Pointer);
    if let Some(lead) = lead {
        r = r.child(lead);
    }
    r = r.child(
        text(label.to_string())
            .font(BODY)
            .color(if on { u.ink } else { u.prose })
            .truncate()
            .min_w(0.0)
            .shrink()
            .a11y_hidden(),
    );
    r = r.child(spacer());
    if !detail.is_empty() {
        r = r.child(text(detail.to_string()).font(SMALL).color(u.faint).a11y_hidden());
    }
    if on {
        r = r.child(icon(&icons::CHECK, 14.0).color(u.ink).a11y_hidden());
    } else {
        r = r.child(el().w(14.0));
    }
    r
}

/// Which cards the rows show, in order, for `virtual_rows_version`: the same version tells
/// Rune the row keys did not change. A filter often answers with as many cards as the grid
/// showed (a full first page), so a version made of the count, the page and the search kept
/// the old rows' keys: the visible rows were never reported again (`on_visible_rows`) and the
/// new cards' pictures were never asked for (SGL-PM2Y-Y4TA). One hash of the shown ids per
/// view run, next to the filtering that made `shown`.
fn shown_cards(s: &State, shown: &[usize]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    if let Some(page) = s.browse.page.as_ref() {
        page.key.hash(&mut h);
        shown.len().hash(&mut h);
        for &index in shown {
            page.mods.get(index).map(|card| card.id).hash(&mut h);
        }
    }
    h.finish()
}

/// The grid as virtual rows of `cols` cards plus one row for the end of the catalog. Only
/// the rows near the viewport are built.
pub(crate) fn virtual_grid(s: &State, shown: Rc<Vec<usize>>, cols: usize, card_w: f32) -> El {
    let rows = shown.len().div_ceil(cols);
    // Numbered pages end with the page itself; the long feed ends with a tail row.
    let tail = usize::from(!s.browse_view.paged);
    let estimate = card_w * 9.0 / 16.0 + CARD_TEXT_H + 2.0 + GRID_GAP;
    let keys = shown.clone();
    let build = shown.clone();
    let watch = shown.clone();
    let version = (
        cols,
        shown_cards(s, &shown),
        s.browse.page.as_ref().map(|page| page.page).unwrap_or(0),
        s.browse_query.text.clone(),
        s.browse_view.hidden_mods.len(),
        s.browse_view.hidden_authors.len(),
        s.browse_view.card_size,
        s.browse_view.paged,
        // The footer picks its label and counts from the card's width.
        card_w.round() as i32,
    );
    col()
        .key("browse-rows")
        .w_full()
        .growth(GrowthSpec {
            spring: rune::GROWTH,
            edge: rune::edge::NO_MASK,
        })
        .virtual_rows(
            rows + tail,
            estimate,
            move |s: &State, i| -> Cow<'_, str> {
                if i >= rows {
                    return Cow::Borrowed("browse-tail");
                }
                let first = keys
                    .get(i * cols)
                    .and_then(|&index| s.browse.page.as_ref()?.mods.get(index))
                    .map(|card| card.id)
                    .unwrap_or(0);
                // Keyed by the first card alone: with the column count in the key every row
                // changed key at a column break, and the page scrolled by itself on resize.
                Cow::Owned(format!("browse-row-{first}"))
            },
            move |s: &State, i| {
                let u = Ui::new();
                if i >= rows {
                    return tail_row(s, &u);
                }
                let mut grid = el().w_full().equal_columns(cols).gap(GRID_GAP).pb(GRID_GAP);
                if let Some(page) = s.browse.page.as_ref() {
                    for &index in build.iter().skip(i * cols).take(cols) {
                        if let Some(card) = page.mods.get(index) {
                            grid = grid.child(card_el(s, &u, card));
                        }
                    }
                }
                grid
            },
        )
        .virtual_rows_version(version)
        .on_visible_rows(move |st: &mut State, range: Range<usize>| {
            track_visible(st, range, &watch, cols)
        })
}

/// The list layout: one row per mod, hairline separated, with the same facts as a card.
pub(crate) fn list_view(s: &State, _u: &Ui, shown: Rc<Vec<usize>>) -> El {
    let count = shown.len();
    let keys = shown.clone();
    let build = shown.clone();
    let watch = shown.clone();
    let version = (
        shown_cards(s, &shown),
        s.browse.page.as_ref().map(|page| page.page).unwrap_or(0),
        s.browse_query.text.clone(),
        s.browse_view.hidden_mods.len(),
        s.browse_view.hidden_authors.len(),
        s.browse_view.card_size,
    );
    col()
        .key("browse-list")
        .w_full()
        .growth(GrowthSpec {
            spring: rune::GROWTH,
            edge: rune::edge::NO_MASK,
        })
        .virtual_rows(
            count,
            LIST_ROW_H + 1.0,
            move |s: &State, i| -> Cow<'_, str> {
                let id = keys
                    .get(i)
                    .and_then(|&index| s.browse.page.as_ref()?.mods.get(index))
                    .map(|card| card.id)
                    .unwrap_or(0);
                Cow::Owned(format!("browse-list-row-{id}"))
            },
            move |s: &State, i| {
                let u = Ui::new();
                let Some(card) = build
                    .get(i)
                    .and_then(|&index| s.browse.page.as_ref()?.mods.get(index))
                else {
                    return el();
                };
                list_row(s, &u, card)
            },
        )
        .virtual_rows_version(version)
        .on_visible_rows(move |st: &mut State, range: Range<usize>| {
            // The list has no columns; one row is one card.
            track_visible(st, range, &watch, 1)
        })
}

/// One count column in a list row: fixed width, right aligned, tabular digits. Unknown is "-".
fn list_count(u: &Ui, key: String, glyph: &'static Icon, name: &str, value: Option<u64>) -> El {
    let words = value.map_or_else(|| "-".to_string(), card_count);
    row()
        .key(key)
        .w(LIST_COUNT_W)
        .h_full()
        .gap(4.0)
        .center_y()
        .justify_end()
        .label(format!("{name}: {words}"))
        .child(icon(glyph, 12.0).color(u.faint).a11y_hidden())
        .child(text(words).font(crate::ui::SMALL_NUM).color(u.muted).a11y_hidden())
}

const LIST_ROW_H: f32 = 64.0;
const LIST_COUNT_W: f32 = 56.0;
const LIST_AGE_W: f32 = 64.0;

/// One list row (`design/browse.md` 3.2): thumb, title over "by author · category", the three
/// counts and the age in fixed columns, the star and Install. Every row at one width has the
/// same fields in the same places.
pub(crate) fn list_row(s: &State, u: &Ui, card: &BrowseCard) -> El {
    let id = card.id;
    let nsfw = card.nsfw;
    let veil = veiled(s, id, card.nsfw);
    let age = gamebanana::relative_age(card.updated_ts, gamebanana::now_unix());
    let is_mod = card.model.eq_ignore_ascii_case("mod");
    let playing = s.browse_view.audio.playing == Some(id);
    let loading = s.browse_view.audio.loading == Some(id);
    let width = crate::screens::browse::toolbar::page_width(s);
    let state = if is_mod {
        // The row reads its own mod's state, so one install never changes another row.
        super::super::quick::button(s, id)
    } else {
        super::super::quick::Button::Install
    };
    let install = super::super::quick::button_el(
        u,
        &state,
        format!("list-install-{id}"),
        id,
        &card.name,
        super::super::quick::Size::Fill,
    );
    let install = if is_mod { install } else { install.on_press(move |st: &mut State| open_details(st, id)) };
    let status = is_mod.then(|| super::super::quick::status_line(s, u, id)).flatten();

    let saved = is_favorite(s, &card.model, id);
    let favorite = Favorite::from_card(card);
    let star = el()
        .key(format!("list-star-{id}"))
        .size(28.0, 28.0)
        .center()
        .radius(crate::ui::r(8.0))
        .hover(u.hover)
        .press(u.press_fill())
        .focusable(true)
        .role("button")
        .label(if saved { "Remove from favorites" } else { "Save to favorites" })
        .cursor(rune::Cursor::Pointer)
        .on_press(move |st: &mut State| toggle_favorite(st, favorite.clone()))
        .child(icon(if saved { &STAR_FILLED } else { &STAR }, 14.0).color(if saved { u.ink } else { u.muted }).a11y_hidden());

    let counts = row()
        .key(format!("list-counts-{id}"))
        .h(16.0)
        .gap(12.0)
        .center_y()
        .child(list_count(u, format!("list-likes-{id}"), &icons::THUMBS_UP, "Likes", Some(card.likes)))
        .child(list_count(u, format!("list-views-{id}"), &icons::EYE, "Views", Some(card.views)))
        .child(list_count(
            u,
            format!("list-downloads-{id}"),
            &icons::DOWNLOAD,
            "Downloads",
            s.browse_view.download_counts.get(&id).copied(),
        ));
    let age_color = if outdated(card) { u.amber } else { u.muted };
    let age_column = width >= 720.0;
    let counts_inline = width >= 528.0;
    let author = if card.author.is_empty() { "Unknown author".to_string() } else { card.author.clone() };
    let mut sub = format!("{author} · {}", card.category);
    if !age_column && !age.is_empty() {
        sub = format!("{sub} · {age}");
    }
    let sub_line = text(sub).font(SMALL).color(u.muted).truncate().min_w(0.0);
    let second = match status {
        Some(line) => line,
        None if counts_inline => row().w_full().h(16.0).center_y().child(sub_line),
        None => counts.clone(),
    };

    let mut line = row()
        .key(format!("browse-card-{id}"))
        .w_full()
        .h(LIST_ROW_H)
        .px(8.0)
        .gap(12.0)
        .center_y()
        .border_sides([0.0, 0.0, 1.0, 0.0], u.hair)
        .hover(u.hover)
        .press(u.press_fill())
        .focusable(true)
        .role("button")
        .label(format!("{} by {}", card.name, card.author))
        .cursor(rune::Cursor::Pointer)
        .on_hover_change(move |st: &mut State, over: bool, tx: &mut Tx| {
            if !(nsfw && crate::screens::settings::nsfw::reveal_on_hover()) {
                tx.live_only();
            }
            if over {
                st.browse_view.hovered = Some(id);
                st.browse_view.hover_since = Some((id, Instant::now()));
            } else if st.browse_view.hovered == Some(id) {
                st.browse_view.hovered = None;
                st.browse_view.hover_since = None;
            }
        })
        .on_secondary_press(move |st: &mut State, _press, _tx: &mut Tx| {
            st.browse_view.context = Some(id);
            st.browse_view.menu = None;
        })
        .on_press(move |st: &mut State| open_details(st, id))
        .child(
            el().w(96.0)
                .h(54.0)
                .radius(crate::ui::r(4.0))
                .clip_rounded(crate::ui::r(4.0))
                .fill(u.hover)
                .child(image_fill(s, format!("list-thumb-{id}"), card.thumbnail_url.as_ref(), [crate::ui::r(4.0); 4], veil)),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(160.0)
                .gap(4.0)
                .child(row().w_full().h(20.0).center_y().child(text(card.name.clone()).font(H2).color(u.ink).truncate().min_w(0.0)))
                .child(second),
        );
    if counts_inline {
        line = line.child(counts);
    }
    if age_column {
        line = line.child(
            text(age)
                .font(crate::ui::SMALL_NUM)
                .color(age_color)
                .w(LIST_AGE_W)
                .align(rune::Align::End),
        );
    }
    if let Some(url) = card.audio_url.clone() {
        line = line.child(
            el().key(format!("list-sample-{id}"))
                .size(28.0, 28.0)
                .center()
                .radius(crate::ui::r(8.0))
                .border(1.0, u.hair_strong)
                .hover(u.hover)
                .press(u.press_fill())
                .focusable(true)
                .role("button")
                .label(if playing || loading { "Stop the sample" } else { "Play the sample" })
                .cursor(rune::Cursor::Pointer)
                .on_press(move |st: &mut State| st.browse_view.audio.toggle(id, url.clone()))
                .child(
                    icon(
                        if playing { &icons::SQUARE_STOP } else if loading { &icons::LOADER } else { &icons::PLAY },
                        14.0,
                    )
                    .color(if playing || loading { u.accent } else { u.muted })
                        .a11y_hidden(),
                ),
        );
    }
    line.child(star).child(row().w(104.0).h(28.0).child(install))
}

/// The last row: a loading line while the next page reads, a retry after a failed read, or
/// nothing at the end of the catalog.
pub(crate) fn tail_row(s: &State, u: &Ui) -> El {
    let base = row()
        .key("browse-tail-row")
        .w_full()
        .h(56.0)
        .gap(8.0)
        .center();
    if s.browse.loading {
        return base
            .child(icon(&icons::LOADER, 14.0).color(u.faint).a11y_hidden())
            .child(text(super::super::tree::tr("Loading more mods")).font(SMALL).color(u.faint));
    }
    if s.browse.error.is_some() && !s.browse_view.refreshing {
        return base
            .child(icon(&icons::TRIANGLE_ALERT, 14.0).color(u.amber).a11y_hidden())
            .child(text(super::super::tree::tr("The next page did not load.")).font(SMALL).color(u.muted))
            .child(
                u.action(super::super::tree::tr("Try again"), ActionKind::Ghost)
                    .key("browse-more-retry")
                    .cursor(rune::Cursor::Pointer)
                    .on_press(load_next_page),
            );
    }
    if more_to_load(s) && s.browse_view.auto_streak >= AUTO_EMPTY_PAGES {
        return base.child(
            u.action(super::super::tree::tr("Load more"), ActionKind::Secondary)
                .key("browse-more")
                .cursor(rune::Cursor::Pointer)
                .on_press(load_more_pressed),
        );
    }
    if !more_to_load(s) {
        let f = &s.browse_view.filters;
        let end = if f.favorites || f.for_you || f.rising || f.owned == Owned::Installed {
            ""
        } else if f.active() > 0 || !s.browse_view.applied_search.is_empty() {
            "That is every match."
        } else {
            "That is the whole catalog."
        };
        return base.child(text(super::super::tree::tr(end)).font(SMALL).color(u.faint));
    }
    base
}

pub(crate) fn page_error(u: &Ui) -> El {
    row()
        .key("browse-error")
        .w_full()
        .h(40.0)
        .gap(8.0)
        .center_y()
        .border_sides([0.0, 0.0, 1.0, 0.0], u.hair)
        .child(icon(&icons::TRIANGLE_ALERT, 14.0).color(u.amber).a11y_hidden())
        .child(
            text("GameBanana did not answer. The mods below are from the last read.")
                .font(BODY)
                .color(u.muted)
                .grow(1.0),
        )
        .child(
            u.action(super::super::tree::tr("Try again"), ActionKind::Ghost)
                .key("browse-error-retry")
                .cursor(rune::Cursor::Pointer)
                .on_press_tx(refresh),
        )
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{BrowseCard, BrowsePageView};

    fn picture(id: u64) -> String {
        // A closed local port: a worker that takes it gets nothing back at once, no network.
        format!("http://127.0.0.1:9/530-90_{id}.jpg")
    }

    fn card(id: u64, hero: &str) -> BrowseCard {
        BrowseCard {
            id,
            name: format!("Mod {id}"),
            author: "someone".into(),
            category: hero.into(),
            updated_at: String::new(),
            likes: 1,
            views: 1,
            profile_url: String::new(),
            thumbnail_url: Some(picture(id)),
            version: None,
            added_ts: 0,
            updated_ts: 0,
            nsfw: false,
            model: "Mod".into(),
            audio_url: None,
            featured: false,
            comments: 0,
            author_id: 0,
            obsolete: false,
            sub_category_id: 0,
        }
    }

    /// A first page of 50 cards, all on the page: nothing more to read.
    fn page(key: u64, first: u64, hero: &str) -> BrowsePageView {
        let mods = (first..first + 50).map(|id| card(id, hero)).collect();
        BrowsePageView { key, page: 1, per_page: 50, total: 50, complete: true, page_count: 1, mods }
    }

    /// SGL-PM2Y-Y4TA: a filter answers with a full first page, as many cards as the grid showed
    /// before. The grid must still ask for the new cards' pictures; it used to keep the old
    /// rows' keys (same count, same page, same search), so the visible rows were never reported
    /// again and the cards stayed empty until a press asked for one.
    #[test]
    fn a_new_grid_with_as_many_cards_asks_for_its_pictures() {
        let _globals = crate::ui::test_globals();
        let mut st = State::default();
        st.screen = Screen::Browse;
        st.browse_view.tab = Tab::Mods;
        st.browse_view.filters.sub = Some(Pick { id: 33311, name: "Haze".into() });
        st.browse.page = Some(page(1, 1_000, "Haze"));
        let mut rt = rune::Runtime::new(st, crate::app::view, (1360.0, 860.0), rune::Env::new(true, 1.0));
        for _ in 0..4 {
            rt.frame(1.0 / 60.0);
        }
        assert!(rt.state.thumb_crew.is_queued(&picture(1_000)), "the first grid asks for its pictures");

        rt.update(|s, _| {
            s.browse_view.filters.sub = Some(Pick { id: 33312, name: "Venator".into() });
            s.browse.page = Some(page(2, 5_000, "Venator"));
        });
        for _ in 0..4 {
            rt.frame(1.0 / 60.0);
        }
        assert!(rt.state.thumb_crew.is_queued(&picture(5_000)), "the filtered grid asks for its pictures");
    }
}
