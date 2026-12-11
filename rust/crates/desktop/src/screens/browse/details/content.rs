//! Files, creator, changelog and comments for the mod details.

use super::*;

pub(crate) fn files_section(s: &State, u: &Ui, d: &Details, profile: &ModProfile) -> El {
    // Wave 4: the slots this mod is installed in, each with Delete (Grimoire).
    let copies = super::super::w4::installed_copies(s, u, d);
    let mut c = col().w_full().gap(8.0);
    let alone = profile.files.len() == 1 && copies.is_none() && profile.archived_files.is_empty();
    if !alone {
        c = c.child(section_head(
            u,
            None,
            "Files",
            (profile.files.len() > 1).then_some(profile.files.len() as u64),
        ));
    }
    if profile.files.is_empty() {
        c = c.child(
            text(super::super::tree::tr("This mod has no downloadable files."))
                .font(BODY)
                .color(u.muted),
        );
    }
    if let Some(copies) = copies {
        c = c.child(copies);
    }
    // With one file the Install block above already says it all.
    let only = profile.files.len() == 1;
    if !only {
        let rows = profile.files.iter().map(|file| file_card(s, u, d, file, only)).collect();
        c = c.child(file_list(rows, u));
    }
    if !profile.archived_files.is_empty() {
        let open = d.archived_open;
        c = c.child(
            row()
                .key("details-archived")
                .w_full()
                .h(32.0)
                .px(4.0)
                .gap(8.0)
                .center_y()
                .focusable(true)
                .role("button")
                .label("Archived files")
                .cursor(rune::Cursor::Pointer)
                .on_press(|st: &mut State| {
                    if let Some(details) = st.browse_view.details.as_mut() {
                        details.archived_open = !details.archived_open;
                    }
                })
                .child(
                    icon(
                        if open {
                            &icons::CHEVRON_DOWN
                        } else {
                            &icons::CHEVRON_RIGHT
                        },
                        16.0,
                    )
                    .color(u.muted)
                    .a11y_hidden(),
                )
                .child(text(super::super::tree::tr("Archived files")).font(BODY_MED).color(u.muted))
                .child(spacer())
                .child(
                    text(profile.archived_files.len().to_string())
                        .font(SMALL)
                        .color(u.faint),
                ),
        );
        if open {
            let rows = profile.archived_files.iter().map(|file| file_card(s, u, d, file, false)).collect();
            c = c.child(file_list(rows, u));
        }
    }
    c
}

/// One file row: what it is (its description, or its archive name) in full, wrapping over as
/// many lines as it needs, since that is what tells a mod's variants apart; then size,
/// downloads and date in one quiet line; then the archive name when it says something the
/// description does not. Its own Install sits at the right and never narrows the text to a
/// column. Rows share one bordered list.
pub(crate) fn file_card(s: &State, u: &Ui, d: &Details, file: &ModFile, _only: bool) -> El {
    let described = !file.description.trim().is_empty();
    let lead = if described { file.description.trim().to_string() } else { file.name.clone() };
    let downloads = crate::screens::settings::i18n::fill(super::super::tree::tr(if file.downloads == 1 { "{} download" } else { "{} downloads" }), &[&group_digits(file.downloads)]);
    let date = (file.added_ts > 0).then(|| crate::prefs::show_local_date(file.added_ts));
    // The mod's own title heads the details, so its words count as said too.
    let archive = (described && archive_adds(&file.name, &format!("{lead} {}", d.name))).then(|| file.name.clone());
    // This file's own state while it installs; the press installs it at once.
    let install = match d.profile.as_ref() {
        Some(profile) => super::super::replace::file_actions(s, u, d, profile, file),
        None => el(),
    };
    let dot = || text("·").font(SMALL).color(u.faint);
    row()
        .key(format!("file-{}", file.id))
        .w_full()
        .px(12.0)
        .py(10.0)
        .gap(12.0)
        .center_y()
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(3.0)
                .child(
                    text(lead)
                        .font(BODY_MED)
                        .color(if file.archived { u.muted } else { u.ink })
                        .wrap_anywhere()
                        .w_full(),
                )
                // Size, the download count as a glyph and a number, and the date: short, so
                // it fits beside nothing and is never what is cut.
                .child(
                    row()
                        .w_full()
                        .h(16.0)
                        .gap(4.0)
                        .center_y()
                        .child(text(crate::model::format_size(file.size_bytes)).font(crate::ui::SMALL_NUM).color(u.muted))
                        .child(dot())
                        .child(row().gap(3.0).center_y().label(downloads).child(icon(&icons::DOWNLOAD, 12.0).color(u.faint).a11y_hidden()).child(text(card_count(file.downloads)).font(crate::ui::SMALL_NUM).color(u.muted).a11y_hidden()))
                        .children(date.as_ref().map(|_| dot()))
                        .children(date.map(|date| text(date).font(crate::ui::SMALL_NUM).color(u.muted))),
                )
                .children(archive.map(|name| {
                    text(name).font(SMALL).color(u.faint).wrap_anywhere().w_full()
                })),
        )
        .child(install)
}

