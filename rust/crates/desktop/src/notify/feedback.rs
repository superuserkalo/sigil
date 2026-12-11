//! Send feedback from anywhere in Sigil or from any error (issue #5).
//!
//! Players can open Send feedback from the sidebar, from Settings > Logs and support, from any
//! Deadlock crash card or dump dialog, or from any error/warning toast, inline error box, inline
//! error line ([`error_line`]) or failed-step row. One dialog handles both general feedback and
//! error reports:
//!
//! - The player can write a note and attach up to 4 screenshots by pasting into the textbox
//!   (Ctrl+V / Cmd+V), clicking the clipboard icon, dragging and dropping image files, or
//!   picking files from disk.
//! - Everything sent is scrubbed (`deadlock_core::telemetry::scrub`) and previewable before
//!   sending. Send posts directly to Sigil's own server (`telemetry::send_diagnostics_with_attachments`,
//!   no GitHub account or usage consent needed because the press is the consent) and returns an
//!   `SGL-XXXX-XXXX` reference code with Copy.
//! - Copy details and Open a GitHub issue remain available for players who prefer those.

use std::path::{Path, PathBuf};

use base64::Engine;
use deadlock_core::telemetry::{self, DiagnosticAttachment};
use rune::{Color, El, FileDialogOptions, Key, KeyEvent, SurfaceFit, TextEdit, Tx, col, el, row, spacer, text};

use crate::app::State;
use crate::icons;
use crate::jobs::Job;
use crate::screens::settings::i18n::{fill, tr};
use crate::ui::{ActionKind, BODY, BODY_MED, H1, MICRO, MONO, SMALL, Ui};

const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Where Open a GitHub issue goes; the browser opens it, Sigil sends nothing.
pub const ISSUES: &str = "https://github.com/superuserkalo/sigil/issues/new";
/// Log lines sent with the report (shown first, like everything else).
const LOG_LINES: usize = 200;
/// ERROR and WARN lines from before the last `LOG_LINES` that a report keeps as well.
const EARLIER_PROBLEMS: usize = 100;
/// GitHub refuses very long issue links; the body is cut to stay under this.
const URL_BODY_MAX: usize = 5000;
/// Maximum screenshots attached to one report (matches Worker's `MAX_DIAGNOSTIC_ATTACHMENTS`).
pub const MAX_ATTACHMENTS: usize = 4;
/// Longest edge of an uploaded screenshot; keeps every word readable while staying compact.
const MAX_SCREENSHOT_EDGE: u32 = 1600;
/// Maximum raw input file size read from disk for a screenshot (20 MiB).
const MAX_INPUT_IMAGE_BYTES: u64 = 20 * 1024 * 1024;
/// Maximum encoded bytes per uploaded screenshot (fits comfortably under Worker's 900 KiB base64 cap).
const MAX_ENCODED_IMAGE_BYTES: usize = 620 * 1024;
const IMAGE_EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Error,
    Warning,
    General,
}

/// One screenshot attached to the feedback dialog, already scaled and compressed for upload.
#[derive(Clone)]
pub struct Screenshot {
    pub id: u64,
    pub name: String,
    pub mime: String,
    pub width: u32,
    pub height: u32,
    pub bytes: Vec<u8>,
    pub preview: Option<rune::Pixels>,
}

impl Screenshot {
    pub fn size_kb(&self) -> usize {
        (self.bytes.len() + 1023) / 1024
    }

    pub fn to_attachment(&self) -> DiagnosticAttachment {
        DiagnosticAttachment {
            name: self.name.clone(),
            mime: self.mime.clone(),
            data: base64::engine::general_purpose::STANDARD.encode(&self.bytes),
        }
    }
}

pub struct Feedback {
    pub open: bool,
    pub mode: Mode,
    /// Legacy mirror for `mode == Mode::Warning`.
    pub warning: bool,
    /// What failed: the toast's title and detail, or an inline box's text.
    pub title: String,
    pub detail: String,
    /// Extra scrubbed context appended to the log payload (e.g. Deadlock crash dump text, console
    /// evidence, enabled mods list).
    pub extra_context: String,
    /// The page it happened on.
    pub page: String,
    /// The player's feedback message or "what were you doing?".
    pub note: TextEdit,
    /// The scrubbed log tail, read when the dialog opens.
    pub log: String,
    /// Whether the included details / logs section is expanded.
    pub show_details: bool,
    /// Attached screenshots ready to send.
    pub attachments: Vec<Screenshot>,
    /// Next screenshot id, for stable keys.
    pub next_attachment_id: u64,
    /// Quiet inline notice under the screenshot strip (e.g. "No image on the clipboard.").
    pub attach_note: Option<(String, bool)>,
    /// True while image files are dragged over the feedback dialog.
    pub drop_hover: bool,
    pub sending: Job<String>,
    pub code: Option<Result<String, String>>,
}

impl Default for Feedback {
    fn default() -> Self {
        Feedback {
            open: false,
            mode: Mode::Error,
            warning: false,
            title: String::new(),
            detail: String::new(),
            extra_context: String::new(),
            page: String::new(),
            note: TextEdit::new(""),
            log: String::new(),
            show_details: true,
            attachments: Vec::new(),
            next_attachment_id: 1,
            attach_note: None,
            drop_hover: false,
            sending: Job::default(),
            code: None,
        }
    }
}

impl Feedback {
    /// Take a finished send.
    pub fn poll(&mut self) -> bool {
        match self.sending.try_take() {
            Some(result) => {
                self.code = Some(result);
                true
            }
            None => false,
        }
    }

