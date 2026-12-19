//! Performance: community `gameinfo.gi` configs that trade graphics detail for
//! frame rate.
//!
//! The list groups configs by how much they cut, lighter first, under the config
//! that is on. A row opens the config's page: what it changes, the author's
//! visibility, camera and developer switches, the in-game graphics settings it
//! was tuned for, what Sigil leaves out and why, and where it comes from.
//!
//! Configs are fetched from their authors' GitHub repositories and cached, so the
//! page works offline after the first fetch. Every read, fetch and write runs on
//! a worker. Applying, turning off and writing video.txt are game writes behind a
//! confirm dialog here.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use deadlock_core::performance::{
    self, Applied, Catalog, Config, ConvarState, Group, Options, Tier, catalog,
    edits::{self, Edits},
    exchange, video,
};
use rune::{Color, El, Key, KeyEvent, ScrollSpec, TextEdit, col, el, icon, row, spacer, text};

use crate::app::State;
use crate::icons;
use crate::jobs::Job;
use crate::model::Screen;
use crate::screens::settings::i18n::fill;
use crate::screens::subpage;
use crate::ui::{
    ActionKind, BODY, BODY_MED, DISPLAY, H1, H2, LABEL, MONO, PAGE_TOP, PAGE_X, SMALL, SMALL_NUM, Ui,
};

mod de;

pub mod benchmark;
pub mod complock;
pub mod custom;
pub mod detail;
pub mod editor;
pub mod hosted;
pub mod compare;
pub mod diff;
mod scale;

/// This page's German table first, then Sigil's shared one.
pub fn tr(text: &str) -> &str {
    use crate::screens::settings::i18n::{self, Lang};
    if i18n::current() == Lang::German
        && let Some(de) = de::get(text)
    {
        return de;
    }
    i18n::tr(text)
}

/// How long a cached catalog is trusted before opening the page checks GitHub.
const STALE_HOURS: i64 = 12;

#[derive(Default)]
pub struct View {
    /// What the install's `gameinfo.gi` and video.txt have applied, once read.
    pub status: Option<Result<Status, String>>,
    pub loaded: bool,
    /// The cached configs, once loaded from disk.
    pub catalog: Option<Catalog>,
    pub fetch: Fetch,
    /// The tier filter. `None` shows every tier.
    pub tier: Option<Tier>,
    /// The stop the slider's thumb is being dragged to (`Some(None)` is "All"); the list
    /// filters on release.
    pub drag_tier: Option<Option<Tier>>,
    /// The config whose page is open.
    pub open: Option<String>,
    /// Switches the player changed on a config's page, not yet applied.
    pub options: HashMap<String, Options>,
    /// Show every ignored setting on a config's page, not the first few.
    pub show_all_ignored: bool,
    pub dialog: Option<Dialog>,
    /// One line after a write: the outcome, and whether it is an error.
    pub message: Option<(String, bool)>,
    pub read_job: Job<Status>,
    pub load_job: Job<Catalog>,
    pub fetch_job: Job<(Catalog, String)>,
    pub write_job: Job<String>,
    /// The player's saved convar edits, read once.
    pub edits: Edits,
    pub edits_loaded: bool,
    pub edits_job: Job<Edits>,
    pub save_job: Job<()>,
    /// The edits changed while a save was running; write them again after it.
    pub edits_dirty: bool,
    /// An exported settings file being written, and the line it leaves.
    pub export_job: Job<String>,
    /// A settings file being read for import, with its path.
    pub import_job: Job<(String, exchange::Exchange)>,
    /// A field for edits that outlive their dialog for a frame.
    pub scratch: TextEdit,
    /// The convar editor, when it is open.
    pub editor: Option<editor::Editor>,
    /// A GameBanana config's page, when it is open.
    pub hosted: Option<hosted::Hosted>,
    /// Performance > Benchmark.
    pub benchmark: benchmark::Page,
    /// Custom presets from GitHub and Apply as written (`custom.rs`).
    pub custom: custom::Custom,
    /// CompLock's card and page (`complock.rs`).
    pub complock: complock::Page,
    /// The automatic re-apply after a game update reset gameinfo.gi, running.
    pub reapply_job: Job<Option<String>>,
    /// The comparison open, or being picked (`compare.rs`).
    pub compare: Option<compare::Compare>,
    /// The list as it last showed, kept when the parsed configs go (`release`), so a later
    /// visit draws the list at once while they are read again.
    pub rows: Vec<RowSummary>,
}

/// One list row, without the parsed config behind it: a few strings, so it outlives `release`.
#[derive(Debug, Clone, PartialEq)]
pub struct RowSummary {
    pub id: String,
    pub name: String,
    pub author: String,
    pub version: String,
    pub date: String,
    pub note: String,
    /// Why the config is in its group, from its values (`quality`); empty before its file is in.
    pub why: String,
    pub tier: Tier,
    /// Settings an apply writes; `None` while the config is still being downloaded.
    pub settings: Option<usize>,
    /// Where it comes from, as a small label: GitHub, GameBanana, a mod.
    pub source: &'static str,
    /// A GameBanana config Sigil does not hold yet: its row downloads it.
    pub to_download: bool,
    /// The newest upstream version was refused; the row shows the saved one.
    pub error: bool,
    pub testing: bool,
}

/// The small label naming where a config comes from. The page is not organised by it.
pub fn source_label(def: &performance::ConfigDef) -> &'static str {
    if def.gamebanana.is_some() {
        "GameBanana"
    } else if def.source == "mod" {
        "From a mod"
    } else {
        "GitHub"
    }
}

/// The rows for the cached configs, in list order.
pub fn summaries(s: &State, catalog: &Catalog) -> Vec<RowSummary> {
    catalog
        .configs
        .iter()
        // CompLock has its own card above the list.
        .filter(|config| config.id() != catalog::COMPLOCK_ID)
        .map(|config| RowSummary {
            id: config.id().to_string(),
            name: config.name().to_string(),
            author: config.def.author.to_string(),
            version: display_version(config),
            date: config.date.clone(),
            note: config.def.note.to_string(),
            why: config.quality().line(),
            tier: config.tier(),
            settings: Some(config.setting_count(&options_for(s, config))),
            source: source_label(config.def),
            to_download: false,
            error: catalog.errors.contains_key(config.id()),
            testing: config.def.testing,
        })
        .collect()
}

fn placeholder(def: &performance::ConfigDef) -> RowSummary {
    RowSummary {
        id: def.id.to_string(),
        name: def.name.to_string(),
        author: def.author.to_string(),
        version: String::new(),
        date: String::new(),
        note: def.note.to_string(),
        why: String::new(),
        tier: def.tier,
        settings: None,
        source: source_label(def),
        to_download: def.gamebanana.is_some(),
        error: false,
        testing: def.testing,
    }
}

/// The GitHub configs Sigil lists, named from its own catalog before the first download ends,
/// so the page shows every config at once (Deadlock Mod Manager bundles its list the same way).
pub fn placeholder_rows() -> Vec<RowSummary> {
    let mut rows: Vec<RowSummary> = catalog::CONFIGS
        .iter()
        .filter(|def| def.gamebanana.is_none() && def.id != catalog::FROM_MOD_ID && def.id != catalog::COMPLOCK_ID)
        .map(placeholder)
        .collect();
    rows.sort_by_key(|row| row.tier);
    rows
}

/// One list: the configs Sigil holds, then each GameBanana config it does not hold yet in its
/// group, so a downloaded GameBanana config is listed once.
pub fn with_hosted(mut rows: Vec<RowSummary>) -> Vec<RowSummary> {
    for def in catalog::CONFIGS.iter().filter(|def| def.gamebanana.is_some()) {
        if !rows.iter().any(|row| row.id == def.id) {
            rows.push(placeholder(def));
        }
    }
    rows.sort_by_key(|row| (row.tier, row.to_download));
    rows
}