/// Whether a file's archive name says anything its description does not. GameBanana names an
/// upload after the archive the creator sent, lower-cased with a short hash added
/// (`holliday_duststorm_ranger_7670a.rar`), so it often only repeats the description; when it
/// does, the row leaves it out.
pub(crate) fn archive_adds(archive: &str, description: &str) -> bool {
    fn words(text: &str) -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(|w| {
                let w = w.to_lowercase();
                // "colors" repeats "color".
                w.strip_suffix('s').filter(|stem| stem.len() > 2).map(str::to_string).unwrap_or(w)
            })
            .collect()
    }
    let stem = match archive.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && ext.len() <= 4 => stem,
        _ => archive,
    };
    let mut parts = words(stem);
    // The hash GameBanana adds on a name clash: five hex characters at the end.
    if parts.len() > 1 && parts.last().is_some_and(|w| w.len() == 5 && w.chars().all(|c| c.is_ascii_hexdigit())) {
        parts.pop();
    }
    let known = words(description);
    let joined: String = known.concat();
    parts.iter().any(|part| !known.contains(part) && !joined.contains(part.as_str()))
}

/// Rows in one bordered list with hairlines between them.
fn file_list(rows: Vec<El>, u: &Ui) -> El {
    let mut list = col()
        .key("details-file-list")
        .w_full()
        .radius(crate::ui::r(8.0))
        .clip_rounded(crate::ui::r(8.0))
        .border(1.0, u.hair);
    for (i, row) in rows.into_iter().enumerate() {
        list = list.child(if i == 0 { row } else { row.border_sides([1.0, 0.0, 0.0, 0.0], u.hair) });
    }
    list
}

/// The creator box: one press target (avatar, full name, one line of facts) that opens the
/// creator's page in Browse, with Open on GameBanana and Hide creator as quiet icon buttons
/// at the row's right edge. Support and contact links sit under it.
pub(crate) fn artist_card(s: &State, u: &Ui, member: &ModMember, fallback: &str) -> El {
    let name = if member.name.is_empty() {
        fallback.to_string()
    } else {
        member.name.clone()
    };
    let url = member.profile_url.clone();
    let author = fallback.to_string();
    let id = member.id;
    let hidden = author_hidden(s, &author);
    let facts = super::super::creator_page::facts_line(s, id);
    let open_name = name.clone();
    // The whole identity is the press: View creator.
    let mut who = row()
        .key("details-artist-link")
        .grow(1.0)
        .min_w(0.0)
        .py(4.0)
        .px(4.0)
        .ml(-4.0)
        .gap(12.0)
        .center_y()
        .radius(crate::ui::r(8.0))
        .child(avatar(s, u, Some(member), &name, 40.0))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                // Two lines before anything is cut; the tooltip always has the whole name.
                .child(
                    text(name.clone())
                        // A long name steps down a size before it would ever be cut.
                        .font(if name.chars().count() > 24 { TextStyle::new(13.0, 620.0).lh(17.0) } else { TextStyle::new(15.0, 620.0).lh(20.0) })
                        .color(u.ink)
                        .max_lines(2)
                        .wrap_anywhere()
                        .w_full()
                        .help(name.clone()),
                )
                .child(text(facts).font(SMALL).color(u.muted).truncate().w_full()),
        );
    if id > 0 {
        who = who
            .hover(u.hover)
            .press(u.press_fill())
            .focusable(true)
            .role("link")
            .label(format!("View {name}'s mods in Sigil"))
            .cursor(rune::Cursor::Pointer)
            .on_press_tx(move |st: &mut State, tx: &mut Tx| {
                super::super::creator_page::open_with(st, Some(tx), id, open_name.clone());
            })
            .child(icon(&icons::CHEVRON_RIGHT, 16.0).color(u.faint).a11y_hidden());
    }
    let mut actions = row().gap(2.0).center_y();
    if !url.is_empty() {
        actions = actions.child(
            u.icon_button(&icons::EXTERNAL_LINK, "Open on GameBanana")
                .key("details-artist-gamebanana")
                .cursor(rune::Cursor::Pointer)
                .on_press_tx(move |st: &mut State, tx: &mut Tx| open_url(st, tx, &url)),
        );
    }
    if !author.is_empty() {
        actions = actions.child(if hidden {
            u.icon_button(&icons::EYE, "Show this creator again")
                .key("details-unhide-artist")
                .cursor(rune::Cursor::Pointer)
                .on_press(move |st: &mut State| unhide_author(st, &author))
        } else {
            u.icon_button(&EYE_OFF, "Hide creator")
                .key("details-hide-artist")
                .cursor(rune::Cursor::Pointer)
                .on_press(move |st: &mut State| hide_author(st, author.clone()))
        });
    }
    let mut card = col()
        .key("details-artist")
        .w_full()
        .padding(8.0)
        .pl(12.0)
        .gap(4.0)
        .radius(crate::ui::r(8.0))
        .fill(Color::WHITE.alpha(0.02))
        .border(1.0, u.hair_strong)
        .child(row().w_full().gap(4.0).center_y().child(who).child(actions));
    let links = super::super::w4::author_links(s, u, id);
    if !member.donations.is_empty() || links.is_some() {
        card = card.child(
            col()
                .w_full()
                .pb(4.0)
                .children((!member.donations.is_empty()).then(|| donation_row(u, member)))
                .children(links),
        );
    }
    card
}