    fn effective_mode(&self) -> Mode {
        if self.warning && self.mode == Mode::Error {
            Mode::Warning
        } else {
            self.mode
        }
    }

    /// What failed (or system info for general feedback), as the dialog shows it and every
    /// channel sends it: scrubbed.
    pub fn details(&self, game_found: bool) -> String {
        let mut lines = vec![self.headline()];
        if !self.detail.trim().is_empty() {
            lines.push(self.detail.trim().to_string());
        }
        lines.push(format!("Page: {}", self.page));
        lines.push(format!("Sigil {VERSION}"));
        lines.push(format!("System: {} {}", std::env::consts::OS, std::env::consts::ARCH));
        lines.push(deadlock_core::diagnostics::machine_line());
        lines.push(crate::glass::report());
        lines.push(format!("Game found: {game_found}"));
        if !self.attachments.is_empty() {
            lines.push(format!("Screenshots attached: {}", self.attachments.len()));
        }
        telemetry::scrub(&lines.join("\n"))
    }

    /// `Error: <title>`, `Warning: <title>` or `Feedback`, the report's first line.
    fn headline(&self) -> String {
        match self.effective_mode() {
            Mode::General => {
                let first = self
                    .note
                    .text
                    .lines()
                    .map(str::trim)
                    .find(|line| !line.is_empty())
                    .unwrap_or("");
                if first.is_empty() {
                    "Feedback".to_string()
                } else {
                    let short: String = first.chars().take(80).collect();
                    format!("Feedback: {short}")
                }
            }
            Mode::Warning => format!("Warning: {}", self.title),
            Mode::Error => format!("Error: {}", self.title),
        }
    }

    /// The summary the Worker gets: the player's note first, then what failed / system info.
    pub fn summary(&self, game_found: bool) -> String {
        let note = self.note.text.trim();
        let details = self.details(game_found);
        if note.is_empty() {
            details
        } else {
            telemetry::scrub(&format!("Note: {note}\n\n{details}"))
        }
    }

    /// The full log payload sent to the Worker: extra context (such as Deadlock crash dump text
    /// and enabled mods) first, then Sigil's scrubbed log tail.
    pub fn payload_log(&self) -> String {
        let mut parts = Vec::new();
        if !self.extra_context.trim().is_empty() {
            parts.push(self.extra_context.trim().to_string());
        }
        if !self.log.trim().is_empty() {
            parts.push(self.log.trim().to_string());
        }
        telemetry::scrub(&parts.join("\n\n"))
    }

    /// A GitHub new-issue link with the title and the scrubbed details filled in.
    pub fn issue_url(&self, game_found: bool) -> String {
        let note = self.note.text.trim();
        let mut body = String::new();
        if !note.is_empty() {
            body.push_str(&telemetry::scrub(note));
            body.push_str("\n\n");
        }
        if !self.extra_context.trim().is_empty() {
            body.push_str("```\n");
            body.push_str(&telemetry::scrub(self.extra_context.trim()));
            body.push_str("\n```\n\n");
        }
        body.push_str("```\n");
        body.push_str(&self.details(game_found));
        body.push_str("\n```\n");
        if body.len() > URL_BODY_MAX {
            let mut cut = URL_BODY_MAX;
            while !body.is_char_boundary(cut) {
                cut -= 1;
            }
            body.truncate(cut);
        }
        let title = telemetry::scrub(&self.headline());
        format!("{ISSUES}?title={}&body={}", encode(&title), encode(&body))
    }
}

/// Percent-encode a query value.
fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len() * 3);
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn read_default_log() -> String {
    if rune::is_headless() || cfg!(test) {
        String::new()
    } else {
        telemetry::scrub(&crate::screens::settings::log::tail_with_problems(
            LOG_LINES,
            EARLIER_PROBLEMS,
        ))
    }
}

