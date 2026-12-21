//! One build of each shared part (`ui::parts`): a screen that draws its own slider, checkbox,
//! progress bar, busy glyph, chip or uppercase section head fails here. Build it with the `Ui`
//! method instead (`slider`, `checkbox`, `check_row`, `progress`, `busy`, `filter_chip`, `tag`,
//! `section_head`).
//!
//! The pages still hold their copies from before the shared layer, listed in `BEFORE` by the
//! run that moves them (`.scratch/design/app-feel/spec.md` 9). The guard fails on a copy that is
//! not in the list, so no new one appears, and on a line of the list that no longer matches, so
//! each run deletes its lines as it converts them. Only the out of scope lines remain. A file is
//! read whole except its `#[cfg(test)]` modules, so a test helper above the views hides nothing.

/// (kind, file under `src/`, function) for each copy that predates the shared parts.
const BEFORE: &[(&str, &str, &str)] = &[
    // Out of scope (agent pages and the 3D viewer): they stay.
    ("busy", "screens/workbench.rs", "tool_line"),
    ("chip", "viewer/controls.rs", "recording_pill"),
    ("progress", "viewer/mod.rs", "waiting"),
    ("slider", "viewer/controls.rs", "exposure_row"),
    ("slider", "viewer/controls.rs", "timeline"),
    ("slider", "viewer/mod.rs", "seek_bar"),
];

fn sources() -> Vec<(String, String)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut stack = vec![root.clone()];
    let mut out = Vec::new();
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("read src") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            if !name.ends_with(".rs") || name.ends_with("_tests.rs") || name == "tests.rs" {
                continue;
            }
            let rel = path.strip_prefix(&root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
            if rel == "ui.rs" || rel == "ui/parts.rs" {
                continue;
            }
            out.push((rel, std::fs::read_to_string(&path).unwrap_or_default()));
        }
    }
    out
}

/// The file with every `#[cfg(test)]` module cut out (`mod x;` and `mod x { .. }`). Everything
/// else stays, test-only helpers above or between the views included.
fn without_test_mods(text: &str) -> String {
    const ATTR: &str = "#[cfg(test)]";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(ATTR) {
        out.push_str(&rest[..at]);
        let after = &rest[at + ATTR.len()..];
        let item = after.trim_start();
        let is_mod = ["mod ", "pub mod ", "pub(crate) mod ", "pub(super) mod "].iter().any(|p| item.starts_with(p));
        if !is_mod {
            out.push_str(ATTR);
            rest = after;
            continue;
        }
        let skipped = after.len() - item.len();
        let open = item.find('{');
        let semi = item.find(';');
        let end = match (open, semi) {
            (_, Some(s)) if open.is_none_or(|o| s < o) => s + 1,
            (Some(o), _) => o + block_len(&item[o..]).expect("a #[cfg(test)] module that closes"),
            _ => item.len(),
        };
        rest = &after[skipped + end..];
    }
    out.push_str(rest);
    out
}