/// A creator's donation links, as small buttons under their name.
pub(crate) fn donation_row(u: &Ui, member: &ModMember) -> El {
    let mut r = row().w_full().gap(6.0).mt(4.0).flex_wrap();
    for link in &member.donations {
        let url = link.url.clone();
        r = r.child(
            row()
                .key(format!("details-donation-{}", link.title))
                .h(26.0)
                .px(10.0)
                .center_y()
                .radius(crate::ui::r(13.0))
                .fill(u.over.alpha(0.05))
                .border(1.0, u.hair_strong)
                .hover(u.hover)
                .press(u.press_fill())
                .focusable(true)
                .role("link")
                .label(format!("Support the creator on {}", link.title))
                .cursor(rune::Cursor::Pointer)
                .on_press_tx(move |st: &mut State, tx: &mut Tx| open_url(st, tx, &url))
                .child(
                    text(link.title.clone())
                        .font(SMALL)
                        .color(u.prose),
                ),
        );
    }
    r
}

pub(crate) fn note_box(u: &Ui, message: &str) -> El {    row()
        .w_full()
        .px(12.0)
        .py(8.0)
        .radius(crate::ui::r(8.0))
        .fill(Color::WHITE.alpha(0.025))
        .border(1.0, u.hair_strong)
        .child(text(message.to_string()).font(BODY).color(u.muted))
}

pub(crate) fn update_title(update: &ModUpdate) -> String {
    match (&update.version, update.title.is_empty()) {
        (Some(version), false) => format!("{} - {}", version_label(version), update.title),
        (Some(version), true) => version_label(version),
        (None, _) => update.title.clone(),
    }
}

pub(crate) fn version_label(version: &str) -> String {
    if version.starts_with(['v', 'V']) {
        version.to_string()
    } else {
        format!("v{version}")
    }
}

/// Change log entries shown before Show all.
pub(crate) const CHANGES_SHOWN: usize = 2;
/// Comments shown before Show more.
pub(crate) const COMMENTS_SHOWN: usize = 3;

/// The change log: the latest entries, each opening to its notes, and Show all for the rest.
/// Nothing at all when the mod never posted an update.
pub(crate) fn changelog_section(u: &Ui, d: &Details, profile: &ModProfile) -> Option<El> {
    let all = d.changelog_open;
    let total = match &d.updates {
        Some(Ok(updates)) => updates.total as u64,
        _ => profile.updates_count,
    };
    let mut c = col().key("details-changelog").w_full().gap(8.0);
    if matches!(&d.updates, Some(Ok(updates)) if updates.items.is_empty()) || (d.updates.is_none() && total == 0) {
        return None;
    }
    c = c.child(section_head(u, Some(&icons::REFRESH_CW), "Changelog", Some(total)));
    match &d.updates {
        None => {
            c = c.child(el().w_full().h(44.0).radius(crate::ui::r(8.0)).fill(u.hover));
        }
        Some(Err(_)) => c = c.child(note_box(u, "The changelog could not be loaded.")),
        Some(Ok(updates)) => {
            let shown = if all { updates.items.len() } else { updates.items.len().min(CHANGES_SHOWN) };
            for update in &updates.items[..shown] {
                c = c.child(update_card(u, d, update));
            }
            let hidden = updates.total.saturating_sub(shown);
            if !all && hidden > 0 {
                c = c.child(
                    super::show_toggle(u, "details-changelog-all", &format!("Show all {}", updates.total), false).on_press(|st: &mut State| {
                        if let Some(details) = st.browse_view.details.as_mut() {
                            details.changelog_open = true;
                        }
                    }),
                );
            } else if all && updates.items.len() < updates.total {
                c = c.child(
                    super::show_toggle(u, "details-more-updates", &format!("Show more changes ({})", hidden), false)
                        .on_press(load_more_updates),
                );
            }
        }
    }
    Some(c)
}