/// Build scrubbed Deadlock crash context (dump exception, abort/comment text, console lines,
/// suspect mod, HUD check and enabled mods list) for a game crash report.
fn collect_game_crash_context(st: &State, specific_dump: Option<&Path>) -> String {
    let mut lines: Vec<String> = Vec::new();
    let dump_path = specific_dump
        .map(Path::to_path_buf)
        .or_else(|| st.settings.extra.watch.last_crash.first().cloned())
        .or_else(|| {
            st.launch
                .read
                .as_ref()
                .and_then(|r| r.crash.as_ref())
                .map(|c| PathBuf::from(&c.path))
        });

    if let Some(crash) = st.launch.read.as_ref().and_then(|r| r.crash.as_ref())
        && specific_dump.is_none_or(|p| p.to_string_lossy() == crash.path)
    {
        lines.push("--- Deadlock crash ---".to_string());
        lines.push(format!("File: {}", crash.file));
        if let Some(exc) = &crash.exception {
            lines.push(format!("Type: {exc}"));
        }
        if let Some(build) = &crash.evidence.build {
            lines.push(format!("Game build: {build}"));
        }
        if let Some(uptime) = crash.evidence.uptime_seconds {
            lines.push(format!("Uptime: {uptime:.1}s"));
        }
        if let Some(suspect) = &crash.suspect {
            lines.push(format!("Suspect: slot {:02} ({})", suspect.slot, suspect.name));
            if let Some(file) = &suspect.file {
                lines.push(format!("Suspect file: {file}"));
            }
        }
        if let Some(res) = &crash.evidence.resource {
            lines.push(format!("Loading resource: {res}"));
        }
        if let Some(hud) = &crash.evidence.hud
            && !hud.missing_panels.is_empty()
        {
            lines.push(format!(
                "Outdated HUD layout {}: missing panels: {}",
                hud.layout,
                hud.missing_panels.join(", ")
            ));
        }
        if let Some(comment) = &crash.comment {
            let trimmed: String = comment.trim().chars().take(3500).collect();
            if !trimmed.is_empty() {
                lines.push(format!("Dump comment:\n{trimmed}"));
            }
        }
        if !crash.evidence.console.is_empty() {
            lines.push("Console around crash:".to_string());
            for line in crash.evidence.console.iter().take(12) {
                lines.push(format!("  {line}"));
            }
        }
    } else if let Some(path) = dump_path
        && path.is_file()
    {
        let info = deadlock_core::game_session::read_dump_info(&path);
        lines.push("--- Deadlock crash ---".to_string());
        lines.push(crate::screens::settings::support::crash_text(&path, &info));
        if let Some(root) = st.game_root.as_deref() {
            let console_path = deadlock_core::game_session::console_log_path(root);
            if let Some(tail) = deadlock_core::impact::crash_cause::read_console_tail(&console_path, 0) {
                let ev = deadlock_core::impact::crash_cause::console_evidence(&tail);
                if !ev.is_empty() {
                    lines.push("Console around crash:".to_string());
                    for line in ev.iter().take(12) {
                        lines.push(format!("  {line}"));
                    }
                }
            }
        }
    }

    let enabled: Vec<String> = st
        .addons
        .addons
        .iter()
        .filter(|addon| addon.enabled)
        .take(80)
        .map(|addon| {
            let name = crate::screens::installed::meta_for(st, addon)
                .map(|m| match m.gamebanana_id {
                    Some(id) => format!("{} (gb:{id})", m.name),
                    None => m.name.clone(),
                })
                .unwrap_or_else(|| addon.file.clone());
            format!("  {:02}: {name}", addon.slot)
        })
        .collect();
    if !enabled.is_empty() {
        lines.push(format!("Enabled mods ({}):", enabled.len()));
        lines.extend(enabled);
    }

    telemetry::scrub(&lines.join("\n"))
}

fn reset_common(f: &mut Feedback, page: String, log: String) {
    f.open = true;
    f.page = page;
    f.note = TextEdit::new("");
    f.log = log;
    f.extra_context.clear();
    f.attachments.clear();
    f.attach_note = None;
    f.drop_hover = false;
    f.code = None;
}

/// Open the dialog for one error.
pub fn open(st: &mut State, title: &str, detail: &str) {
    open_as(st, false, title, detail);
}

/// Open the dialog for an error, or for a warning when `warning` is true.
pub fn open_as(st: &mut State, warning: bool, title: &str, detail: &str) {
    let is_game_crash = title.trim().eq_ignore_ascii_case("Deadlock crashed")
        || title.trim().eq_ignore_ascii_case(tr("Deadlock crashed"));
    let crash_ctx = if is_game_crash && !st.demo && !rune::is_headless() && !cfg!(test) {
        collect_game_crash_context(st, None)
    } else {
        String::new()
    };
    let page = tr(st.screen.title()).to_string();
    let log = read_default_log();
    let f = &mut st.notices.feedback;
    reset_common(f, page, log);
    f.mode = if warning { Mode::Warning } else { Mode::Error };
    f.warning = warning;
    f.title = title.trim().to_string();
    f.detail = detail.trim().to_string();
    f.extra_context = crash_ctx;
    f.show_details = true;
}

/// Open the dialog for general feedback (from the sidebar or anywhere without an error).
pub fn open_general(st: &mut State) {
    let page = tr(st.screen.title()).to_string();
    let log = read_default_log();
    let f = &mut st.notices.feedback;
    reset_common(f, page, log);
    f.mode = Mode::General;
    f.warning = false;
    f.title.clear();
    f.detail.clear();
    f.show_details = false;
}

/// Open the dialog from Settings > Logs and support > Report a problem, prefilled with the
/// description typed there, any ticked Deadlock crashes, and the selected log range.
pub fn open_from_support(st: &mut State) {
    let bug = st.settings.extra.support.bug.text.trim().to_string();
    let picked: Vec<PathBuf> = st.settings.extra.support.picked.iter().cloned().collect();
    let full = crate::screens::settings::options::get().full_log;
    let mut extra_parts = Vec::new();
    if !picked.is_empty() && !st.demo && !rune::is_headless() && !cfg!(test) {
        let mut lines = vec!["--- Selected Deadlock crashes ---".to_string()];
        for path in &picked {
            let info = deadlock_core::game_session::read_dump_info(path);
            lines.push(crate::screens::settings::support::crash_text(path, &info));
        }
        extra_parts.push(lines.join("\n"));
    }
    let enabled_summary = collect_enabled_mods_only(st);
    if !enabled_summary.is_empty() {
        extra_parts.push(enabled_summary);
    }
    let log = if rune::is_headless() || cfg!(test) {
        String::new()
    } else if full {
        telemetry::scrub(&crate::screens::settings::logs_w4::full_log())
    } else {
        read_default_log()
    };
    let page = tr(st.screen.title()).to_string();
    let f = &mut st.notices.feedback;
    reset_common(f, page, log);
    f.mode = Mode::General;
    f.warning = false;
    f.title.clear();
    f.detail.clear();
    f.note = TextEdit::new(bug);
    f.extra_context = telemetry::scrub(&extra_parts.join("\n\n"));
    f.show_details = !picked.is_empty();
}

