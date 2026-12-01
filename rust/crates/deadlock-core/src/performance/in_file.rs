//! What a config changed, read from `gameinfo.gi` itself: every line Sigil's markers tag, with
//! the value before and the value now. The page shows it as a diff; Compare uses the same list
//! for what a config would write.

use super::{GameConvars, MARKER, entry_key, match_entry_line, strip_comment};

/// One setting Sigil's config holds in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    /// `ConVars`, or the engine section path such as `RenderSystem`.
    pub section: String,
    pub key: String,
    /// The value before Sigil: Valve's line in the file, else the game's default (ConVars),
    /// else `None` (the key was not set).
    pub stock: Option<String>,
    /// The value the file holds now; `None` when Sigil commented Valve's line out.
    pub now: Option<String>,
}

impl FileChange {
    /// The name a diff line shows: the key, or `Section/key` outside ConVars.
    pub fn name(&self) -> String {
        if self.section == "ConVars" {
            self.key.clone()
        } else {
            format!("{}/{}", self.section, self.key)
        }
    }
}

/// Every line Sigil's performance config tagged in `text`, in file order.
pub fn changes(text: &str, game: Option<&GameConvars>) -> Vec<FileChange> {
    let text = text.replace("\r\n", "\n");
    let added = format!("// {MARKER} added");
    let was = format!("// {MARKER} was ");
    let removed = format!("// {MARKER} removed: ");
    let mut path: Vec<String> = Vec::new();
    let mut last_word: Option<String> = None;
    let mut out = Vec::new();
    for line in text.split('\n') {
        let code = strip_comment(line);
        if line.contains(MARKER) {
            let section = path.get(1..).map(|p| p.join("/")).unwrap_or_default();
            let entry = |source: &str| {
                let key = entry_key(source)?;
                let value = match_entry_line(source, &key)?.value.trim_matches('"').to_string();
                Some((key, value))
            };
            if let Some(at) = line.find(&removed) {
                if let Some((key, value)) = entry(&line[at + removed.len()..]) {
                    out.push(FileChange { section, key, stock: Some(value), now: None });
                }
            } else if let Some(at) = line.find(&was) {
                let before = line[at + was.len()..].trim().trim_matches('"').to_string();
                if let Some((key, value)) = entry(code) {
                    out.push(FileChange { section, key, stock: Some(before), now: Some(value) });
                }
            } else if line.contains(&added)
                && let Some((key, value)) = entry(code)
            {
                let stock = (section == "ConVars")
                    .then(|| game.and_then(|g| g.info(&key)).map(|info| info.default.clone()))
                    .flatten();
                out.push(FileChange { section, key, stock, now: Some(value) });
            }
        }
        // Track the section path: `Name` then `{` on its own line, or `Name {`.
        let trimmed = code.trim();
        for (index, part) in trimmed.split_inclusive(['{', '}']).enumerate() {
            let word = part.trim_end_matches(['{', '}']).trim().trim_matches('"');
            if part.ends_with('{') {
                let name = if !word.is_empty() && !word.contains(char::is_whitespace) {
                    word.to_string()
                } else if index == 0 {
                    last_word.take().unwrap_or_default()
                } else {
                    String::new()
                };
                path.push(name);
            } else if part.ends_with('}') {
                path.pop();
            }
        }
        if !trimmed.is_empty() {
            last_word = (!trimmed.contains(char::is_whitespace) && !trimmed.contains(['{', '}']))
                .then(|| trimmed.trim_matches('"').to_string());
        }
    }
    out
}

/// What `config` with `options` would write, as the same list the file gives once it is on:
/// each ConVar with the value the game has before (Valve's file when `stock` holds the key, else
/// the game's default from `game`), then the engine section edits.
pub fn preview(
    config: &super::Config,
    options: &super::Options,
    stock: Option<&std::collections::BTreeMap<String, String>>,
    game: Option<&GameConvars>,
) -> Vec<FileChange> {
    let mut out = Vec::new();
    for (key, value) in super::exchange::effective(config, options) {
        let before = stock
            .and_then(|values| values.get(&key).cloned())
            .or_else(|| game.and_then(|g| g.info(&key)).map(|info| info.default.clone()));
        out.push(FileChange { section: "ConVars".into(), key, stock: before, now: Some(value) });
    }
    if options.engine {
        for op in &config.body.section_ops {
            let now = if op.remove { None } else { op.value.clone() };
            out.push(FileChange { section: op.path.join("/"), key: op.key.clone(), stock: None, now });
        }
    }
    out
}

/// One line of a diff: removed (`-`) or added (`+`), with its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffLine {
    Removed(String),
    Added(String),
}

/// A file's diff from stock: `-name old` and `+name new` per setting, in order. A setting that
/// was not set before has only its `+` line; one commented out has only its `-` line.
pub fn diff(changes: &[FileChange]) -> Vec<DiffLine> {
    let mut out = Vec::new();
    for change in changes {
        let name = change.name();
        if let Some(old) = &change.stock {
            out.push(DiffLine::Removed(format!("{name} {old}")));
        }
        if let Some(new) = &change.now {
            out.push(DiffLine::Added(format!("{name} {new}")));
        }
    }
    out
}

/// The diff from side `a` to side `b`: a setting only `a` sets is removed, one only `b` sets is
/// added, one both set differently is both, one both set the same is left out.
pub fn compare(a: &[FileChange], b: &[FileChange]) -> Vec<DiffLine> {
    use std::collections::BTreeMap;
    let value = |c: &FileChange| c.now.clone().unwrap_or_else(|| "(commented out)".into());
    let mut rows: BTreeMap<String, (Option<String>, Option<String>)> = BTreeMap::new();
    let mut order = Vec::new();
    for c in a {
        let name = c.name();
        if !rows.contains_key(&name) {
            order.push(name.clone());
        }
        rows.entry(name).or_default().0 = Some(value(c));
    }
    for c in b {
        let name = c.name();
        if !rows.contains_key(&name) {
            order.push(name.clone());
        }
        rows.entry(name).or_default().1 = Some(value(c));
    }
    let mut out = Vec::new();
    for name in order {
        let (left, right) = &rows[&name];
        if let (Some(l), Some(r)) = (left, right)
            && super::normalize_value(l) == super::normalize_value(r)
        {
            continue;
        }
        if let Some(l) = left {
            out.push(DiffLine::Removed(format!("{name} {l}")));
        }
        if let Some(r) = right {
            out.push(DiffLine::Added(format!("{name} {r}")));
        }
    }
    out
}

/// `+N -M` for a diff.
pub fn stat(lines: &[DiffLine]) -> (usize, usize) {
    let added = lines.iter().filter(|line| matches!(line, DiffLine::Added(_))).count();
    (added, lines.len() - added)
}