pub(crate) fn update_card(u: &Ui, d: &Details, update: &ModUpdate) -> El {
    let has_body = !update.changes.is_empty() || !update.text.is_empty();
    let open = has_body && d.open_updates.contains(&update.id);
    let id = update.id;
    let mut head = row()
        .key(format!("update-{id}"))
        .w_full()
        .px(12.0)
        .py(10.0)
        .gap(8.0)
        .center_y()
        .child(if has_body {
            icon(
                if open {
                    &icons::CHEVRON_DOWN
                } else {
                    &icons::CHEVRON_RIGHT
                },
                16.0,
            )
            .color(u.muted)
            .a11y_hidden()
        } else {
            el().size(16.0, 16.0)
        })
        .child(
            text(update_title(update))
                .font(BODY_MED)
                .color(u.ink)
                .truncate()
                .min_w(0.0)
                .shrink(),
        );
    if !update.changes.is_empty() {
        head = head.child(
            row()
                .h(18.0)
                .px(6.0)
                .center()
                .radius(crate::ui::r(9.0))
                .fill(Color::WHITE.alpha(0.06))
                .child(
                    text(update.changes.len().to_string())
                        .font(SMALL)
                        .color(u.muted),
                ),
        );
    }
    head = head.child(spacer());
    if update.added_ts > 0 {
        head = head.child(
            row()
                .gap(4.0)
                .center_y()
                .child(icon(&CLOCK, 12.0).color(u.faint).a11y_hidden())
                .child(
                    text(crate::prefs::show_local_date(update.added_ts))
                        .font(SMALL)
                        .color(u.faint),
                ),
        );
    }
    if has_body {
        head = head
            .hover(u.hover)
            .press(u.press_fill())
            .focusable(true)
            .role("button")
            .label(update_title(update))
            .cursor(rune::Cursor::Pointer)
            .on_press(move |st: &mut State| {
                if let Some(details) = st.browse_view.details.as_mut()
                    && !details.open_updates.remove(&id)
                {
                    details.open_updates.insert(id);
                }
            });
    }
    let mut card = col()
        .w_full()
        .radius(crate::ui::r(8.0))
        .fill(Color::WHITE.alpha(0.025))
        .border(1.0, u.hair_strong)
        .clip_rounded(crate::ui::r(8.0))
        .child(head);
    if open {
        let mut body = col()
            .w_full()
            .px(12.0)
            .py(10.0)
            .gap(6.0)
            .border_sides([1.0, 0.0, 0.0, 0.0], u.hair);
        if update.changes.is_empty() {
            body = body.child(text(update.text.clone()).font(BODY).color(u.prose).wrap());
        } else {
            for (label, line) in &update.changes {
                let mut r = row().w_full().gap(8.0).items_start();
                if !label.is_empty() {
                    r = r.child(
                        row()
                            .h(18.0)
                            .px(6.0)
                            .mt(1.0)
                            .center()
                            .radius(crate::ui::r(4.0))
                            .border(1.0, u.hair_strong)
                            .child(text(label.to_uppercase()).font(MICRO_CAPS).color(u.muted)),
                    );
                }
                body = body.child(r.child(
                    text(line.clone())
                        .font(BODY)
                        .color(u.prose)
                        .wrap()
                        .grow(1.0)
                        .min_w(0.0),
                ));
            }
        }
        card = card.child(body);
    }
    card
}