/// What the game files say, read together so the page never shows half a state.
#[derive(Debug, Clone)]
pub struct Status {
    pub applied: Applied,
    /// What Sigil wrote to video.txt, if anything.
    pub video: Option<video::VideoRecord>,
    /// The video.txt the game reads, once the game has made one.
    pub video_path: Option<PathBuf>,
    /// How many written video values the file still holds.
    pub video_kept: usize,
    /// The ConVars values `gameinfo.gi` holds now, for the editor.
    pub values: BTreeMap<String, String>,
    /// Settings lines Sigil's config holds in `gameinfo.gi`, counted in the file itself.
    pub in_file: usize,
    /// The config the last Apply put in, when the file no longer has it (a game update or
    /// Steam's file check put Valve's file back).
    pub reset: Option<performance::AppliedRecord>,
    /// Every setting Sigil's config holds in gameinfo.gi, read from the file.
    pub changes: Vec<performance::in_file::FileChange>,
}

#[derive(Default, Clone, PartialEq)]
pub enum Fetch {
    #[default]
    Idle,
    Running,
    /// The last check failed: the page shows what the cache has.
    Failed(String),
}

#[derive(Clone)]
pub enum Dialog {
    Apply(String),
    TurnOff,
    WriteVideo(String),
    KeepVideo,
    RestoreVideo,
}

/// Open the install's gameinfo.gi in the editor chosen in Settings.
fn open_gameinfo_in_editor(st: &mut State) {
    let Some(root) = st.game_root.clone() else {
        st.performance.message = Some((tr("Set the game folder in Settings first.").to_string(), true));
        return;
    };
    let path = performance::gameinfo_path(&root);
    if !path.is_file() {
        st.performance.message = Some((
            tr("gameinfo.gi could not be read").to_string(),
            true,
        ));
        return;
    }
    crate::screens::settings::open_in_editor(st, &path);
}

fn data_dir() -> PathBuf {
    crate::data::data_dir()
}

fn simulated(st: &State) -> bool {
    st.demo || rune::is_headless()
}

/// Load the configs from the disk cache on a worker, when they are not in memory.
pub fn ensure_catalog(st: &mut State) {
    if st.performance.catalog.is_none() && !st.performance.load_job.is_running() && !simulated(st) {
        let wake = st.wake.clone();
        st.performance
            .load_job
            .start(wake, || Ok(performance::load(&data_dir())));
    }
}

/// Leaving the page: the parsed configs go (about 3 MB, measured on macOS), and come back from
/// the disk cache on the next visit (`ensure_catalog`). Kept while a load or a GitHub check runs,
/// whose result would bring them back anyway.
pub fn release(st: &mut State) {
    // Demo and headless configs are not on disk to read again.
    if simulated(st) || st.performance.load_job.is_running() || st.performance.fetch_job.is_running() {
        return;
    }
    if let Some(catalog) = &st.performance.catalog {
        st.performance.rows = summaries(st, catalog);
    }
    st.performance.catalog = None;
}

/// Read the game files, load the cache, and check GitHub when the cache is old.
pub fn start_read(st: &mut State) {
    ensure_catalog(st);
    start_reapply(st);
    complock::start_read(st);
    if !st.performance.edits_loaded && !st.performance.edits_job.is_running() {
        let wake = st.wake.clone();
        st.performance.edits_job.start(wake, || {
            Ok(edits::load(&crate::data::data_dir()))
        });
    }
    let Some(root) = st.game_root.clone() else {
        st.performance.loaded = true;
        st.performance.status = None;
        return;
    };
    if simulated(st) {
        st.performance.loaded = true;
        return;
    }
    let wake = st.wake.clone();
    st.performance.read_job.start(wake, move || {
        let path = performance::gameinfo_path(&root);
        let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let applied = performance::applied(&text);
        let values = performance::convar_values(&text);
        let data = data_dir();
        let in_file = performance::settings_in_file(&text);
        let reset = performance::reset_since_apply(&text, performance::read_record(&data).as_ref());
        let video = video::read_record(&data);
        let video_path = video::locate(&root, &deadlock_core::discovery::default_steam_roots());
        let game = performance::game_convars(&data);
        let changes = performance::in_file::changes(&text, game.as_ref());
        let video_kept = video
            .as_ref()
            .and_then(|record| {
                std::fs::read_to_string(&record.path)
                    .ok()
                    .map(|text| video::still_written(&text, record))
            })
            .unwrap_or(0);
        Ok(Status {
            applied,
            video,
            video_path,
            video_kept,
            values,
            in_file,
            reset,
            changes,
        })
    });
}

/// Check GitHub for newer versions, then reload the cache.
pub fn start_fetch(st: &mut State) {
    if simulated(st) || st.performance.fetch_job.is_running() {
        return;
    }
    st.performance.fetch = Fetch::Running;
    let wake = st.wake.clone();
    st.performance.fetch_job.start(wake, || {
        let data = data_dir();
        let report = performance::refresh(&data);
        let catalog = performance::load(&data);
        match report {
            Ok(report) => {
                let line = if report.updated.is_empty() {
                    String::new()
                } else {
                    fill(tr("Updated {}."), &[&list_names(&report.updated)])
                };
                Ok((catalog, line))
            }
            Err(error) if !catalog.is_empty() => Ok((catalog, format!("!{error}"))),
            Err(error) => Err(error.to_string()),
        }
    });
}

fn list_names(names: &[String]) -> String {
    match names.len() {
        0 => String::new(),
        1 => names[0].clone(),
        2 => format!("{} and {}", names[0], names[1]),
        n => format!("{}, {} and {} more", names[0], names[1], n - 2),
    }
}

/// The switches for a config: the player's edits, else what the file records
/// for the config that is on, else the author's defaults.
pub fn options_for(s: &State, config: &Config) -> Options {
    let mut options = match s.performance.options.get(config.id()) {
        Some(options) => options.clone(),
        None => applied_options(s, config).unwrap_or_else(|| config.default_options()),
    };
    options.edits = edits_for(s, config.id()).values.clone();
    options
}

/// The player's edits over one config.
pub fn edits_for<'a>(s: &'a State, id: &str) -> &'a performance::edits::ConfigEdits {
    s.performance.edits.for_config(id)
}

fn applied_options(s: &State, config: &Config) -> Option<Options> {
    match applied(s) {
        Some(Applied::Config {
            id,
            switches: Some((on, engine)),
            ..
        }) if id == config.id() => Some(Options {
            opt_ins: on
                .iter()
                .filter(|key| config.switchable().any(|opt| &opt.key == *key))
                .cloned()
                .collect(),
            engine: *engine,
            // The variant Sigil wrote to video.txt for this config, else the author's default.
            video: status(s)
                .and_then(|status| status.video.as_ref())
                .filter(|record| record.config == config.id())
                .map(|record| record.file.clone())
                .or_else(|| config.default_options().video),
            edits: BTreeMap::new(),
        }),
        _ => None,
    }
}

/// Video settings Sigil wrote for a config that is not the one on now (another config was applied
/// since, or a game update put Valve's gameinfo.gi back): video.txt still holds them, and the
/// summary must say so rather than read as stock or as the other config alone.
fn stray_video(s: &State) -> Option<&video::VideoRecord> {
    let status = status(s)?;
    let record = status.video.as_ref()?;
    if status.video_kept == 0 {
        return None;
    }
    match &status.applied {
        Applied::Config { id, .. } if *id == record.config => None,
        _ => Some(record),
    }
}

fn applied(s: &State) -> Option<&Applied> {
    match &s.performance.status {
        Some(Ok(status)) => Some(&status.applied),
        _ => None,
    }
}

