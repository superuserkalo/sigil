//! The shared parts every page builds from: slot and block shapes, the select thumb, the
//! slider, the checkbox, the progress bar, the busy mark, skeletons, pictures, chips and tags,
//! notices, rolling counts and the disabled look. One build each, so a page never draws its
//! own (`parts_tests` keeps screens from adding copies).
//!
//! The grammar (`.scratch/design/app-feel/spec.md` 3): a slot is a recess, darker than the
//! surface it sits in, that never moves; a block is a solid piece, lighter than the page, that
//! is pressed and slides. Green means on (only the switch track); ember means go (the one
//! primary action, progress fill, focus). A checked box is selected, not on, so it is ink.

use rune::{Color, El, Icon, SurfaceFit, TextStyle, col, el, icon, row, text};

use super::{BODY, BODY_MED, CONTROL_M, SMALL, Tone, Ui, r_block, r_slot, switch_knob};

/// The slider's height, track and knob.
pub const SLIDER_H: f32 = 24.0;
const SLIDER_TRACK: f32 = 8.0;
const SLIDER_FILL: f32 = 4.0;
const KNOB: (f32, f32) = (12.0, 16.0);

/// The checkbox's side and its tick.
pub const CHECKBOX: f32 = 16.0;
const TICK: f32 = 12.0;

// Most of these land in the page runs (B to F); run G drops this allow once each is used.
#[allow(dead_code)]
impl Ui {
    /// `e` as a block: the block fill, its top edge light (a `hair_strong` border on a light
    /// theme) and the block corner. For a custom pressable piece; buttons, chips and select
    /// boxes come from their own builders.
    pub fn as_block(&self, e: El) -> El {
        self.block_lit(e.fill(self.block).radius(r_block()))
    }

    /// A block's edge on `e`: the 1 point light on its top on a dark theme, a `hair_strong`
    /// border on a light one.
    pub fn block_lit(&self, e: El) -> El {
        if self.light {
            e.border(1.0, self.hair_strong)
        } else {
            e.border_sides([1.0, 0.0, 0.0, 0.0], self.block_edge)
        }
    }

    /// `e` as a slot: the slot fill and corner, and a `hair` line only where the slot is the
    /// page colour itself (Black, whose page is already 0).
    pub fn as_slot(&self, e: El) -> El {
        let e = e.fill(self.slot).radius(r_slot());
        match self.slot_line() {
            Some(line) => e.border(1.0, line),
            None => e,
        }
    }

    /// The line a slot needs to read at all: only when it is (nearly) the page colour.
    pub fn slot_line(&self) -> Option<Color> {
        let (a, b) = (self.slot.luminance(), self.bg.alpha(1.0).luminance());
        ((a - b).abs() < 0.002).then_some(self.hair)
    }

    /// Anything pressable that is a block up to 200 points wide (a tile, a swatch): hover and
    /// press fills, the hand cursor, and it sinks while pressed (`motion::sinks`).
    pub fn pressable_block(&self, e: El) -> El {
        self.pressable(crate::motion::sinks(e))
    }

    /// A pressable card or tile wider than 200 points: as `pressable_block`, sinking less.
    pub fn pressable_card(&self, e: El) -> El {
        self.pressable(crate::motion::sinks_card(e))
    }

    /// The selection of a vertical one-of-N list (the sidebar, Settings' sections, a category
    /// list): one block placed `top` points down its list, `height` high, full width, sliding
    /// to a new pick on `motion::slide`. Add it as the list's first child so every label paints
    /// over it; the rows keep their hover wash and the selected row has no fill of its own.
    /// `key` ends in `-thumb`, so the motion guards know it slides.
    pub fn select_thumb(&self, key: &str, top: f32, height: f32) -> El {
        debug_assert!(key.ends_with("-thumb"), "a select thumb's key ends in -thumb: {key}");
        crate::motion::slides(
            self.as_block(el().key(key.to_string()).pin(Some(0.0), Some(top), Some(0.0), None).h(height))
                .a11y_hidden(),
            crate::motion::slide(),
        )
    }