/// Open the dialog prefilled with one specific Deadlock crash dump (from Last crash or Crash details).
pub fn open_crash_dump(st: &mut State, dump_path: Option<&Path>) {
    let crash_ctx = if !st.demo && !rune::is_headless() && !cfg!(test) {
        collect_game_crash_context(st, dump_path)
    } else {
        "--- Deadlock crash ---\nFATAL ERROR: panorama/layout/hud.xml failed to load".to_string()
    };
    let page = tr(st.screen.title()).to_string();
    let log = read_default_log();
    let f = &mut st.notices.feedback;
    reset_common(f, page, log);
    f.mode = Mode::Warning;
    f.warning = true;
    f.title = tr("Deadlock crashed").to_string();
    f.detail = dump_path
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    f.extra_context = crash_ctx;
    f.show_details = true;
}

fn collect_enabled_mods_only(st: &State) -> String {
    let enabled: Vec<String> = st
        .addons
        .addons
        .iter()
        .filter(|addon| addon.enabled)
        .take(80)
        .map(|addon| {
            let name = crate::screens::installed::meta_for(st, addon)
                .map(|m| match m.gamebanana_id {
                    Some(id) => format!("{} (gb:{id})", m.name),
                    None => m.name.clone(),
                })
                .unwrap_or_else(|| addon.file.clone());
            format!("  {:02}: {name}", addon.slot)
        })
        .collect();
    if enabled.is_empty() {
        String::new()
    } else {
        format!("Enabled mods ({}):\n{}", enabled.len(), enabled.join("\n"))
    }
}

fn close(st: &mut State) {
    st.notices.feedback.open = false;
    st.notices.feedback.drop_hover = false;
}

fn send(st: &mut State) {
    let f = &st.notices.feedback;
    if f.sending.is_running() || st.demo || rune::is_headless() || st.prefs.offline {
        return;
    }
    if f.effective_mode() == Mode::General
        && f.note.text.trim().is_empty()
        && f.attachments.is_empty()
    {
        return;
    }
    let summary = f.summary(st.game_detected);
    let log = f.payload_log();
    let attachments: Vec<DiagnosticAttachment> =
        f.attachments.iter().map(Screenshot::to_attachment).collect();
    crate::screens::settings::telemetry::event(st, "diagnostics:send", None);
    let wake = st.wake.clone();
    st.notices.feedback.code = None;
    st.notices.feedback.sending.start(wake, move || {
        telemetry::send_diagnostics_with_attachments(
            &crate::data::data_dir(),
            VERSION,
            &summary,
            &log,
            &attachments,
        )
        .map_err(|e| e.to_string())
    });
}

// --- screenshots (paste, clipboard button, file picker, drag & drop) ----------

fn is_image_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| IMAGE_EXTENSIONS.iter().any(|ok| ext.eq_ignore_ascii_case(ok)))
}

/// Decode, resize if larger than [`MAX_SCREENSHOT_EDGE`], and compress an image so it fits cleanly
/// inside the Worker's per-attachment limit while keeping UI text crisp.
fn encode_screenshot(raw: &[u8], base_name: &str) -> Result<(String, String, u32, u32, Vec<u8>), String> {
    let img = image::load_from_memory(raw)
        .map_err(|_| tr("That file could not be read as an image.").to_string())?;
    let (w, h) = (img.width(), img.height());
    let scaled = if w > MAX_SCREENSHOT_EDGE || h > MAX_SCREENSHOT_EDGE {
        img.resize(
            MAX_SCREENSHOT_EDGE,
            MAX_SCREENSHOT_EDGE,
            image::imageops::FilterType::Lanczos3,
        )
    } else {
        img
    };
    let (sw, sh) = (scaled.width(), scaled.height());

    // Try JPEG at decreasing quality levels (RGB) so screenshots of desktop windows stay crisp
    // and compact (typically 80 to 250 KB).
    let rgb = scaled.to_rgb8();
    let mut encoded = Vec::new();
    for quality in [82u8, 70, 55] {
        encoded.clear();
        let mut cursor = std::io::Cursor::new(&mut encoded);
        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut cursor, quality);
        enc.encode_image(&rgb)
            .map_err(|e| format!("Could not encode screenshot: {e}"))?;
        if encoded.len() <= MAX_ENCODED_IMAGE_BYTES {
            let stem = Path::new(base_name)
                .file_stem()
                .and_then(|s| s.to_str())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("screenshot");
            return Ok((format!("{stem}.jpg"), "image/jpeg".to_string(), sw, sh, encoded));
        }
    }
    Err(tr("That screenshot is too large even after compression.").to_string())
}

fn attach_bytes(st: &mut State, raw: &[u8], name: &str) {
    if st.notices.feedback.attachments.len() >= MAX_ATTACHMENTS {
        st.notices.feedback.attach_note = Some((
            fill(tr("You can attach up to {} screenshots."), &[&MAX_ATTACHMENTS.to_string()]),
            true,
        ));
        return;
    }
    match encode_screenshot(raw, name) {
        Ok((name, mime, width, height, bytes)) => {
            let preview = st.images.as_ref().map(|cache| {
                cache
                    .load_fit(bytes.clone(), rune::Fit::Cover(248, 148))
                    .pixels()
                    .clone()
            });
            let f = &mut st.notices.feedback;
            let id = f.next_attachment_id;
            f.next_attachment_id += 1;
            f.attachments.push(Screenshot {
                id,
                name,
                mime,
                width,
                height,
                bytes,
                preview,
            });
            f.attach_note = None;
        }
        Err(error) => {
            st.notices.feedback.attach_note = Some((error, true));
        }
    }
}