fn applied_id(s: &State) -> Option<String> {
    match applied(s) {
        Some(Applied::Config { id, .. }) => Some(id.clone()),
        _ => None,
    }
}

fn status(s: &State) -> Option<&Status> {
    match &s.performance.status {
        Some(Ok(status)) => Some(status),
        _ => None,
    }
}

fn config<'a>(s: &'a State, id: &str) -> Option<&'a Config> {
    s.performance.catalog.as_ref()?.get(id)
}

/// The switches on the config's page differ from what is in the file.
fn pending(s: &State, config: &Config) -> bool {
    let current = options_for(s, config);
    let switches = match applied_options(s, config) {
        Some(on) => on.opt_ins != current.opt_ins || on.engine != current.engine,
        None => applied_id(s).as_deref() == Some(config.id()),
    };
    switches || edits_pending(s, config)
}

/// An edit the file does not hold: a new value, or one reset after an apply.
fn edits_pending(s: &State, config: &Config) -> bool {
    let edits = edits_for(s, config.id());
    if edits.is_empty() {
        return false;
    }
    if applied_id(s).as_deref() != Some(config.id()) {
        return true;
    }
    let Some(values) = status(s).map(|status| &status.values) else {
        return true;
    };
    let options = options_for(s, config);
    let keys: std::collections::BTreeSet<&str> = edits
        .values
        .keys()
        .map(String::as_str)
        .chain(edits.history.iter().map(|entry| entry.key.as_str()))
        .collect();
    keys.into_iter().any(|key| {
        let author = author_value(config, &options, key);
        let wanted = options
            .edits
            .get(key)
            .map(String::as_str)
            .or(author.as_deref());
        values.get(key).map(String::as_str) != wanted
    })
}

/// What the config writes for a key with no edit.
fn author_value(config: &Config, options: &Options, key: &str) -> Option<String> {
    if let Some((_, value)) = config.body.convars.iter().find(|(k, _)| k == key) {
        return Some(value.clone());
    }
    config
        .switchable()
        .find(|opt| opt.key == key)
        .filter(|opt| options.opt_ins.contains(&opt.key))
        .map(|opt| opt.value.clone())
}

/// The applied config, when Sigil holds a different file of it than the one in gameinfo.gi
/// (`performance::update_available`).
fn update_for(s: &State) -> Option<&Config> {
    let applied = applied(s)?;
    let Applied::Config { id, .. } = applied else {
        return None;
    };
    let config = config(s, id)?;
    performance::update_available(applied, config).then_some(config)
}

fn start_apply(st: &mut State, id: String) {
    st.performance.dialog = None;
    if busy_writing(st) {
        return;
    }
    let Some(config) = config(st, &id).cloned() else {
        return;
    };
    let options = options_for(st, &config);
    st.performance.options.remove(&id);
    // As Deadlock Mod Manager does, the config's video settings go into the video.txt the game
    // reads with every Apply, when it ships them and the game has made that file.
    let video_path = status(st).and_then(|status| status.video_path.clone());
    let video = config
        .video(options.video.as_deref())
        .cloned()
        .zip(video_path.clone());
    crate::screens::settings::product::perf_config(st, config.id(), &config.version);
    let Some(root) = st.game_root.clone() else {
        return;
    };
    if simulated(st) {
        let commit = config.commit[..12.min(config.commit.len())].to_string();
        set_applied(
            st,
            Applied::Config {
                id: config.id().to_string(),
                version: config.version.clone(),
                commit,
                switches: Some((options.opt_ins.clone(), options.engine)),
            },
        );
        if let Some(Ok(status)) = &mut st.performance.status {
            status.values = exchange::effective(&config, &options).into_iter().collect();
            if let Some((set, path)) = &video {
                status.video_kept = set.settings.len();
                status.video = Some(video::VideoRecord {
                    config: config.id().to_string(),
                    file: set.file.clone(),
                    path: path.clone(),
                    original: Default::default(),
                    written: set.settings.iter().cloned().collect(),
                });
            }
        }
        st.performance.message = Some((written_line(config.name(), video.is_some(), false), false));
        return;
    }
    let wake = st.wake.clone();
    st.performance.write_job.start(wake, move || {
        let (report, video) = performance::apply_config(
            &root,
            &data_dir(),
            &config,
            &options,
            video_path.as_deref(),
            &deadlock_core::util::now_iso(),
        )
        .map_err(|e| e.to_string())?;
        let running = deadlock_core::launch::game_running();
        let _ = &report;
        let mut line = written_line(config.name(), matches!(video, Some(Ok(_))), running);
        if let Some(Err(error)) = video {
            // gameinfo.gi is on and checked; a video.txt failure is said, not undone.
            line.push(' ');
            line.push_str(&fill(tr("video.txt was not changed: {}"), &[&error.to_string()]));
        }
        Ok(line)
    });
}

/// A write or the re-apply after a reset is running: nothing else may start one.
fn busy_writing(s: &State) -> bool {
    s.performance.write_job.is_running() || s.performance.reapply_job.is_running()
}

/// The one line after an Apply. The read-back check ran; only a failure says more.
fn written_line(name: &str, video: bool, running: bool) -> String {
    let files = if video { tr("gameinfo.gi and video.txt") } else { "gameinfo.gi" };
    if running {
        fill(tr("{} applied to {}. Restart Deadlock for it to take effect."), &[name, files])
    } else {
        fill(tr("{} applied to {}. Takes effect the next time Deadlock starts."), &[name, files])
    }
}

/// A game update or Steam's file check put Valve's gameinfo.gi back while a config was on: put
/// it back on, as Deadlock Mod Manager does, from a worker. Runs when the page opens and when
/// Sigil's window comes back; launching from Sigil does the same before Steam starts.
pub fn start_reapply(st: &mut State) {
    if simulated(st) || st.performance.reapply_job.is_running() || st.performance.write_job.is_running() {
        return;
    }
    let Some(root) = st.game_root.clone() else {
        return;
    };
    let wake = st.wake.clone();
    st.performance.reapply_job.start(wake, move || {
        performance::reapply_after_reset(&root, &data_dir(), &deadlock_core::util::now_iso())
            .map_err(|error| error.to_string())
    });
}

/// Forget the reset notice without applying again. App data only.
fn dismiss_reset(st: &mut State) {
    if let Some(Ok(status)) = &mut st.performance.status {
        status.reset = None;
    }
    if !simulated(st) {
        let _ = performance::dismiss_record(&data_dir());
    }
}

fn set_applied(st: &mut State, applied: Applied) {
    match &mut st.performance.status {
        Some(Ok(status)) => status.applied = applied,
        other => {
            *other = Some(Ok(Status {
                applied,
                video: None,
                video_path: None,
                video_kept: 0,
                values: BTreeMap::new(),
                in_file: 0,
                reset: None,
                changes: Vec::new(),
            }))
        }
    }
}

fn start_turn_off(st: &mut State) {
    st.performance.dialog = None;
    if st.performance.write_job.is_running() {
        return;
    }
    let Some(root) = st.game_root.clone() else {
        return;
    };
    if simulated(st) {
        set_applied(st, Applied::None);
        if let Some(Ok(status)) = &mut st.performance.status {
            status.video = None;
        }
        st.performance.message = Some((tr("Stock settings are back.").into(), false));
        return;
    }
    let wake = st.wake.clone();
    st.performance.write_job.start(wake, move || {
        let video = performance::turn_off(&root, &data_dir()).map_err(|e| e.to_string())?;
        Ok(if video {
            tr("Stock settings are back, in gameinfo.gi and video.txt.").to_string()
        } else {
            tr("Stock settings are back.").to_string()
        })
    });
}