    /// The slider: 24 high, an 8 point slot track, a 4 point `muted` fill inside it and a 12 by
    /// 16 block knob in the switch knob's colour, square, no shadow. `frac` is 0 to 1. The
    /// caller attaches `on_drag` (a drag lands the knob under the hand) and `on_key` (a key step
    /// moves it on `motion::fast`). Focusable, role slider, the grab cursor.
    pub fn slider(&self, key: &str, label: &str, frac: f32, width: f32) -> El {
        let frac = if frac.is_finite() { frac.clamp(0.0, 1.0) } else { 0.0 };
        let track_y = (SLIDER_H - SLIDER_TRACK) / 2.0;
        let inset = (SLIDER_TRACK - SLIDER_FILL) / 2.0;
        let mut track = el()
            .absolute(0.0, track_y)
            .w(width)
            .h(SLIDER_TRACK)
            .fill(self.slot)
            .radius(r_block())
            .a11y_hidden();
        if let Some(line) = self.slot_line() {
            track = track.border(1.0, line);
        }
        el().key(key.to_string())
            .w(width)
            .h(SLIDER_H)
            .focusable(true)
            .role("slider")
            .label(label.to_string())
            .cursor(rune::Cursor::Grab)
            .child(track)
            .child(
                el().absolute(inset, track_y + inset)
                    .w((width * frac - inset).max(0.0))
                    .h(SLIDER_FILL)
                    .radius(1.0)
                    .fill(self.muted)
                    .motion(crate::motion::fast())
                    .a11y_hidden(),
            )
            .child(
                el().absolute((width - KNOB.0) * frac, (SLIDER_H - KNOB.1) / 2.0)
                    .size(KNOB.0, KNOB.1)
                    .radius(r_block())
                    .fill(switch_knob())
                    .motion(crate::motion::fast())
                    .a11y_hidden(),
            )
    }

    /// A slider that stops on `stops` places (a tier scale): the slider at stop `at`, with a 2
    /// point mark in the track at every stop.
    pub fn slider_stepped(&self, key: &str, label: &str, stops: usize, at: usize, width: f32) -> El {
        let last = stops.saturating_sub(1).max(1) as f32;
        let mut e = self.slider(key, label, at.min(stops.saturating_sub(1)) as f32 / last, width);
        let track_y = (SLIDER_H - SLIDER_TRACK) / 2.0;
        for stop in 0..stops {
            let x = (width - KNOB.0) * stop as f32 / last + KNOB.0 / 2.0 - 1.0;
            e = e.child(
                el().absolute(x, track_y + 2.0)
                    .size(2.0, SLIDER_TRACK - 4.0)
                    .fill(self.hair_strong)
                    .a11y_hidden(),
            );
        }
        e
    }

    /// The checkbox's look, 16 square. Off: a slot with a `hair_strong` line. On: an `ink`
    /// block with a 12 point tick in the page colour that grows in from 80 percent on
    /// `motion::slide`. Selected, not on: never ember, never green. The press belongs to the
    /// row or card around it (`check_row`), or the caller's own.
    pub fn checkbox(&self, on: bool) -> El {
        self.checkbox_tone(on, self.ink, &crate::icons::CHECK)
    }

    /// `checkbox` in another colour and glyph when on (Regions' blocked mark: rose, an X).
    pub fn checkbox_tone(&self, on: bool, tone: Color, glyph: &'static Icon) -> El {
        let mark = el().size(CHECKBOX, CHECKBOX).center().radius(r_block()).a11y_hidden();
        if on {
            mark.fill(tone).child(
                icon(glyph, TICK)
                    .key("check-tick")
                    .color(self.bg.alpha(1.0))
                    .transition(crate::motion::tick_in())
                    .a11y_hidden(),
            )
        } else {
            mark.fill(self.slot).border(1.0, self.hair_strong)
        }
    }

    /// The checkbox over a picture (a card's selection mark): a 45 percent black backing with
    /// an 80 percent white line when off; white with a black tick when on.
    pub fn checkbox_on_image(&self, on: bool) -> El {
        let mark = el().size(CHECKBOX, CHECKBOX).center().radius(r_block()).a11y_hidden();
        if on {
            mark.fill(Color::WHITE).child(
                icon(&crate::icons::CHECK, TICK)
                    .key("check-tick")
                    .color(Color::BLACK)
                    .transition(crate::motion::tick_in())
                    .a11y_hidden(),
            )
        } else {
            mark.fill(Color::BLACK.alpha(0.45)).border(1.0, Color::WHITE.alpha(0.8))
        }
    }

    /// A row that is a checkbox: the box and its label (`BODY` `prose`), 32 high, the row's
    /// hover and press, role checkbox, focusable. The caller adds the press.
    pub fn check_row(&self, key: &str, label: &str, on: bool) -> El {
        self.pressable(
            row()
                .key(key.to_string())
                .h(super::CONTROL_L)
                .gap(8.0)
                .px(4.0)
                .center_y()
                .radius(r_block())
                .child(self.checkbox(on))
                .child(text(label.to_string()).font(BODY).color(self.prose).truncate().min_w(0.0).a11y_hidden()),
        )
        .role("checkbox")
        .label(label.to_string())
        .checked(on)
        .focusable(true)
    }