pub(crate) fn comments_section(s: &State, u: &Ui, d: &Details, profile: &ModProfile) -> El {
    let (total, shown) = match &d.comments {
        Some(Ok(comments)) => (
            comments.total as u64,
            if d.comments_all { comments.items.len() } else { comments.items.len().min(COMMENTS_SHOWN) } as u64,
        ),
        _ => (profile.post_count, 0),
    };
    let mut head = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(section_head(u, Some(&icons::MESSAGE_SQUARE), "Comments", Some(total)))
        .child(spacer());
    if shown > 0 && total > shown {
        head = head.child(
            text(format!("Showing {shown} of {total}"))
                .font(SMALL)
                .color(u.faint),
        );
    }
    let mut c = col().w_full().gap(8.0).child(head);
    match &d.comments {
        None => {
            c = c.child(el().w_full().h(64.0).radius(crate::ui::r(8.0)).fill(u.hover));
        }
        Some(Err(_)) => c = c.child(note_box(u, "Comments could not be loaded.")),
        Some(Ok(comments)) if comments.items.is_empty() => {
            c = c.child(
                row()
                    .w_full()
                    .px(12.0)
                    .py(16.0)
                    .gap(12.0)
                    .center_y()
                    .radius(crate::ui::r(8.0))
                    .fill(Color::WHITE.alpha(0.015))
                    .border(1.0, u.hair_strong)
                    .child(icon(&icons::MESSAGE_SQUARE, 16.0).color(u.faint).a11y_hidden())
                    .child(text("No comments yet").font(BODY).color(u.muted)),
            );
        }
        Some(Ok(comments)) => {
            let mut list = col()
                .w_full()
                .radius(crate::ui::r(8.0))
                .fill(Color::WHITE.alpha(0.015))
                .border(1.0, u.hair_strong);
            let shown = if d.comments_all { comments.items.len() } else { comments.items.len().min(COMMENTS_SHOWN) };
            let last = shown.saturating_sub(1);
            for (i, comment) in comments.items[..shown].iter().enumerate() {
                let mut item = row()
                    .key(format!("comment-{}", comment.id))
                    .w_full()
                    .px(12.0)
                    .py(12.0)
                    .gap(12.0)
                    .items_start()
                    .child(avatar(s, u, Some(&comment.poster), &comment.poster.name, 32.0))
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(4.0)
                            .child(
                                row()
                                    .w_full()
                                    .gap(8.0)
                                    .center_y()
                                    .child(
                                        text(comment.poster.name.clone())
                                            .font(BODY_MED)
                                            .color(u.ink)
                                            .truncate()
                                            .min_w(0.0)
                                            .shrink(),
                                    )
                                    .child(icon(&CLOCK, 12.0).color(u.faint).a11y_hidden())
                                    .child(
                                        text(crate::prefs::show_local_date(comment.added_ts))
                                            .font(SMALL)
                                            .color(u.faint),
                                    ),
                            )
                            .child(
                                text(comment.text.clone())
                                    .font(BODY)
                                    .color(u.prose)
                                    .wrap()
                                    .selectable(true),
                            ),
                    );
                if i < last {
                    item = item.border_sides([0.0, 0.0, 1.0, 0.0], u.hair);
                }
                list = list.child(item);
            }
            c = c.child(list);
            let rest = comments.total.saturating_sub(shown);
            if rest > 0 {
                let label = format!("Show more comments ({rest})");
                c = c.child(if shown < comments.items.len() {
                    // The page already holds more: show them, then read on from there.
                    super::show_toggle(u, "details-more-comments", &label, false).on_press(|st: &mut State| {
                        if let Some(details) = st.browse_view.details.as_mut() {
                            details.comments_all = true;
                        }
                    })
                } else {
                    super::show_toggle(u, "details-more-comments", &label, false).on_press(load_more_comments)
                });
            }
        }
    }
    c
}


#[cfg(test)]
mod tests {
    use super::archive_adds;

    /// SGL-S4MS-LQMD: "Holliday Remodel" (GameBanana 656006) names its variants only in the
    /// file descriptions; the archive name after them was cut to "h..." in the Files list.
    #[test]
    fn an_archive_name_shows_only_when_it_says_more_than_the_description() {
        let title = "Holliday Remodel";
        let said = |description: &str| format!("{description} {title}");
        // It only repeats the description and the mod's title (and a clash hash): left out.
        assert!(!archive_adds("holliday_duststorm_ranger_7670a.rar", &said("Duststorm Ranger color scheme")));
        assert!(!archive_adds("holliday_winter_frontier_fddd1.rar", &said("Winter Frontier color scheme")));
        assert!(!archive_adds("kurumi_over_paradox_spiritdress_7bd80.zip", "Spirit Dress Kurumi Tokisaki over Paradox"));
        // "basic" is nowhere else on the row: shown on its own line.
        assert!(archive_adds("holliday_basic_colors_791e6.rar", &said("Original Holliday color scheme")));
        assert!(archive_adds("holliday_v2_no_hat.7z", &said("Holliday without the hat")));
    }
}