fn attach_files(st: &mut State, files: &[PathBuf]) -> bool {
    let mut added = false;
    let mut skipped_non_image = 0usize;
    for path in files {
        if !is_image_path(path) {
            skipped_non_image += 1;
            continue;
        }
        if st.notices.feedback.attachments.len() >= MAX_ATTACHMENTS {
            st.notices.feedback.attach_note = Some((
                fill(tr("You can attach up to {} screenshots."), &[&MAX_ATTACHMENTS.to_string()]),
                true,
            ));
            break;
        }
        let Ok(meta) = std::fs::metadata(path) else {
            st.notices.feedback.attach_note = Some((tr("That file could not be read.").to_string(), true));
            continue;
        };
        if meta.len() > MAX_INPUT_IMAGE_BYTES {
            st.notices.feedback.attach_note = Some((tr("That image is larger than 20 MB.").to_string(), true));
            continue;
        }
        match std::fs::read(path) {
            Ok(bytes) => {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("screenshot.png");
                attach_bytes(st, &bytes, name);
                added = true;
            }
            Err(_) => {
                st.notices.feedback.attach_note = Some((tr("That file could not be read.").to_string(), true));
            }
        }
    }
    if !added && skipped_non_image > 0 {
        st.notices.feedback.attach_note =
            Some((tr("Only PNG, JPEG or WebP screenshots can be attached.").to_string(), true));
    }
    added
}

/// Handle a clipboard paste inside the feedback textbox. Returns true when an image or image
/// file(s) were attached (consuming the paste); returns false for plain text so normal typing
/// paste continues unchanged.
fn handle_paste(st: &mut State, content: &rune::ClipboardContent, _tx: &mut Tx) -> bool {
    if let Some(img) = content.image() {
        let index = st.notices.feedback.attachments.len() + 1;
        attach_bytes(st, img.png(), &format!("pasted-{index}.png"));
        return true;
    }
    let image_files: Vec<PathBuf> = content
        .files()
        .iter()
        .filter(|path| is_image_path(path))
        .cloned()
        .collect();
    if !image_files.is_empty() {
        attach_files(st, &image_files);
        return true;
    }
    false
}

/// Handle clicking the Clipboard icon button: reads the OS clipboard and attaches any image or
/// image files found there, or shows a quiet hint when the clipboard holds no image.
fn paste_from_clipboard_button(_st: &mut State, tx: &mut Tx) {
    tx.read_clipboard(|st: &mut State, content: &rune::ClipboardContent, tx: &mut Tx| {
        if !handle_paste(st, content, tx) {
            st.notices.feedback.attach_note = Some((
                tr("No screenshot on the clipboard. Take a screenshot or copy an image first.").to_string(),
                false,
            ));
        }
    });
}

fn pick_screenshot_files(_st: &mut State, tx: &mut Tx) {
    let options = FileDialogOptions {
        title: tr("Add screenshot").to_string(),
        ..FileDialogOptions::default()
    }
    .filter("Screenshots", &IMAGE_EXTENSIONS);
    tx.open_file(options, |st: &mut State, result, _tx| match result {
        Ok(Some(path)) => {
            attach_files(st, &[path]);
        }
        Ok(None) => {}
        Err(error) => {
            st.notices.feedback.attach_note = Some((
                fill(tr("Could not open the file picker: {}"), &[&error.to_string()]),
                true,
            ));
        }
    });
}

fn remove_attachment(st: &mut State, id: u64) {
    st.notices.feedback.attachments.retain(|item| item.id != id);
    st.notices.feedback.attach_note = None;
}

// --- buttons and inline error helpers -----------------------------------------

/// A small Send feedback button for a toast, an inline error box or a failed step.
pub fn button(u: &Ui, key: &str, title: &str, detail: &str) -> El {
    let (title, detail) = (title.to_string(), detail.to_string());
    button_look(u, key).on_press(move |st: &mut State| open(st, &title, &detail))
}

/// The button without a handler, for a caller that does more on the press.
pub fn button_look(u: &Ui, key: &str) -> El {
    let label = tr("Send feedback");
    row()
        .key(key.to_string())
        .h(24.0)
        .px(8.0)
        .gap(6.0)
        .center_y()
        .radius(crate::ui::r(6.0))
        .hover(u.hover)
        .press(u.press_fill())
        .focusable(true)
        .role("button")
        .label(label)
        .cursor(rune::Cursor::Pointer)
        .child(rune::icon(&icons::MESSAGE_SQUARE, 13.0).color(u.muted).a11y_hidden())
        .child(text(label.to_string()).font(BODY_MED).color(u.ink).a11y_hidden())
}

/// The shared inline error box: the message and Send feedback. Use it wherever a page shows an
/// error in place, so every error gets the same way to report it.
pub fn error_box(u: &Ui, key: &str, message: &str) -> El {
    row()
        .key(key.to_string())
        .w_full()
        .gap(10.0)
        .center_y()
        .pl(12.0)
        .pr(6.0)
        .py(8.0)
        .radius(crate::ui::r(8.0))
        .fill(u.rose.alpha(0.08))
        .border(1.0, u.rose.alpha(0.35))
        .role("alert")
        .label(message.to_string())
        .child(
            col()
                .size(16.0, 16.0)
                .center()
                .child(rune::icon(&icons::CIRCLE_X, 15.0).color(u.rose).a11y_hidden()),
        )
        .child(
            text(message.to_string())
                .font(BODY)
                .color(u.ink)
                .wrap()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .a11y_hidden(),
        )
        .child(button(u, &format!("{key}-feedback"), message, ""))
}