    /// A one-of-N menu row's trailing tick: a 14 point check in `muted` on the picked row, an
    /// empty slot of the same width on the others, so labels never move. A pick, not a
    /// checkbox: menus that hold several on/off rows use `checkbox`.
    pub fn menu_tick(&self, on: bool) -> El {
        let slot = row().w(14.0).h(14.0).center().a11y_hidden();
        if on { slot.child(icon(&crate::icons::CHECK, 14.0).color(self.muted).a11y_hidden()) } else { slot }
    }

    /// The progress bar: a 4 point slot track and an ember fill, `frac` of it. The fill eases on
    /// `fast` in a commit the player caused and lands in a poll's. For unknown progress, put
    /// the busy mark beside the label instead.
    pub fn progress(&self, frac: f32) -> El {
        let frac = if frac.is_finite() { frac.clamp(0.0, 1.0) } else { 0.0 };
        row()
            .w_full()
            .h(4.0)
            .radius(1.0)
            .fill(self.slot)
            .clip_rounded(1.0)
            .role("progressbar")
            .child(
                el().h_full()
                    .w_frac(frac)
                    .fill(self.accent)
                    .motion(crate::motion::fast())
                    .a11y_hidden(),
            )
    }

    /// The busy mark, in place of a still loader glyph: three 4 point blocks in a 16 point box,
    /// `muted`, pulsing in a wave (`motion::busy`). Under reduced motion it stands still at 60
    /// percent. It draws frames while mounted, so mount it only while work runs.
    pub fn busy(&self) -> El {
        let reduced = crate::motion::reduced();
        let mut mark = row()
            .size(16.0, 16.0)
            .gap(2.0)
            .center()
            .role("progressbar")
            .label("Working");
        for (n, delay) in [0.0, 0.12, 0.24].into_iter().enumerate() {
            let mut b = el().key(format!("busy-{n}")).size(4.0, 4.0).fill(self.muted).a11y_hidden();
            if let Some(spec) = crate::motion::busy(delay) {
                b = b.looping(spec);
            }
            mark = mark.child(b);
        }
        if reduced { mark.opacity(0.6) } else { mark }
    }

    /// `icon_action` while its job runs: the busy mark in the icon's place, so the button keeps
    /// its box and its label. Mount only while the job runs.
    pub fn busy_action(&self, label: &str, kind: super::ActionKind) -> El {
        let ink = self.action_ink(kind);
        self.button_shell(kind)
            .pl(10.0)
            .pr(12.0)
            .gap(8.0)
            .label(label)
            .child(self.busy())
            .child(text(label.to_string()).font(BODY_MED).color(ink).a11y_hidden())
    }

    /// `state_chip` while its job runs (Updating, Installing): the busy mark in the icon's
    /// place, the same height and label. Mount only while the job runs.
    pub fn state_chip_busy(&self, label: &str) -> El {
        crate::motion::colors(row())
            .h(super::CONTROL_S)
            .px(8.0)
            .gap(4.0)
            .center_y()
            .radius(r_block())
            .fill(self.over.alpha(0.06))
            .label(label)
            .child(self.busy())
            .child(text(label.to_string()).font(super::LABEL).color(self.prose).truncate().a11y_hidden())
    }

    /// `icon_button` while its job runs (a sample loading): the busy mark in the glyph's place,
    /// the same 32 point box, still pressable. Mount only while the job runs.
    pub fn icon_button_busy(&self, label: &str) -> El {
        crate::motion::sinks(el())
            .size(super::CONTROL_L, super::CONTROL_L)
            .center()
            .radius(r_block())
            .hover(self.hover)
            .press(self.press_fill())
            .focusable(true)
            .role("button")
            .label(label)
            .help(label)
            .child(self.busy())
    }

    /// A placeholder for content still loading: a still slot, block corners. A card's skeleton
    /// uses the real card's outer box and heights, so arrival moves nothing.
    pub fn skeleton(&self, w: f32, h: f32) -> El {
        el().size(w, h).fill(self.slot).radius(r_block()).a11y_hidden()
    }

    /// `skeleton` inside a slot surface (a Browse card, the billboard), where a slot would not
    /// show: the hover wash instead, still, block corners.
    pub fn skeleton_in_slot(&self, w: f32, h: f32) -> El {
        el().size(w, h).fill(self.hover).radius(r_block()).a11y_hidden()
    }