fn start_write_video(st: &mut State, id: String) {
    st.performance.dialog = None;
    let Some(config) = config(st, &id).cloned() else {
        return;
    };
    let options = options_for(st, &config);
    let Some(set) = config.video(options.video.as_deref()).cloned() else {
        return;
    };
    let Some(path) = status(st).and_then(|status| status.video_path.clone()) else {
        return;
    };
    if simulated(st) {
        if let Some(Ok(status)) = &mut st.performance.status {
            status.video_kept = set.settings.len();
            status.video = Some(video::VideoRecord {
                config: id,
                file: set.file.clone(),
                path,
                original: Default::default(),
                written: set.settings.iter().cloned().collect(),
            });
        }
        st.performance.message = Some((
            tr("Video settings written. Your old video.txt is backed up.").into(),
            false,
        ));
        return;
    }
    let wake = st.wake.clone();
    st.performance.write_job.start(wake, move || {
        let count = video::apply_install(&data_dir(), &path, &id, &set.file, &set.settings)
            .map_err(|e| e.to_string())?;
        Ok(format!(
            "{count} video setting{} written. Your old video.txt is backed up next to it.",
            if count == 1 { "" } else { "s" }
        ))
    });
}

fn start_keep_video(st: &mut State) {
    st.performance.dialog = None;
    if simulated(st) {
        if let Some(Ok(status)) = &mut st.performance.status {
            status.video = None;
        }
        st.performance.message = Some((tr("Kept. Sigil will not change these values back.").into(), false));
        return;
    }
    let wake = st.wake.clone();
    st.performance.write_job.start(wake, || {
        video::keep_install(&data_dir())
            .map(|_| tr("Kept. Sigil will not change these values back.").to_string())
            .map_err(|error| error.to_string())
    });
}

fn start_restore_video(st: &mut State) {
    st.performance.dialog = None;
    if simulated(st) {
        if let Some(Ok(status)) = &mut st.performance.status {
            status.video = None;
        }
        st.performance.message = Some((tr("Your video settings are back.").into(), false));
        return;
    }
    let wake = st.wake.clone();
    st.performance.write_job.start(wake, || {
        video::revert_install(&data_dir())
            .map(|_| tr("Your video settings are back.").to_string())
            .map_err(|e| e.to_string())
    });
}

/// Take finished jobs. Returns true when the screen changed.
pub fn poll(st: &mut State) -> bool {
    let mut changed = false;
    if let Some(result) = st.performance.edits_job.try_take() {
        st.performance.edits = result.unwrap_or_default();
        st.performance.edits_loaded = true;
        changed = true;
    }
    if let Some(result) = st.performance.save_job.try_take() {
        if let Err(error) = result {
            st.performance.message = Some((error, true));
        }
        if st.performance.edits_dirty {
            editor::start_save(st);
        }
        changed = true;
    }
    if let Some(result) = st.performance.load_job.try_take() {
        if let Ok(catalog) = result {
            let stale = performance::needs_refresh(&data_dir(), STALE_HOURS);
            st.performance.catalog = Some(catalog);
            if stale {
                start_fetch(st);
            }
        }
        changed = true;
    }
    if let Some(result) = st.performance.fetch_job.try_take() {
        match result {
            Ok((catalog, line)) => {
                st.performance.catalog = Some(catalog);
                st.performance.fetch = match line.strip_prefix('!') {
                    Some(error) => Fetch::Failed(error.to_string()),
                    None => Fetch::Idle,
                };
            }
            Err(error) => st.performance.fetch = Fetch::Failed(error),
        }
        crate::screens::autoexec_convars::reload_if_empty(st);
        changed = true;
    }
    if let Some(result) = st.performance.read_job.try_take() {
        st.performance.status = Some(result);
        st.performance.loaded = true;
        changed = true;
    }
    if let Some(result) = st.performance.reapply_job.try_take() {
        match result {
            Ok(Some(name)) => {
                crate::notify::push(
                    st,
                    crate::notify::Notice::success(fill(tr("{} re-applied after a game update"), &[&name])),
                );
                start_read(st);
            }
            Ok(None) => {}
            Err(error) => st.performance.message = Some((error, true)),
        }
        changed = true;
    }
    if let Some(result) = st.performance.write_job.try_take() {
        st.performance.message = Some(match result {
            Ok(line) => (line, false),
            Err(error) => (error, true),
        });
        start_read(st);
        changed = true;
    }
    changed |= editor::poll(st);
    changed |= hosted::poll(st);
    changed |= complock::poll(st);
    changed |= benchmark::poll(st);
    changed |= custom::poll(st);
    changed
}

pub fn view(s: &State, u: &Ui) -> El {
    if s.performance.benchmark.open {
        return scroll("perf-bench", benchmark::view(s, u));
    }
    if let Some(compare) = &s.performance.compare
        && let Some(b) = &compare.b
    {
        return scroll("perf-compare", compare::view(s, u, compare, b));
    }
    if s.performance.hosted.is_some() {
        return scroll("perf-hosted", hosted::view(s, u));
    }
    if s.performance.complock.open {
        return scroll("perf-complock", complock::view(s, u));
    }
    if s.performance.editor.is_some() {
        return scroll("perf-editor", editor::view(s, u));
    }
    if let Some(id) = s.performance.open.clone()
        && let Some(config) = config(s, &id)
    {
        return scroll("perf-detail", detail::page(s, u, config));
    }
    scroll("perf-list", list_page(s, u))
}

fn scroll(key: &str, page: El) -> El {
    crate::ui::Ui::new().scroll_area(col()
        .key(format!("{key}-scroll"))
        .w_full()
        .h_full()
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(page))
}

fn page(key: &str) -> El {
    col()
        .key(key.to_string())
        .w_full()
        .px(PAGE_X)
        .pt(PAGE_TOP)
        .pb(48.0)
        .gap(24.0)
}

// --- list -------------------------------------------------------------------

fn list_page(s: &State, u: &Ui) -> El {
    let fetching = s.performance.fetch == Fetch::Running;
    let refresh = u
        .icon_button(&icons::REFRESH_CW, tr("Check GitHub for new versions"))
        .key("perf-refresh")
        .opacity(if fetching { 0.4 } else { 1.0 })
        .cursor(rune::Cursor::Pointer)
        .on_press(|st: &mut State| {
            start_fetch(st);
            start_read(st);
        });
    let mut actions = row().gap(8.0).center_y();
    if s.game_detected && s.game_root.is_some() {
        actions = actions.child(
            u.icon_action(&icons::GAUGE, tr("Benchmark"), ActionKind::Secondary)
                .key("perf-benchmark")
                .cursor(rune::Cursor::Pointer)
                .on_press(benchmark::open),
        );
        actions = actions.child(
            u.icon_action(&icons::SQUARE_PEN, tr("Edit in editor"), ActionKind::Secondary)
                .key("perf-edit-external")
                .cursor(rune::Cursor::Pointer)
                .on_press(open_gameinfo_in_editor),
        );
    }
    actions = actions.child(custom::add_button(u)).child(refresh);
    let mut page = page("perf-page").child(u.page_head(
        "",
        tr("Performance"),
        "",
        Some(actions),
    ));

    if !s.game_detected {
        return page.child(u.empty_state(
            "",
            tr("Deadlock was not found"),
            tr("Performance configs are written into the game's gameinfo.gi. Set the game folder in Settings."),
            Some(
                u.action(tr("Open Settings"), ActionKind::Secondary)
                    .cursor(rune::Cursor::Pointer)
                    .on_press(|st: &mut State| st.go(Screen::Settings)),
            ),
        ));
    }

    page = page.child(current(s, u));
    let loading = s.performance.catalog.is_none() && s.performance.load_job.is_running();
    let rows = match s.performance.catalog.as_ref().filter(|c| !c.is_empty()) {
        Some(catalog) => with_hosted(summaries(s, catalog)),
        // Back on the page after it let the configs go: the list as it last showed, while
        // the cache is read again in the background.
        None if !s.performance.rows.is_empty() => s.performance.rows.clone(),
        // The first download, or the first read of the cache: every config Sigil lists,
        // filled in as it arrives.
        None if loading || s.performance.fetch != Fetch::Idle => {
            if let Fetch::Failed(_) = s.performance.fetch
                && !loading
            {
                return page.child(first_run(s, u));
            }
            with_hosted(placeholder_rows())
        }
        None => return page.child(first_run(s, u)),
    };
    page = page.child(complock::card(s, u));
    if let Some(hide) = custom::hide_choice(s, u) {
        page = page.child(hide);
    }
    page.child(toolbar(s, u, &rows))
        .child(groups(s, u, &rows))
        .child(
            text(tr("GitHub configs come from OptimizationLock and OptiLock, shared by their authors under GPL-3.0. GameBanana configs stay on their pages."))
                .font(SMALL)
                .color(u.muted)
                .wrap(),
        )
}