/// Length of the `{ .. }` block `text` starts with, skipping strings, chars and comments.
fn block_len(text: &str) -> Option<usize> {
    let b = text.as_bytes();
    let (mut i, mut depth) = (0usize, 0i32);
    while i < b.len() {
        match b[i] {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i + 1);
                }
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i += 2;
                while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                    i += 1;
                }
                i += 1;
            }
            b'r' if (b.get(i + 1) == Some(&b'"') || b.get(i + 1) == Some(&b'#'))
                && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_')) =>
            {
                let hashes = b[i + 1..].iter().take_while(|&&c| c == b'#').count();
                if b.get(i + 1 + hashes) == Some(&b'"') {
                    let close: Vec<u8> = std::iter::once(b'"').chain(std::iter::repeat_n(b'#', hashes)).collect();
                    i += 2 + hashes;
                    while i < b.len() && !b[i..].starts_with(&close) {
                        i += 1;
                    }
                    i += close.len() - 1;
                }
            }
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'\'' => {
                // A char literal ('x', '\n', '{'), not a lifetime ('a).
                if b.get(i + 1) == Some(&b'\\') {
                    i += 2;
                    while i < b.len() && b[i] != b'\'' {
                        i += 1;
                    }
                } else if let Some(len) = text[i + 1..].chars().next().map(char::len_utf8) {
                    if b.get(i + 1 + len) == Some(&b'\'') {
                        i += 1 + len;
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

#[test]
fn test_mods_are_cut_and_the_rest_is_read() {
    let text = "fn a() {}\n#[cfg(test)]\nfn helper() { icons::LOADER }\nfn view() {}\n#[cfg(test)]\nmod t;\n#[cfg(test)]\nmod tests {\n    fn x() { let c = '}'; let s = \"}\"; }\n}\nfn after() {}\n";
    let code = without_test_mods(text);
    assert!(code.contains("fn helper() { icons::LOADER }"), "{code}");
    assert!(code.contains("fn view() {}") && code.contains("fn after() {}"), "{code}");
    assert!(!code.contains("mod t") && !code.contains("fn x()"), "{code}");
}

/// What each function builds of its own, roughly: the function bodies are split at `fn `.
fn copies() -> Vec<(String, String, String)> {
    let mut found = Vec::new();
    for (path, text) in sources() {
        let code = without_test_mods(&text);
        for body in code.split("fn ").skip(1) {
            let name: String = body.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            let mut kinds = Vec::new();
            if body.contains("role(\"slider\")") {
                kinds.push("slider");
            }
            // A tick in a lined box, or a tick on something that says it is a checkbox. A done
            // mark beside a step (a tick in a plain box) is not one.
            let boxed = ["size(16.0, 16.0)", "size(18.0, 18.0)", "size(14.0, 14.0)"].iter().any(|s| body.contains(s));
            if body.contains("icons::CHECK") && ((boxed && body.contains(".border(")) || body.contains("role(\"checkbox\")")) {
                kinds.push("checkbox");
            }
            if body.contains("role(\"progressbar\")") {
                kinds.push("progress");
            }
            // A still loader glyph reads as hung: the busy mark pulses while work runs.
            if body.contains("icons::LOADER") {
                kinds.push("busy");
            }
            // Section heads are sentence case everywhere.
            if body.contains(".to_uppercase())") || body.contains("MICRO_CAPS)") {
                kinds.push("uppercase");
            }
            let shared = ["u.state_chip(", "u.filter_chip(", "u.tag("].iter().any(|p| body.contains(p));
            let chip_name = name == "chip" || name == "pill" || name.ends_with("_chip") || name.ends_with("_pill");
            if chip_name && !shared && body.contains(".radius(") && !path.starts_with("ui/") {
                kinds.push("chip");
            }
            for kind in kinds {
                found.push((kind.to_string(), path.clone(), name.clone()));
            }
        }
    }
    found.sort();
    found.dedup();
    found
}

#[test]
fn screens_build_no_shared_part_of_their_own() {
    let found = copies();
    let listed = |k: &str, p: &str, n: &str| BEFORE.iter().any(|&(a, b, c)| a == k && b == p && c == n);
    let new: Vec<String> = found
        .iter()
        .filter(|(k, p, n)| !listed(k, p, n))
        .map(|(k, p, n)| format!("{k}: {p}: fn {n}"))
        .collect();
    let gone: Vec<String> = BEFORE
        .iter()
        .filter(|&&(k, p, n)| !found.iter().any(|(a, b, c)| a == k && b == p && c == n))
        .map(|(k, p, n)| format!("(\"{k}\", \"{p}\", \"{n}\")"))
        .collect();
    assert!(
        new.is_empty(),
        "a screen builds its own part; use the Ui method (ui/parts.rs):\n{}",
        new.join("\n")
    );
    assert!(gone.is_empty(), "converted: delete these lines from BEFORE in ui/parts_tests.rs:\n{}", gone.join("\n"));
}