    /// A picture that may arrive late: a slot box until its pixels are ready, then the picture
    /// over the same box, fading in on `motion::image_in`. The caller sizes and places it; the
    /// box is the same before and after, so nothing moves when it lands.
    pub fn picture(&self, key: &str, pixels: Option<&rune::Pixels>, fit: SurfaceFit) -> El {
        match pixels.filter(|p| {
            let ready = p.is_ready();
            if !ready {
                p.prefetch();
            }
            ready
        }) {
            Some(pixels) => el()
                .key(key.to_string())
                .pixels_fit(pixels, fit)
                .transition(crate::motion::image_in())
                .a11y_hidden(),
            None => el().key(format!("{key}-missing")).fill(self.slot).a11y_hidden(),
        }
    }

    /// A filter chip, 28 high. Off: `muted` text on a slot. On: a block with `ink` text. It
    /// sinks while pressed. Ember is for go, never for a filter.
    pub fn filter_chip(&self, label: &str, on: bool) -> El {
        let chip = row()
            .h(CONTROL_M)
            .px(10.0)
            .center()
            .radius(r_block())
            .hover(self.hover)
            .press(self.press_fill())
            .focusable(true)
            .role("button")
            .label(label)
            .checked(on)
            .cursor(rune::Cursor::Pointer)
            .child(
                text(label.to_string())
                    .font(super::LABEL)
                    .color(if on { self.ink } else { self.muted })
                    .a11y_hidden(),
            );
        let chip = crate::motion::sinks(crate::motion::colors(chip));
        if on { self.block_lit(chip.fill(self.block)) } else { chip.fill(self.slot) }
    }

    /// A tag: a word about something (a type, "Recommended", "Pack"), not pressable. `SMALL`
    /// `muted` on a slot, 20 high, block corners.
    pub fn tag(&self, label: &str) -> El {
        row()
            .h(20.0)
            .px(6.0)
            .center()
            .radius(r_block())
            .fill(self.slot)
            .child(text(label.to_string()).font(SMALL).color(self.muted).truncate())
    }

    /// A status notice: a slot box with an 8 point mark in the tone's colour, the title
    /// (`BODY_MED` `ink`), at most one `SMALL` `muted` line, and an optional trailing action.
    /// No left stripe, no bullets.
    pub fn notice(&self, tone: Tone, title: &str, line: Option<&str>, action: Option<El>) -> El {
        let mut words = col()
            .grow(1.0)
            .min_w(0.0)
            .child(text(title.to_string()).font(BODY_MED).color(self.ink).truncate());
        if let Some(line) = line.filter(|l| !l.is_empty()) {
            words = words.child(
                text(line.to_string())
                    .font(SMALL)
                    .color(self.muted)
                    .truncate()
                    .help_when_truncated(line.to_string()),
            );
        }
        let mark_color = match tone {
            Tone::Quiet => self.muted,
            other => other.fg(self),
        };
        let mut b = self
            .as_slot(row().w_full().padding(12.0).gap(12.0).center_y())
            .role("status")
            .child(self.mark(mark_color))
            .child(words);
        if let Some(action) = action {
            b = b.child(action);
        }
        b
    }

    /// A count that rolls its changed digits (`rune_kit::RollingText`) when it changes in a
    /// commit the player caused, and lands otherwise. It sits right aligned in a box `width`
    /// wide, so a new digit moves nothing beside it. Lands at once under reduced motion.
    pub fn count(&self, key: &str, n: usize, style: TextStyle, color: Color, width: f32) -> El {
        let label = if crate::motion::reduced() {
            text(n.to_string()).font(style).color(color)
        } else {
            rune_kit::RollingText::new(key.to_string(), n.to_string())
                .value(n as f64)
                .font(style)
                .color(color)
                .spring(crate::motion::rolls())
                .trailing()
                .build(&self.kit())
        };
        row().key(format!("{key}-box")).w(width).h(style.line_px()).justify_end().center_y().child(label)
    }

    /// The one disabled look: dimmed to 45 percent (easing on `fast`), no hover, press or sink,
    /// the default cursor, and `disabled` for assistive tech and input. Enabled, `e` is as is.
    pub fn off(&self, e: El, disabled: bool) -> El {
        Self::off_look(e, disabled)
    }

    /// [`Ui::off`] where no `Ui` is at hand (it reads no colour).
    pub fn off_look(e: El, disabled: bool) -> El {
        let e = crate::motion::dims(e);
        if disabled {
            e.disabled(true)
                .opacity(0.45)
                .hover(Color::TRANSPARENT)
                .press(Color::TRANSPARENT)
                .press_scale(1.0)
                .cursor(rune::Cursor::Default)
        } else {
            e.opacity(1.0)
        }
    }
}