/// No cached configs yet: fetching, or the first fetch failed.
fn first_run(s: &State, u: &Ui) -> El {
    match &s.performance.fetch {
        Fetch::Failed(error) => u.empty_state(
            "",
            tr("Could not reach GitHub"),
            &if error.contains("rate limit") {
                error.clone()
            } else {
                tr("Sigil downloads the configs from their authors once, then works offline. Check your connection and try again.").to_string()
            },
            Some(
                u.action(tr("Try again"), ActionKind::Secondary)
                    .key("perf-retry")
                    .cursor(rune::Cursor::Pointer)
                    .on_press(|st: &mut State| start_fetch(st)),
            ),
        ),
        _ => u.empty_state(
            "",
            tr("Getting configs from GitHub"),
            tr("This happens once. After that the page works offline."),
            None,
        ),
    }
}

/// The config that is on, or stock. The state the whole page is about.
fn current(s: &State, u: &Ui) -> El {
    let busy = s.performance.write_job.is_running();
    let mut actions: Vec<El> = Vec::new();
    // What the applied config does for the player, between the title and the facts.
    let mut trade = String::new();
    // CompLock is on: its own page holds the actions.
    let mut complock_on = false;
    let (title, detail, dot): (String, String, Color) = match &s.performance.status {
        None if !s.performance.loaded => (
            tr("Reading gameinfo.gi").into(),
            String::new(),
            Color::WHITE.alpha(0.22),
        ),
        None => (
            tr("Stock settings").into(),
            String::new(),
            Color::WHITE.alpha(0.22),
        ),
        Some(Err(error)) => (
            tr("gameinfo.gi could not be read").into(),
            error.clone(),
            u.rose,
        ),
        Some(Ok(status)) => match &status.applied {
            Applied::Foreign => (
                tr("Grimoire has a config on").into(),
                tr("Turn it off in Grimoire before picking one here.").into(),
                u.amber,
            ),
            Applied::None if status.reset.is_some() => {
                let Some(record) = status.reset.clone() else { unreachable!("checked by the guard") };
                if record.id == catalog::COMPLOCK_ID {
                    actions.push(
                        u.action(tr("Open CompLock"), ActionKind::Primary)
                            .key("perf-reapply-complock")
                            .cursor(rune::Cursor::Pointer)
                            .on_press(complock::open),
                    );
                } else if config(s, &record.id).is_some() {
                    let id = record.id.clone();
                    actions.push(
                        u.action(tr("Apply again"), ActionKind::Primary)
                            .key("perf-reapply")
                            .cursor(rune::Cursor::Pointer)
                            .on_press(move |st: &mut State| ask_apply(st, &id)),
                    );
                }
                actions.push(
                    u.action(tr("Dismiss"), ActionKind::Ghost)
                        .key("perf-reset-dismiss")
                        .cursor(rune::Cursor::Pointer)
                        .on_press(dismiss_reset),
                );
                (
                    fill(tr("{} is no longer in gameinfo.gi"), &[&record.name]),
                    tr("A game update or Steam's file check put Valve's file back. The game runs stock until you apply again.").into(),
                    u.amber,
                )
            }
            Applied::None => (
                tr("Stock settings").into(),
                if s.performance
                    .catalog
                    .as_ref()
                    .is_some_and(|c| !c.is_empty())
                {
                    tr("The game runs as Valve ships it. Pick a config below to raise your frame rate.").into()
                } else {
                    tr("The game runs as Valve ships it.").into()
                },
                Color::WHITE.alpha(0.22),
            ),
            Applied::Config { id, .. } => {
                let found = config(s, id);
                let def = catalog::config(id);
                let name = def
                    .map(|d| d.name.to_string())
                    .unwrap_or_else(|| id.clone());
                // Line two: what it does for the player, with its group.
                if let Some(tier) = found.map(Config::tier).or(def.map(|def| def.tier)) {
                    trade = match found {
                        Some(config) => format!("{}. {}", tr(tier.label()), config.quality().line()),
                        None => tr(tier.label()).to_string(),
                    };
                }
                let mut parts = Vec::new();
                if let Some(config) = found {
                    parts.push(display_version(config));
                    let options =
                        applied_options(s, config).unwrap_or_else(|| config.default_options());
                    // Counted in the file itself, so it says what the game will read.
                    let in_file = status.in_file;
                    parts.push(if in_file > 0 {
                        fill(tr("{} settings in gameinfo.gi"), &[&in_file.to_string()])
                    } else {
                        fill(tr("{} settings"), &[&config.setting_count(&options).to_string()])
                    });
                }
                if status
                    .video
                    .as_ref()
                    .is_some_and(|record| &record.config == id)
                {
                    parts.push(tr("video settings written").into());
                }
                if id.as_str() == catalog::COMPLOCK_ID {
                    // CompLock's mods and lines are managed together on its own page.
                    actions.push(
                        u.action(tr("Open CompLock"), ActionKind::Secondary)
                            .key("perf-current-complock")
                            .cursor(rune::Cursor::Pointer)
                            .on_press(complock::open),
                    );
                    complock_on = true;
                } else if let Some(newer) = update_for(s) {
                    parts.push(fill(tr("{} is out"), &[&display_version(newer)]));
                    let update_id = newer.id().to_string();
                    actions.push(
                        u.action(tr("Update"), ActionKind::Primary)
                            .key("perf-update")
                            .cursor(rune::Cursor::Pointer)
                            .on_press(move |st: &mut State| ask_apply(st, &update_id)),
                    );
                }
                let open_id = id.clone();
                if !complock_on {
                actions.push(
                    u.action(tr("What changed"), ActionKind::Ghost)
                        .key("perf-current-details")
                        .cursor(rune::Cursor::Pointer)
                        .on_press(move |st: &mut State| {
                            st.performance.open = Some(open_id.clone())
                        }),
                );
                actions.push(
                    u.icon_action(&icons::POWER, tr("Turn off"), ActionKind::Secondary)
                        .key("perf-turn-off")
                        .cursor(rune::Cursor::Pointer)
                        .on_press(|st: &mut State| {
                            if !st.performance.write_job.is_running() {
                                st.performance.dialog = Some(Dialog::TurnOff);
                            }
                        }),
                );
                }
                (
                    fill(tr("{} is on"), &[&name]),
                    dots(&parts),
                    crate::ui::switch_green(),
                )
            }
        },
    };
    // Stock reads as an empty square; on, foreign and errors fill it with their colour.
    let stock = dot == Color::WHITE.alpha(0.22);
    let mark = el()
        .size(8.0, 8.0)
        .radius(1.0)
        .fill(if stock { Color::TRANSPARENT } else { dot })
        .border(1.0, if stock { u.muted } else { dot })
        .a11y_hidden();
    let has_trade = !trade.is_empty();
    let mut text_col = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .child(
            row()
                .h(20.0)
                .gap(10.0)
                .center_y()
                .child(mark)
                .child(text(title).font(BODY_MED).color(u.ink).truncate()),
        );
    if has_trade {
        text_col = text_col.child(
            row().h(18.0).pl(18.0).child(text(trade).font(BODY).color(u.prose).truncate()),
        );
    }
    text_col = text_col.child(
        row()
            .h(16.0)
            .pl(18.0)
            .child(text(detail).font(SMALL).color(u.muted).truncate()),
    );
    // The action slot keeps its width when empty or busy, so the text never reflows.
    let mut slot = row().min_w(216.0).h(32.0).gap(8.0).center_y().justify_end();
    if busy {
        slot = slot.child(text(tr("Writing")).font(SMALL).color(u.muted));
    } else {
        for action in actions {
            slot = slot.child(action);
        }
    }
    let bar = row()
        .key("perf-current")
        .w_full()
        .h(if has_trade { 76.0 } else { 56.0 })
        .px(12.0)
        .gap(12.0)
        .center_y()
        .radius(crate::ui::r(4.0))
        .fill(u.raised)
        .border(1.0, u.hair)
        .child(text_col)
        .child(slot);
    let mut out = col().w_full().gap(8.0).child(bar);
    if let Some(record) = stray_video(s) {
        let name = catalog::config(&record.config)
            .map(|def| def.name.to_string())
            .unwrap_or_else(|| record.config.clone());
        out = out.child(
            row()
                .key("perf-stray-video")
                .w_full()
                .gap(12.0)
                .center_y()
                .child(
                    text(fill(
                        tr("video.txt still holds the video settings Sigil wrote for {}."),
                        &[&name],
                    ))
                    .font(SMALL)
                    .color(u.amber)
                    .grow(1.0)
                    .min_w(0.0)
                    .wrap(),
                )
                .child(
                    u.action(tr("Restore video settings"), ActionKind::Ghost)
                        .key("perf-stray-video-restore")
                        .cursor(rune::Cursor::Pointer)
                        .on_press(|st: &mut State| {
                            if !st.performance.write_job.is_running() {
                                st.performance.dialog = Some(Dialog::RestoreVideo);
                            }
                        }),
                ),
        );
    }
    if let Some((line, error)) = &s.performance.message {
        out = out.child(
            text(line.clone())
                .font(SMALL)
                .color(if *error { u.rose } else { u.muted })
                .wrap(),
        );
    }
    out
}