/// An error shown in place as a line of text (under a field, in a dialog, in a list row), with
/// Send feedback beside it. Use it instead of a bare red `text(error)` so every error offers the
/// same way to report it; [`error_box`] is the framed version for a page.
pub fn error_line(u: &Ui, key: &str, message: &str) -> El {
    row()
        .key(key.to_string())
        .w_full()
        .gap(8.0)
        .items_start()
        .role("alert")
        .label(message.to_string())
        .child(
            text(message.to_string())
                .font(SMALL)
                .color(u.rose)
                .wrap()
                .selectable(true)
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .a11y_hidden(),
        )
        .child(button(u, &format!("{key}-feedback"), message, "").mt(-3.0))
}

// --- dialog view --------------------------------------------------------------

fn toolbar_icon(u: &Ui, key: &str, glyph: &'static rune::Icon, tip: &str, disabled: bool) -> El {
    let mut item = row()
        .key(key.to_string())
        .h(26.0)
        .px(7.0)
        .gap(5.0)
        .center_y()
        .radius(crate::ui::r(6.0))
        .role("button")
        .label(tip.to_string())
        .help(tip.to_string())
        .focusable(!disabled)
        .disabled(disabled)
        .opacity(if disabled { 0.42 } else { 1.0 })
        .child(rune::icon(glyph, 14.0).color(u.muted).a11y_hidden());
    if !disabled {
        item = item
            .hover(u.hover)
            .press(u.press_fill())
            .cursor(rune::Cursor::Pointer);
    }
    item
}

fn screenshot_strip(f: &Feedback, u: &Ui) -> El {
    let mut strip = row().key("feedback-screenshots").w_full().gap(8.0).center_y();
    for shot in &f.attachments {
        let id = shot.id;
        let tip = format!("{} · {}x{} · {} KB", shot.name, shot.width, shot.height, shot.size_kb());
        let media = match &shot.preview {
            Some(pixels) => el()
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .pixels_fit(pixels, SurfaceFit::Fill)
                .a11y_hidden(),
            None => el()
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .fill(u.well)
                .center()
                .child(rune::icon(&icons::IMAGE, 18.0).color(u.faint).a11y_hidden())
                .a11y_hidden(),
        };
        let badge = row()
            .pin(None, Some(0.0), Some(0.0), Some(0.0))
            .px(6.0)
            .py(2.0)
            .fill(Color::BLACK.alpha(0.58))
            .a11y_hidden()
            .child(
                text(format!("{} KB", shot.size_kb()))
                    .font(MICRO)
                    .color(Color::WHITE.alpha(0.92))
                    .truncate(),
            );
        let remove = el()
            .key(format!("feedback-shot-remove-{id}"))
            .pin(Some(4.0), Some(4.0), None, None)
            .size(20.0, 20.0)
            .center()
            .radius(10.0)
            .fill(Color::BLACK.alpha(0.68))
            .hover(u.rose)
            .focusable(true)
            .role("button")
            .label(tr("Remove screenshot"))
            .help(tr("Remove screenshot"))
            .cursor(rune::Cursor::Pointer)
            .on_press(move |st: &mut State| remove_attachment(st, id))
            .child(rune::icon(&icons::X, 11.0).color(Color::WHITE).a11y_hidden());
        let tile = el()
            .key(format!("feedback-shot-{id}"))
            .size(124.0, 74.0)
            .radius(crate::ui::r(8.0))
            .clip_rounded(crate::ui::r(8.0))
            .fill(u.well)
            .border(1.0, u.hair)
            .help(tip)
            .child(media)
            .child(badge)
            .child(remove);
        strip = strip.child(tile);
    }
    strip
}