/// A config's version as a player reads it. GameBanana configs keep the file
/// name, which says what the download is.
fn display_version(config: &Config) -> String {
    // A mod's own gameinfo keeps the mod's name, like a GameBanana file name.
    if config.def.gamebanana.is_some() || config.source.id == "mod" {
        if config.version.is_empty() {
            String::new()
        } else {
            config.version.clone()
        }
    } else {
        version_label(&config.version)
    }
}

/// `v3.9`, `v6.1d`; empty for a config that states no version (its cache
/// knows it by commit, which says nothing to a player: the date does).
fn version_label(version: &str) -> String {
    let hash = version.len() == 7 && version.bytes().all(|b| b.is_ascii_hexdigit());
    if hash || version.is_empty() {
        String::new()
    } else if version.starts_with('v') {
        version.to_string()
    } else {
        format!("v{version}")
    }
}

/// Non-empty parts joined with a middle dot.
fn dots(parts: &[String]) -> String {
    parts
        .iter()
        .filter(|part| !part.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(" · ")
}

/// The looks to frames scale, in place of the old tier filter.
fn toolbar(s: &State, u: &Ui, rows: &[RowSummary]) -> El {
    let on = applied_id(s)
        .and_then(|id| rows.iter().find(|r| r.id == id))
        .map(|r| r.tier);
    // How fresh the configs are, under the slider's readout.
    let fresh = freshness_line(s).0;
    scale::view(s, u, rows, on, fresh)
}

fn freshness_line(s: &State) -> (String, bool) {
    let checked = s
        .performance
        .catalog
        .as_ref()
        .and_then(|catalog| catalog.checked_at.as_deref())
        .and_then(performance::minutes_since)
        .map(ago);
    match (&s.performance.fetch, checked) {
        (Fetch::Running, None) => (tr("Downloading the configs from their authors on GitHub").to_string(), false),
        (Fetch::Running, _) => (tr("Checking GitHub for new versions").to_string(), false),
        (Fetch::Failed(_), Some(ago)) => (fill(tr("Offline. Showing configs saved {}"), &[&ago]), true),
        (Fetch::Failed(_), None) => (tr("Offline. Showing saved configs").to_string(), true),
        (Fetch::Idle, Some(ago)) => (fill(tr("Checked GitHub {}"), &[&ago]), false),
        (Fetch::Idle, None) => (String::new(), false),
    }
}

fn ago(minutes: i64) -> String {
    match minutes {
        m if m < 2 => tr("just now").into(),
        m if m < 60 => fill(tr("{} minutes ago"), &[&m.to_string()]),
        m if m < 120 => tr("an hour ago").into(),
        m if m < 60 * 48 => fill(tr("{} hours ago"), &[&(m / 60).to_string()]),
        m => fill(tr("{} days ago"), &[&(m / (60 * 24)).to_string()]),
    }
}

/// One group per tier, lighter first: the list is the scale. Where a config comes from is a
/// small label on its row, never a section of its own.
fn groups(s: &State, u: &Ui, rows: &[RowSummary]) -> El {
    let on = applied_id(s);
    let mut out = col().w_full().gap(16.0);
    for tier in Tier::ALL {
        if s.performance.tier.is_some_and(|wanted| wanted != tier) {
            continue;
        }
        let configs: Vec<&RowSummary> = rows
            .iter()
            .filter(|r| r.tier == tier)
            .filter(|r| !custom::hides_builtins(s) || custom::is_custom(&r.id))
            .collect();
        if configs.is_empty() {
            continue;
        }
        let count = configs.len();
        let mut list = col().w_full();
        for config in configs {
            list = list.child(config_row(s, u, config, on.as_deref() == Some(config.id.as_str())));
        }
        out = out.child(
            col()
                .w_full()
                .child(
                    row()
                        .w_full()
                        .h(32.0)
                        .gap(12.0)
                        .center_y()
                        .border_sides([0.0, 0.0, 1.0, 0.0], u.hair)
                        .child(
                            row()
                                .gap(6.0)
                                .center_y()
                                .child(text(tr(tier.label())).font(BODY_MED).color(u.ink))
                                .child(text(count.to_string()).font(SMALL_NUM).color(u.muted)),
                        )
                        .child(text(tr(tier.blurb())).font(SMALL).color(u.muted).truncate()),
                )
                .child(list),
        );
    }
    out
}

/// Open a row: the config's page, or a GameBanana config's download page.
fn open_row(st: &mut State, id: &str, to_download: bool) {
    if to_download {
        hosted::open(st, id);
    } else {
        st.performance.open = Some(id.to_string());
        st.performance.show_all_ignored = false;
    }
}

/// A config row: what it is and where from, what it does for the player, its state, and one
/// action. The whole row opens the config's page.
fn config_row(s: &State, u: &Ui, config: &RowSummary, is_on: bool) -> El {
    let id = config.id.clone();
    let mut name = row()
        .h(20.0)
        .gap(8.0)
        .center_y()
        .child(text(config.name.clone()).font(BODY_MED).color(u.ink).truncate());
    if config.id == catalog::DEFAULT_ID {
        name = name.child(chip(u, tr("Recommended")));
    }
    if config.testing {
        name = name.child(chip(u, tr("Testing")));
    }
    let meta = dots(&[
        config.author.clone(),
        tr(config.source).to_string(),
        short_date(&config.date),
    ]);
    // What it does for the player leads; the author's own note is on the config's page.
    let trade = if config.error {
        tr("Could not update from GitHub. Showing the last saved version.").to_string()
    } else if !config.why.is_empty() {
        config.why.clone()
    } else {
        config.note.clone()
    };
    let update = is_on && update_for(s).is_some();
    // The state slot is reserved on every row, so a state never pushes the columns.
    let mut state = row().w(120.0).gap(6.0).center_y();
    if is_on {
        state = state
            .child(
                el().size(8.0, 8.0)
                    .radius(1.0)
                    .fill(if update { u.amber } else { crate::ui::switch_green() })
                    .a11y_hidden(),
            )
            .child(
                text(if update { tr("Update available") } else { tr("Applied") })
                    .font(LABEL)
                    .color(u.ink),
            );
    }
    let busy = s.performance.write_job.is_running() || matches!(applied(s), Some(Applied::Foreign));
    let apply_id = id.clone();
    let action = if config.to_download {
        let open_id = id.clone();
        u.action_m(tr("Download"), ActionKind::Secondary)
            .key(format!("perf-row-download-{id}"))
            .cursor(rune::Cursor::Pointer)
            .on_press(move |st: &mut State| hosted::open(st, &open_id))
    } else if update {
        u.action_m(tr("Update"), ActionKind::Primary)
            .key(format!("perf-row-update-{id}"))
            .cursor(rune::Cursor::Pointer)
            .on_press(move |st: &mut State| ask_apply(st, &apply_id))
    } else if is_on {
        let open_id = id.clone();
        u.action_m(tr("Details"), ActionKind::Ghost)
            .key(format!("perf-row-details-{id}"))
            .cursor(rune::Cursor::Pointer)
            .on_press(move |st: &mut State| open_row(st, &open_id, false))
    } else {
        u.action_m(tr("Apply"), ActionKind::Secondary)
            .key(format!("perf-row-apply-{id}"))
            .disabled(busy || config.settings.is_none())
            .opacity(if busy || config.settings.is_none() { 0.45 } else { 1.0 })
            .cursor(rune::Cursor::Pointer)
            .on_press(move |st: &mut State| ask_apply(st, &apply_id))
    };
    let compare_id = id.clone();
    let compare = u
        .icon_button(&icons::GIT_COMPARE, tr("Compare"))
        .key(format!("perf-row-compare-{id}"))
        .size(crate::ui::CONTROL_M, crate::ui::CONTROL_M)
        .disabled(config.settings.is_none())
        .opacity(if config.settings.is_none() { 0.0 } else { 1.0 })
        .on_press(move |st: &mut State| compare::pick(st, &compare_id));
    let to_download = config.to_download;
    u.pressable(
        row()
            .key(format!("perf-row-{id}"))
            .w_full()
            .h(56.0)
            .gap(16.0)
            .center_y()
            .border_sides([0.0, 0.0, 1.0, 0.0], u.hair)
            .focusable(true)
            .role("button")
            .label(format!("{}, {}", config.name, tr(config.tier.label()))),
    )
    .on_press(move |st: &mut State| open_row(st, &id, to_download))
    .child(
        col()
            .w(240.0)
            .min_w(0.0)
            .gap(2.0)
            .child(name)
            .child(text(meta).font(SMALL).color(u.muted).truncate()),
    )
    .child(
        col()
            .grow(1.0)
            .min_w(0.0)
            .gap(2.0)
            .child(
                text(trade)
                    .font(BODY)
                    .color(if config.error { u.amber } else { u.prose })
                    .truncate(),
            ),
    )
    .child(state)
    .child(row().w(96.0).justify_end().child(action))
    .child(compare)
}

/// Open the Apply confirm, unless a write runs or another tool's config is in the file.
fn ask_apply(st: &mut State, id: &str) {
    if busy_writing(st) || matches!(applied(st), Some(Applied::Foreign)) {
        return;
    }
    st.performance.dialog = Some(Dialog::Apply(id.to_string()));
}

/// A small squared tag beside a name: "Recommended", "Testing".
fn chip(u: &Ui, label: &str) -> El {
    row()
        .h(20.0)
        .px(6.0)
        .center()
        .radius(2.0)
        .fill(u.over.alpha(0.08))
        .child(text(label.to_string()).font(crate::ui::MICRO).color(u.muted))
}

/// A `2026-11-07` config date in the chosen date format.
fn short_date(date: &str) -> String {
    crate::prefs::show_stamp_date(date).unwrap_or_else(|| date.to_string())
}

/// The button that opens the convar editor.
fn edit_button(u: &Ui, config: &Config) -> El {
    let id = config.id().to_string();
    u.icon_action(
        &icons::SLIDERS_HORIZONTAL,
        tr("Edit settings"),
        ActionKind::Secondary,
    )
    .key("perf-edit-settings")
    .cursor(rune::Cursor::Pointer)
    .on_press(move |st: &mut State| editor::open(st, &id))
}

// --- detail -----------------------------------------------------------------

fn open_url(url: &str) {
    if rune::is_headless() {
        return;
    }
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let _ = deadlock_core::util::hidden_command("cmd")
        .args(["/C", "start", "", url])
        .spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

// --- dialogs ------------------------------------------------------------------

pub fn dialog(s: &State, u: &Ui) -> Option<El> {
    if let Some(shell) = editor::dialog(s, u) {
        return Some(shell);
    }
    if let Some(shell) = custom::dialog(s, u) {
        return Some(shell);
    }
    if let Some(shell) = compare::dialog(s, u) {
        return Some(shell);
    }
    if let Some(shell) = complock::dialog(s, u) {
        return Some(shell);
    }
    let dialog = s.performance.dialog.clone()?;
    let (title, lines, confirm): (String, Vec<String>, El) = match &dialog {
        Dialog::Apply(id) => {
            let config = config(s, id)?;
            let options = options_for(s, config);
            let current = applied_id(s);
            let video = config.video(options.video.as_deref()).is_some()
                && status(s).is_some_and(|status| status.video_path.is_some());
            let mut lines = vec![fill(
                if video {
                    tr("Writes {} settings to gameinfo.gi and video.txt. Turn off puts both back.")
                } else {
                    tr("Writes {} settings to gameinfo.gi. Turn off puts it back.")
                },
                &[&config.setting_count(&options).to_string()],
            )];
            let off = config.switchable().count()
                - config
                    .switchable()
                    .filter(|opt| options.opt_ins.contains(&opt.key))
                    .count();
            if off > 0 {
                lines.push(format!(
                    "{off} author switch{} off, as set on the config's page.",
                    if off == 1 { " stays" } else { "es stay" }
                ));
            }
            let replaces = current
                .filter(|current| current != id)
                .and_then(|current| catalog::config(&current))
                .map(|other| fill(tr("Replaces {}. "), &[other.name]))
                .unwrap_or_default();
            lines.push(format!(
                "{replaces}Takes effect the next time you start the game."
            ));
            let id = id.clone();
            (
                if applied_id(s).as_deref() == Some(config.id()) {
                    fill(tr("Apply changes to {}?"), &[config.name()])
                } else {
                    fill(tr("Apply {}?"), &[config.name()])
                },
                lines,
                u.action(tr("Apply"), ActionKind::Primary)
                    .key("perf-confirm-apply")
                    .cursor(rune::Cursor::Pointer)
                    .on_press(move |st: &mut State| start_apply(st, id.clone())),
            )
        }
        Dialog::TurnOff => {
            let mut lines = vec!["gameinfo.gi goes back to its stock values.".to_string()];
            if status(s).is_some_and(|status| status.video.is_some()) {
                lines.push(tr("The video settings Sigil wrote go back too.").into());
            }
            (
                tr("Turn off the performance config?").to_string(),
                lines,
                u.action(tr("Turn off"), ActionKind::Primary)
                    .key("perf-confirm-off")
                    .cursor(rune::Cursor::Pointer)
                    .on_press(|st: &mut State| start_turn_off(st)),
            )
        }
        Dialog::WriteVideo(id) => {
            let config = config(s, id)?;
            let options = options_for(s, config);
            let set = config.video(options.video.as_deref())?;
            let path = status(s)?.video_path.clone()?;
            let id = id.clone();
            (
                tr("Write video settings?").to_string(),
                vec![
                    fill(
                        tr("Sets {} graphics settings in your video.txt. Resolution, window mode, V-Sync and frame cap stay yours."),
                        &[&set.settings.len().to_string()],
                    ),
                    tr("A backup is kept, and Restore puts your values back.").into(),
                    path.display().to_string(),
                ],
                u.action(tr("Write"), ActionKind::Primary)
                    .key("perf-confirm-video")
                    .cursor(rune::Cursor::Pointer)
                    .on_press(move |st: &mut State| start_write_video(st, id.clone())),
            )
        }
        Dialog::KeepVideo => (
            tr("Keep these video settings?").to_string(),
            vec![
                tr("Leaves video.txt as it is and stops Sigil from changing these values back. Restore and Turn off will no longer revert them.").into(),
            ],
            u.action(tr("Keep"), ActionKind::Primary)
                .key("perf-confirm-keep")
                .cursor(rune::Cursor::Pointer)
                .on_press(|st: &mut State| start_keep_video(st)),
        ),
        Dialog::RestoreVideo => (
            tr("Restore your video settings?").to_string(),
            vec![
                tr("Puts back every video setting Sigil changed, unless you changed it in game since.").into(),
            ],
            u.action(tr("Restore"), ActionKind::Primary)
                .key("perf-confirm-restore")
                .cursor(rune::Cursor::Pointer)
                .on_press(|st: &mut State| start_restore_video(st)),
        ),
    };
    let mut body = col()
        .w_full()
        .gap(8.0)
        .child(text(title.clone()).font(H1).color(u.ink));
    for line in lines {
        body = body.child(text(line).font(BODY).color(u.muted).wrap_anywhere());
    }
    body = body.child(el().h(12.0)).child(
        row()
            .w_full()
            .gap(8.0)
            .child(spacer())
            .child(
                u.action(tr("Cancel"), ActionKind::Ghost)
                    .cursor(rune::Cursor::Pointer)
                    .on_press(|st: &mut State| st.performance.dialog = None),
            )
            .child(confirm),
    );
    let close = |st: &mut State| st.performance.dialog = None;
    Some(
        u.dialog_shell()
            .key("perf-dialog")
            .role("dialog")
            .label(title)
            .w(480.0)
            .padding(24.0)
            .modal(true, close)
            .on_key(move |st: &mut State, ev: &KeyEvent, _| {
                if ev.key == Key::Escape {
                    close(st);
                    true
                } else {
                    false
                }
            })
            .child(body),
    )
}

// --- scenes -------------------------------------------------------------------

mod scenes;

pub use scenes::scene;

#[cfg(test)]
mod release_tests {
    use super::*;

    /// One list: a GameBanana config Sigil holds is listed once, in its group, and those it does
    /// not hold yet each have one row that downloads.
    #[test]
    fn a_downloaded_gamebanana_config_is_listed_once() {
        let mut st = State::default();
        st.performance.catalog = Some(scenes::demo_catalog());
        let mut rows = summaries(&st, st.performance.catalog.as_ref().unwrap());
        let mut held = placeholder(catalog::config("gb-dyson").unwrap());
        held.to_download = false;
        held.settings = Some(12);
        rows.push(held);
        let rows = with_hosted(rows);
        assert_eq!(rows.iter().filter(|row| row.id == "gb-dyson").count(), 1);
        assert!(!rows.iter().find(|row| row.id == "gb-dyson").unwrap().to_download);
        for def in catalog::CONFIGS.iter().filter(|def| def.gamebanana.is_some() && def.id != "gb-dyson") {
            let row = rows.iter().find(|row| row.id == def.id).expect("listed");
            assert!(row.to_download && row.source == "GameBanana");
        }
        assert!(rows.windows(2).all(|pair| pair[0].tier <= pair[1].tier));
    }

    /// Leaving the page lets the parsed configs go, unless a load or a GitHub check would bring
    /// them back anyway; demo configs stay (nothing on disk to read them from).
    #[test]
    fn leaving_the_page_lets_the_parsed_configs_go() {
        let mut st = State::default();
        st.performance.catalog = Some(Catalog::default());
        release(&mut st);
        assert!(st.performance.catalog.is_none());
        st.performance.catalog = Some(Catalog::default());
        st.demo = true;
        release(&mut st);
        assert!(st.performance.catalog.is_some(), "demo configs stay");
    }

    /// The list outlives the parsed configs: a few strings per row stay, so the next visit
    /// draws every row at once while the cache is read again.
    #[test]
    fn leaving_the_page_keeps_the_rows_to_draw_at_once() {
        let mut st = State::default();
        st.performance.catalog = Some(scenes::demo_catalog());
        let shown = summaries(&st, st.performance.catalog.as_ref().unwrap());
        release(&mut st);
        assert!(st.performance.catalog.is_none());
        assert_eq!(st.performance.rows, shown);
        assert!(shown.iter().any(|row| row.id == "optilock-potato" && row.tier == Tier::Potato));
    }

    /// The summary never hides video settings a config wrote once another config (or Valve's
    /// file, after a game update) is on: video.txt still holds them.
    #[test]
    fn video_settings_from_an_earlier_config_are_shown() {
        let mut st = State::default();
        let record = video::VideoRecord {
            config: "optilock-fps".into(),
            file: "video.txt".into(),
            path: PathBuf::from("video.txt"),
            original: Default::default(),
            written: Default::default(),
        };
        let status = |applied: Applied, kept: usize| Status {
            applied,
            video: Some(record.clone()),
            video_path: None,
            video_kept: kept,
            values: BTreeMap::new(),
            in_file: 0,
            reset: None,
            changes: Vec::new(),
        };
        let on = |id: &str| Applied::Config {
            id: id.into(),
            version: "1".into(),
            commit: "abc".into(),
            switches: None,
        };
        st.performance.status = Some(Ok(status(on("optilock-fps"), 3)));
        assert!(stray_video(&st).is_none(), "its own config is on");
        st.performance.status = Some(Ok(status(on("sqooky"), 3)));
        assert_eq!(stray_video(&st).map(|r| r.config.as_str()), Some("optilock-fps"));
        st.performance.status = Some(Ok(status(Applied::None, 3)));
        assert!(stray_video(&st).is_some(), "stock gameinfo.gi, video.txt still changed");
        st.performance.status = Some(Ok(status(Applied::None, 0)));
        assert!(stray_video(&st).is_none(), "the player changed them all back in game");
    }

    /// Before the first download ends, every GitHub config Sigil lists has a row, OptiLock
    /// Potato in Potato among them.
    #[test]
    fn the_first_download_shows_every_config_at_once() {
        let rows = placeholder_rows();
        let potato = rows.iter().find(|row| row.id == "optilock-potato").expect("listed");
        assert_eq!(potato.tier, Tier::Potato);
        assert_eq!(potato.settings, None);
        for def in catalog::CONFIGS
            .iter()
            .filter(|def| def.gamebanana.is_none() && def.id != catalog::FROM_MOD_ID && def.id != catalog::COMPLOCK_ID)
        {
            assert!(rows.iter().any(|row| row.id == def.id), "{}", def.id);
        }
        assert!(rows.windows(2).all(|pair| pair[0].tier <= pair[1].tier));
    }
}