/// The dialog, drawn over everything with the toasts (`notify::region`).
pub fn dialog(s: &State, u: &Ui) -> Option<El> {
    let f = &s.notices.feedback;
    if !f.open {
        return None;
    }
    let general = f.effective_mode() == Mode::General;
    let sending = f.sending.is_running();
    let full_attachments = f.attachments.len() >= MAX_ATTACHMENTS;
    let details = f.details(s.game_detected);
    let payload_log = f.payload_log();
    let shown = if payload_log.is_empty() {
        details.clone()
    } else {
        format!("{details}\n\n{}\n{payload_log}", tr("Included details and logs:"))
    };

    let status = match &f.code {
        Some(Ok(code)) => Some((fill(tr("Sent. Your reference code is {}."), &[code]), u.teal)),
        Some(Err(error)) => Some((fill(tr("Not sent: {}"), &[error]), u.rose)),
        None if s.prefs.offline => Some((
            tr("Offline mode is on, so Send is off. Copy the details or open a GitHub issue instead.")
                .to_string(),
            u.muted,
        )),
        None => None,
    };

    let placeholder = if general {
        tr("Describe a bug, idea, or anything that felt off. Paste or drop screenshots here.")
    } else {
        tr("Optional: what were you doing when it failed? Paste or drop screenshots here.")
    };
    let field = rune::text_input(&f.note, BODY)
        .key("feedback-note")
        .label(if general { tr("Your feedback") } else { tr("What were you doing?") })
        .w_full()
        .min_h(if general { 92.0 } else { 64.0 })
        .px(12.0)
        .pt(10.0)
        .pb(8.0)
        .color(u.ink)
        .placeholder(placeholder, u.faint)
        .caret(u.accent, u.accent.alpha(0.20))
        .on_edit(rune::edit_access(|st: &mut State| &mut st.notices.feedback.note))
        .on_input_paste(handle_paste);

    let total_kb: usize = f.attachments.iter().map(Screenshot::size_kb).sum();
    let hint = if f.drop_hover {
        (tr("Drop screenshots to attach").to_string(), u.accent)
    } else if f.attachments.is_empty() {
        (tr("Paste, drop, or add up to 4 screenshots").to_string(), u.faint)
    } else {
        (
            format!(
                "{} / {} · {} KB",
                f.attachments.len(),
                MAX_ATTACHMENTS,
                total_kb
            ),
            u.muted,
        )
    };
    let composer_bar = row()
        .w_full()
        .px(6.0)
        .py(5.0)
        .gap(4.0)
        .center_y()
        .border_sides([1.0, 0.0, 0.0, 0.0], if f.drop_hover { u.accent.alpha(0.35) } else { u.hair })
        .child(
            toolbar_icon(
                u,
                "feedback-paste-clipboard",
                &icons::CLIPBOARD,
                tr("Paste screenshot from clipboard"),
                full_attachments || sending,
            )
            .on_press_tx(paste_from_clipboard_button),
        )
        .child(
            toolbar_icon(
                u,
                "feedback-add-image",
                &icons::IMAGE,
                tr("Add screenshot from computer"),
                full_attachments || sending,
            )
            .on_press_tx(pick_screenshot_files),
        )
        .child(spacer())
        .child(text(hint.0).font(SMALL).color(hint.1).pr(6.0));

    let composer = col()
        .key("feedback-composer")
        .w_full()
        .radius(crate::ui::r(8.0))
        .fill(if f.drop_hover { u.accent.alpha(0.06) } else { u.well })
        .border(1.0, if f.drop_hover { u.accent } else { u.hair })
        .child(field)
        .child(composer_bar);

    let details_box = u.scroll_area(
        col()
            .key("feedback-text")
            .w_full()
            .h(if general { 160.0 } else { 188.0 })
            .padding(12.0)
            .radius(crate::ui::r(8.0))
            .fill(u.well)
            .border(1.0, u.hair)
            .scroll(rune::ScrollSpec { stick_bottom: false })
            .child(
                text(shown)
                    .font(MONO)
                    .color(u.prose)
                    .wrap_anywhere()
                    .selectable(true)
                    .w_full(),
            ),
    );

    let disclosure = row()
        .key("feedback-details-toggle")
        .w_full()
        .h(28.0)
        .px(8.0)
        .gap(6.0)
        .center_y()
        .radius(crate::ui::r(6.0))
        .hover(u.hover)
        .press(u.press_fill())
        .focusable(true)
        .role("button")
        .expanded(f.show_details)
        .label(tr("What gets sent"))
        .cursor(rune::Cursor::Pointer)
        .on_press(|st: &mut State| {
            st.notices.feedback.show_details = !st.notices.feedback.show_details;
        })
        .child(
            rune::icon(
                if f.show_details {
                    &icons::CHEVRON_DOWN
                } else {
                    &icons::CHEVRON_RIGHT
                },
                14.0,
            )
            .color(u.muted)
            .a11y_hidden(),
        )
        .child(
            text(tr("What gets sent · version, system and scrubbed logs"))
                .font(SMALL)
                .color(u.muted)
                .a11y_hidden(),
        );

    let copy_text = {
        let note = f.note.text.trim();
        let mut parts = Vec::new();
        if !note.is_empty() {
            parts.push(telemetry::scrub(note));
        }
        parts.push(details.clone());
        if !f.extra_context.trim().is_empty() {
            parts.push(telemetry::scrub(f.extra_context.trim()));
        }
        parts.join("\n\n")
    };
    let url = f.issue_url(s.game_detected);
    let can_send = !sending
        && !s.prefs.offline
        && !s.demo
        && (!general || !f.note.text.trim().is_empty() || !f.attachments.is_empty());

    let mut actions = row().w_full().gap(8.0).center_y();
    actions = actions
        .child(
            u.action(tr("Copy details"), ActionKind::Secondary)
                .key("feedback-copy")
                .cursor(rune::Cursor::Pointer)
                .on_press_tx(move |_st: &mut State, tx: &mut Tx| tx.copy(copy_text.clone())),
        )
        .child(
            u.action(tr("Open a GitHub issue"), ActionKind::Ghost)
                .key("feedback-github")
                .cursor(rune::Cursor::Pointer)
                .on_press_tx(move |st: &mut State, tx: &mut Tx| {
                    crate::screens::settings::tabs::open_url(st, tx, &url)
                }),
        )
        .child(spacer());
    if let Some(Ok(code)) = &f.code {
        let code = code.clone();
        actions = actions
            .child(
                u.action(tr("Copy code"), ActionKind::Secondary)
                    .key("feedback-copy-code")
                    .cursor(rune::Cursor::Pointer)
                    .on_press_tx(move |_st: &mut State, tx: &mut Tx| tx.copy(code.clone())),
            )
            .child(
                u.action(tr("Close"), ActionKind::Primary)
                    .key("feedback-close")
                    .cursor(rune::Cursor::Pointer)
                    .on_press(close),
            );
    } else {
        actions = actions
            .child(
                u.action(tr("Cancel"), ActionKind::Ghost)
                    .key("feedback-cancel")
                    .cursor(rune::Cursor::Pointer)
                    .on_press(close),
            )
            .child(
                u.action(if sending { tr("Sending") } else { tr("Send") }, ActionKind::Primary)
                    .key("feedback-send")
                    .disabled(!can_send)
                    .cursor(rune::Cursor::Pointer)
                    .on_press(send),
            );
    }

    let subtitle = if general {
        tr("Goes straight to Sigil's server with no GitHub account needed. Paths, user names, keys and emails are scrubbed first.")
    } else {
        tr("This is everything that goes to Sigil's server, after paths, names, keys and emails are scrubbed. You get a reference code to give to whoever helps you.")
    };

    let mut body = u
        .dialog_shell()
        .key("feedback")
        .role("dialog")
        .label(tr("Send feedback"))
        .w(620.0)
        .padding(24.0)
        .gap(12.0)
        .modal(true, close)
        .accepts_extensions(&IMAGE_EXTENSIONS)
        .on_drop_hover(|st: &mut State, over: bool, _tx: &mut Tx| {
            st.notices.feedback.drop_hover = over;
        })
        .on_drop_files(|st: &mut State, files: &[PathBuf], _tx: &mut Tx| {
            st.notices.feedback.drop_hover = false;
            attach_files(st, files);
        })
        .on_paste_content(|st: &mut State, content: &rune::ClipboardContent, tx: &mut Tx| {
            let _ = handle_paste(st, content, tx);
        })
        .on_key(|st: &mut State, ev: &KeyEvent, _| {
            if ev.key == Key::Escape {
                close(st);
                true
            } else {
                false
            }
        })
        .child(text(tr("Send feedback")).font(H1).color(u.ink))
        .child(text(subtitle).font(BODY).color(u.muted).wrap());

    if general {
        body = body.child(composer);
        if !f.attachments.is_empty() {
            body = body.child(screenshot_strip(f, u));
        }
        if let Some((note, is_err)) = &f.attach_note {
            body = body.child(
                text(note.clone())
                    .font(SMALL)
                    .color(if *is_err { u.rose } else { u.muted })
                    .wrap(),
            );
        }
        body = body.child(disclosure);
        if f.show_details {
            body = body.child(details_box);
        }
    } else {
        body = body
            .child(details_box)
            .child(text(tr("What were you doing?")).font(BODY_MED).color(u.ink))
            .child(composer);
        if !f.attachments.is_empty() {
            body = body.child(screenshot_strip(f, u));
        }
        if let Some((note, is_err)) = &f.attach_note {
            body = body.child(
                text(note.clone())
                    .font(SMALL)
                    .color(if *is_err { u.rose } else { u.muted })
                    .wrap(),
            );
        }
    }

    if let Some((line, color)) = status {
        body = body.child(text(line).font(SMALL).color(color).wrap().selectable(true));
    }
    Some(body.child(actions))
}

/// `w4a-feedback`: the dialog for a failed install, with a note typed.
pub fn stage_scene(st: &mut State, sent: bool) {
    open(
        st,
        "Could not write autoexec.cfg",
        "Permission denied. Close the game and try again.",
    );
    st.notices.feedback.note = TextEdit::new("Saving a crosshair right after a game update");
    if sent {
        st.notices.feedback.code = Some(Ok("SGL-7K2Q-94XD".to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_issue_link_is_encoded_and_carries_the_details() {
        let mut f = Feedback {
            title: "Could not install X & Y".to_string(),
            detail: "Disk full".to_string(),
            page: "Browse".to_string(),
            ..Feedback::default()
        };
        f.note = TextEdit::new("clicked install");
        let url = f.issue_url(true);
        assert!(url.starts_with(ISSUES));
        assert!(url.contains("title=Error%3A%20Could%20not%20install%20X%20%26%20Y"));
        assert!(url.contains("clicked%20install"));
        assert!(url.contains("Disk%20full"));
        assert!(!url.contains(' '));
        let summary = f.summary(true);
        assert!(summary.starts_with("Note: clicked install"));
        assert!(summary.contains("Page: Browse"));
    }

    #[test]
    fn a_warning_is_reported_as_one() {
        let mut f = Feedback {
            title: "2 mods were not installed".to_string(),
            page: "Profiles".to_string(),
            ..Feedback::default()
        };
        assert!(f.details(true).starts_with("Error: 2 mods"));
        f.warning = true;
        assert!(f.details(true).starts_with("Warning: 2 mods"));
        assert!(f.issue_url(true).contains("title=Warning%3A%202%20mods"));
    }

    #[test]
    fn general_feedback_uses_feedback_headline_and_accepts_screenshots() {
        let mut st = State::default();
        open_general(&mut st);
        assert!(st.notices.feedback.open);
        assert_eq!(st.notices.feedback.mode, Mode::General);
        assert!(!st.notices.feedback.show_details);
        st.notices.feedback.note = TextEdit::new("Please let me drag mods faster");
        assert!(st.notices.feedback.details(true).starts_with("Feedback: Please let me drag mods faster"));

        // Encode and attach a small PNG screenshot.
        let img = image::RgbaImage::from_pixel(32, 24, image::Rgba([40, 120, 200, 255]));
        let mut png = std::io::Cursor::new(Vec::new());
        img.write_to(&mut png, image::ImageFormat::Png).unwrap();
        attach_bytes(&mut st, png.get_ref(), "shot.png");
        assert_eq!(st.notices.feedback.attachments.len(), 1);
        assert_eq!(st.notices.feedback.attachments[0].mime, "image/jpeg");
        assert_eq!(st.notices.feedback.attachments[0].width, 32);
        assert_eq!(st.notices.feedback.attachments[0].height, 24);
        assert!(st.notices.feedback.details(true).contains("Screenshots attached: 1"));
    }

    #[test]
    fn a_long_body_is_cut_for_the_link() {
        let f = Feedback {
            title: "Broke".to_string(),
            detail: "word ".repeat(4000),
            ..Feedback::default()
        };
        assert!(f.issue_url(false).len() < 3 * URL_BODY_MAX + 400);
    }
}
