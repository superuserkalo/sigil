//! CompLock without the network: a list signed with a test key, mod files built here and served
//! from memory, and a fake game folder.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use base64::Engine;
use ring::signature::KeyPair;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::fetch::{self, Remote};
use super::*;

// --- fixtures -----------------------------------------------------------------

fn repo_root() -> PathBuf {
    let mut current = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    loop {
        if current.join("AGENTS.md").is_file() {
            return current;
        }
        if !current.pop() {
            return PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        }
    }
}

fn scratch(name: &str) -> PathBuf {
    let root = repo_root()
        .join(".scratch")
        .join("complock-test")
        .join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// A KeyValues file shaped like Valve's: SearchPaths, a section, ConVars. Padded past the
/// size the gameinfo check wants.
fn gameinfo(convars: &str) -> String {
    let mut text = String::from(
        "\"GameInfo\"\n{\n\tgame\t\"citadel\"\n\tFileSystem\n\t{\n\t\tSearchPaths\n\t\t{\n\t\t\tGame\t\t\t\tcitadel\n\t\t\tGame\t\t\t\tcore\n\t\t}\n\t}\n\tSceneSystem\n\t{\n\t\t\"VolumetricFog\"\t\"1\"\n\t}\n\tConVars\n\t{\n",
    );
    text.push_str(convars);
    text.push_str("\t\t\"r_farz\"\t\"10000\"\n\t\t\"cl_show_splashes\"\t\"1\"\n");
    while text.len() < 11_000 {
        text.push_str("\t\t// filler line so the file has the size of a real gameinfo.gi\n");
    }
    text.push_str("\t}\n}\n");
    text
}

fn stock() -> String {
    gameinfo("")
}

/// CompLock's template: fog off, a far plane, the field of view, and a commented ragdoll line.
fn template() -> String {
    gameinfo(
        "\t\t// \"cl_disable_ragdolls\" \"true\"\n\t\t\"r_aspectratio\"\t\"2.15\"\n\t\t\"cloth_update\"\t\"true\"\n\t\t\"sc_clutter_enable\"\t\"false\"\n",
    )
    .replace("\"VolumetricFog\"\t\"1\"", "\"VolumetricFog\"\t\"0\"")
    .replace("\"r_farz\"\t\"10000\"", "\"r_farz\"\t\"7000\"")
}

/// A real VPK with one compiled file, its bytes depending on `seed`.
fn vpk(root: &Path, name: &str, seed: &str) -> Vec<u8> {
    let staging = root.join("staging").join(name);
    let file = staging.join("panorama/images/hud").join(format!("{name}_psd.vtex_c"));
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, format!("compiled texture {seed}").repeat(40)).unwrap();
    let out = root.join("packed").join(name);
    let packed = crate::vpk_write::pack_vpk_single(&crate::vpk_write::PackOptions::new(
        staging,
        out,
        "pak01",
    ))
    .unwrap();
    std::fs::read(packed.dir_path).unwrap()
}

fn deflate(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(bytes).unwrap();
    encoder.finish().unwrap()
}

fn sha(bytes: &[u8]) -> String {
    super::hex(&Sha256::digest(bytes))
}

/// The test key pair. The seed is fixed so a run is repeatable.
fn key() -> ring::signature::Ed25519KeyPair {
    ring::signature::Ed25519KeyPair::from_seed_unchecked(&[7u8; 32]).unwrap()
}

fn public_key() -> String {
    base64::engine::general_purpose::STANDARD.encode(key().public_key().as_ref())
}

fn sign(bytes: &[u8]) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .encode(key().sign(bytes).as_ref())
        .into_bytes()
}

/// Serves URLs from memory and counts what was asked.
#[derive(Default)]
struct Fake {
    files: Mutex<BTreeMap<String, Vec<u8>>>,
    asked: Mutex<Vec<String>>,
    offline: Mutex<bool>,
}

impl Fake {
    fn put(&self, url: &str, bytes: Vec<u8>) {
        self.files.lock().unwrap().insert(url.to_string(), bytes);
    }

    fn downloads(&self) -> usize {
        self.asked.lock().unwrap().iter().filter(|u| u.contains("/dl/pack/")).count()
    }

    fn go_offline(&self) {
        *self.offline.lock().unwrap() = true;
    }

    fn take(&self, url: &str) -> Result<Vec<u8>> {
        self.asked.lock().unwrap().push(url.to_string());
        if *self.offline.lock().unwrap() {
            return Err(Error::Network(crate::net::OFFLINE_MESSAGE.into()));
        }
        self.files
            .lock()
            .unwrap()
            .get(url)
            .cloned()
            .ok_or_else(|| Error::Network("deadlockconfig.com returned HTTP 404.".into()))
    }
}

impl Remote for Fake {
    fn get(&self, url: &str, _limit: u64) -> Result<Vec<u8>> {
        self.take(url)
    }

    fn download(&self, url: &str, dir: &Path) -> Result<PathBuf> {
        let bytes = self.take(url)?;
        std::fs::create_dir_all(dir)?;
        let path = dir.join(url.rsplit('/').next().unwrap());
        std::fs::write(&path, bytes)?;
        Ok(path)
    }
}

/// One mod file of the fake pack: its list entry, served by `fake`.
fn serve_pak(fake: &Fake, root: &Path, key: &str, num: u16, seed: &str, split: bool) -> Value {
    let bytes = vpk(root, &format!("{key}-{seed}"), seed);
    let packed = deflate(&bytes);
    let digest = sha(&bytes);
    let stem = key.trim_end_matches(".vpk");
    let urls: Vec<String> = if split {
        let half = packed.len() / 2;
        let a = format!("/dl/pack/{stem}.{}.0.z", &digest[..10]);
        let b = format!("/dl/pack/{stem}.{}.1.z", &digest[..10]);
        fake.put(&fetch::full_url(&a), packed[..half].to_vec());
        fake.put(&fetch::full_url(&b), packed[half..].to_vec());
        vec![a, b]
    } else {
        let a = format!("/dl/pack/{stem}.{}.z", &digest[..10]);
        fake.put(&fetch::full_url(&a), packed.clone());
        vec![a]
    };
    json!({
        "num": num,
        "title": key,
        "parts": [{
            "name": format!("pak{num:02}_dir.vpk"),
            "size": bytes.len(),
            "crc": crc32fast::hash(&bytes),
            "sha256": digest,
            "csize": packed.len(),
            "url": if split { json!(urls) } else { json!(urls[0]) },
        }]
    })
}

/// A list shaped like CompLock's: HUD++ with damage number variants, the engine settings with
/// the field of view, a split mod with a gameinfo line, a variant option, and a gameinfo-only one.
fn list(fake: &Fake, root: &Path, revision: u64, hud_seed: &str) -> Value {
    let mut files = serde_json::Map::new();
    files.insert("hud.vpk".into(), serve_pak(fake, root, "hud.vpk", 1, hud_seed, false));
    files.insert("hud_nodamage.vpk".into(), serve_pak(fake, root, "hud_nodamage.vpk", 1, "nd", false));
    files.insert("soundcap.vpk".into(), serve_pak(fake, root, "soundcap.vpk", 3, "sc", false));
    files.insert("particles_stock.vpk".into(), serve_pak(fake, root, "particles_stock.vpk", 2, "ps", false));
    files.insert("particles_reduced.vpk".into(), serve_pak(fake, root, "particles_reduced.vpk", 2, "pr", false));
    files.insert("nocloth_dir.vpk".into(), serve_pak(fake, root, "nocloth_dir.vpk", 7, "cl", true));
    json!({
        "game": "6860",
        "revision": revision,
        "gameinfo": template(),
        "group": [{"id": "engine", "title": "Engine fixes", "text": "Less work per frame."}],
        "base": [
            {
                "id": "hud", "title": "HUD++", "avg": "+7.9%", "low": "+8.1%", "vs": "over the stock HUD",
                "text": "Cleaner, lighter HUD.", "by": "By HoppCX and jcStani", "pak": "hud.vpk",
                "choice_label": "Damage numbers",
                "variants": {"nodamage": "hud_nodamage.vpk"},
                "choice": [
                    {"id": "vanilla", "title": "Vanilla damage", "low": "\u{2014}",
                     "gameinfo_off": {"citadel_damage_text_batching_window_individual": "2"}},
                    {"id": "cumulative", "title": "Cumulative damage", "avg": "+1.8%", "low": "+3.0%", "default": true,
                     "gameinfo": {"citadel_damage_text_batching_window_individual": "2"}},
                    {"id": "hidden", "title": "Hidden damage", "avg": "+2.8%", "flag": "nodamage",
                     "gameinfo": {"citadel_damage_text_batching_window_individual": "2"}}
                ],
                "updated": {"date": "2026-12-10", "href": "/docs/changelog/#cl-2026-12-10-hud"}
            },
            {
                "id": "gameinfo", "title": "gameinfo.gi", "avg": "+16.3%", "low": "+14.3%",
                "text": "CompLock's engine settings.", "by": "By HoppCX",
                "gameinfo": {"citadel_unit_status_healthbar_highlight_speed": "100"},
                "fov": {"cvar": "r_aspectratio", "default": "2.15", "from": 1.85, "to": 2.6, "by": 0.05},
                "updated": {"date": "2026-11-19"}
            }
        ],
        "option": [
            {"id": "soundcap", "group": "engine", "title": "Sound stack update cap", "avg": "+9.7%", "low": "+11.1%",
             "pak": "soundcap.vpk", "on": true, "text": "Sounds update 60 times a second.", "updated": {"date": "2026-11-08"}},
            {"id": "particles", "group": "effects", "title": "Particle Pruning", "on": true, "text": "Less glow.",
             "choice": [
                {"id": "stock", "title": "Stock tracers", "avg": "+7.7%", "pak": "particles_stock.vpk", "default": true},
                {"id": "reduced", "title": "Reduced tracers", "avg": "+9.3%", "pak": "particles_reduced.vpk"}
             ], "updated": {"date": "2026-11-23"}},
            {"id": "cloth", "group": "physics", "title": "Cloth simulation off", "pak": "nocloth_dir.vpk",
             "warn": "Not compatible with other mods that replace hero models.",
             "gameinfo": {"cloth_update": "false"}, "updated": {"date": "2026-12-11"}},
            {"id": "ragdolls", "group": "physics", "title": "Ragdolls off", "avg": "+2.6%",
             "gameinfo": {"cl_disable_ragdolls": "true"}, "updated": {"date": "2026-11-22"}}
        ],
        "files": files,
    })
}

/// Publish `value` as the signed list the fake serves.
fn publish(fake: &Fake, value: &Value) -> Vec<u8> {
    let bytes = serde_json::to_vec(value).unwrap();
    fake.put(fetch::FEED_URL, bytes.clone());
    fake.put(&format!("{}.sig", fetch::FEED_URL), sign(&bytes));
    bytes
}

struct World {
    root: PathBuf,
    game: PathBuf,
    data: PathBuf,
    work: PathBuf,
    fake: Fake,
}

impl World {
    fn new(name: &str) -> World {
        let root = scratch(name);
        let game = root.join("Deadlock");
        let citadel = game.join("game").join("citadel");
        std::fs::create_dir_all(citadel.join("addons")).unwrap();
        std::fs::write(citadel.join("gameinfo.gi"), stock()).unwrap();
        World {
            data: root.join("data"),
            work: root.join("work"),
            game,
            root,
            fake: Fake::default(),
        }
    }

    fn target(&self) -> Target<'_> {
        Target { game_root: &self.game, data_dir: &self.data, workspace: &self.work, now: "2026-12-19T10:00:00Z" }
    }

    fn manifest(&self) -> Manifest {
        fetch::fetch_manifest_with(&self.fake, &self.data, &[&public_key()]).unwrap()
    }

    fn gameinfo(&self) -> String {
        std::fs::read_to_string(performance::gameinfo_path(&self.game)).unwrap()
    }

    fn slot_files(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.game.join("game/citadel/addons"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.ends_with(".vpk"))
            .collect();
        names.sort();
        names
    }
}

// --- the list -----------------------------------------------------------------

#[test]
fn the_list_parses_with_parts_variants_fps_and_files() {
    let w = World::new("parse");
    let bytes = publish(&w.fake, &list(&w.fake, &w.root, 5, "a"));
    let m = Manifest::parse(&bytes).unwrap();
    assert_eq!(m.revision, 5);
    assert_eq!(m.game, "6860");
    let ids: Vec<&str> = m.parts.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, ["hud", "gameinfo", "soundcap", "particles", "cloth", "ragdolls"]);
    let hud = m.part("hud").unwrap();
    assert!(hud.base && hud.on);
    assert_eq!(hud.fps.line(), "+7.9% average, +8.1% 1% low");
    assert_eq!(hud.fps.vs.as_deref(), Some("over the stock HUD"));
    assert_eq!(hud.default_choice().unwrap().id, "cumulative");
    // A dash is "no number", never shown as one.
    assert!(hud.choices[0].fps.is_empty());
    assert_eq!(hud.changelog.as_deref(), Some("https://deadlockconfig.com/docs/changelog/#cl-2026-12-10-hud"));
    assert!(!m.part("cloth").unwrap().on, "off unless CompLock marks it on");
    assert!(m.part("soundcap").unwrap().on);
    assert_eq!(m.files["nocloth_dir.vpk"].pieces[0].urls.len(), 2);
    assert_eq!(m.files["soundcap.vpk"].num, 3);
    assert_eq!(m.version(), "2026-12-11", "the newest part date");
    let fov = m.fov().unwrap();
    assert_eq!(fov.values().first().map(String::as_str), Some(FOV_STOCK));
    assert!(fov.allows("2.15") && fov.allows("2.60") && fov.allows("1.85"));
    assert!(!fov.allows("3.00"));
    assert_eq!(Fov::degrees("2.15"), Some(116));
    assert_eq!(Fov::degrees("0"), Some(106));
}

#[test]
fn a_list_that_points_off_site_or_injects_lines_is_refused() {
    let w = World::new("refuse");
    let good = list(&w.fake, &w.root, 5, "a");

    let mut off_site = good.clone();
    off_site["files"]["hud.vpk"]["parts"][0]["url"] = json!("https://example.com/dl/pack/hud.z");
    assert!(Manifest::parse(&serde_json::to_vec(&off_site).unwrap()).is_err());

    let mut traversal = good.clone();
    traversal["files"]["hud.vpk"]["parts"][0]["url"] = json!("/dl/pack/../../etc/passwd");
    assert!(Manifest::parse(&serde_json::to_vec(&traversal).unwrap()).is_err());

    let mut injected = good.clone();
    injected["option"][3]["gameinfo"] = json!({"cl_disable_ragdolls": "true\"\n}\n\"x"});
    assert!(Manifest::parse(&serde_json::to_vec(&injected).unwrap()).is_err());

    let mut bad_name = good.clone();
    bad_name["files"]["hud.vpk"]["parts"][0]["name"] = json!("../pak01_dir.vpk");
    assert!(Manifest::parse(&serde_json::to_vec(&bad_name).unwrap()).is_err());

    let mut missing = good.clone();
    missing["option"][0]["pak"] = json!("gone.vpk");
    assert!(Manifest::parse(&serde_json::to_vec(&missing).unwrap()).is_err());

    let mut newer_shape = good;
    newer_shape["app_min"] = json!(KNOWN_APP_MIN + 1);
    let error = Manifest::parse(&serde_json::to_vec(&newer_shape).unwrap()).unwrap_err().to_string();
    assert!(error.contains("Update Sigil"), "{error}");
}

#[test]
fn only_a_list_signed_by_complock_is_used_and_never_an_older_one() {
    let w = World::new("signed");
    let bytes = publish(&w.fake, &list(&w.fake, &w.root, 7, "a"));
    // The real key does not sign the test list.
    assert!(fetch::fetch_manifest(&w.fake, &w.data).is_err());
    assert_eq!(w.manifest().revision, 7);
    assert_eq!(fetch::cached_with(&w.data, &[&public_key()]).unwrap().revision, 7, "kept for offline use");

    // A changed byte breaks the signature.
    let mut tampered = bytes.clone();
    let at = tampered.len() - 2;
    tampered[at] ^= 1;
    w.fake.put(fetch::FEED_URL, tampered);
    assert!(fetch::fetch_manifest_with(&w.fake, &w.data, &[&public_key()]).is_err());

    // An older list, validly signed, is refused; the newer one stays.
    publish(&w.fake, &list(&w.fake, &w.root, 6, "a"));
    let error = fetch::fetch_manifest_with(&w.fake, &w.data, &[&public_key()]).unwrap_err().to_string();
    assert!(error.contains("older"), "{error}");
    assert_eq!(fetch::cached_with(&w.data, &[&public_key()]).unwrap().revision, 7);

    // Offline: the saved list is still there to show.
    w.fake.go_offline();
    assert!(fetch::fetch_manifest_with(&w.fake, &w.data, &[&public_key()]).is_err());
    assert!(fetch::cached_with(&w.data, &[&public_key()]).is_some());
}

// --- selection to files and lines --------------------------------------------------

#[test]
fn the_default_pick_is_complocks_own_pack() {
    let w = World::new("default");
    let m = Manifest::parse(&publish(&w.fake, &list(&w.fake, &w.root, 1, "a"))).unwrap();
    let pick = m.default_selection();
    let on: Vec<&str> = pick.on.iter().map(String::as_str).collect();
    assert_eq!(on, ["gameinfo", "hud", "particles", "soundcap"]);
    assert_eq!(pick.fov.as_deref(), Some("2.15"));
    let plan = plan(&m, &pick);
    let keys: Vec<&str> = plan.paks.iter().map(|p| p.file.key.as_str()).collect();
    assert_eq!(keys, ["hud.vpk", "soundcap.vpk", "particles_stock.vpk"]);
    assert_eq!(plan.paks[0].label, "CompLock: HUD++ (Cumulative damage)");
    assert_eq!(plan.paks[1].label, "CompLock: Sound stack update cap");
    assert!(plan.engine);
    let set: BTreeMap<_, _> = plan.set.iter().cloned().collect();
    assert_eq!(set["r_aspectratio"], "2.15");
    assert_eq!(set["citadel_unit_status_healthbar_highlight_speed"], "100");
    assert_eq!(set["citadel_damage_text_batching_window_individual"], "2");
    assert!(!set.contains_key("cl_disable_ragdolls"));
}

#[test]
fn variants_pick_their_files_and_lines() {
    let w = World::new("variants");
    let m = Manifest::parse(&publish(&w.fake, &list(&w.fake, &w.root, 1, "a"))).unwrap();
    let mut pick = m.default_selection();
    pick.choices.insert("hud".into(), "hidden".into());
    pick.choices.insert("particles".into(), "reduced".into());
    pick.set("cloth", true);
    pick.set("ragdolls", true);
    pick.fov = Some("2.60".into());
    let plan = plan(&m, &pick);
    let keys: Vec<&str> = plan.paks.iter().map(|p| p.file.key.as_str()).collect();
    assert_eq!(keys, ["hud_nodamage.vpk", "soundcap.vpk", "particles_reduced.vpk", "nocloth_dir.vpk"]);
    let set: BTreeMap<_, _> = plan.set.iter().cloned().collect();
    assert_eq!(set["cloth_update"], "false");
    assert_eq!(set["cl_disable_ragdolls"], "true");
    assert_eq!(set["r_aspectratio"], "2.60");

    // Vanilla damage numbers: HUD++'s own file, and the batching line commented out.
    pick.choices.insert("hud".into(), "vanilla".into());
    let plan = super::plan(&m, &pick);
    assert_eq!(plan.paks[0].file.key, "hud.vpk");
    assert!(plan.off.contains(&"citadel_damage_text_batching_window_individual".to_string()));
    assert!(!plan.set.iter().any(|(k, _)| k == "citadel_damage_text_batching_window_individual"));

    // A field of view CompLock does not offer goes back to its default; an unknown part drops.
    pick.fov = Some("9.99".into());
    pick.set("gone", true);
    let fitted = pick.fit(&m);
    assert_eq!(fitted.fov.as_deref(), Some("2.15"));
    assert!(!fitted.is_on("gone"));
}

#[test]
fn gameinfo_lines_are_set_uncommented_added_and_commented_as_complock_does() {
    let text = template();
    let set = vec![
        ("r_aspectratio".to_string(), "2.30".to_string()),
        ("cl_disable_ragdolls".to_string(), "true".to_string()),
        ("citadel_unit_status_healthbar_highlight_speed".to_string(), "100".to_string()),
    ];
    let off = vec!["sc_clutter_enable".to_string()];
    let out = gameinfo_text(&text, &set, &off).unwrap();
    assert!(out.contains("\t\t\"r_aspectratio\"\t\"2.30\"\n"), "value replaced in place");
    assert!(!out.contains("// \"cl_disable_ragdolls\""), "uncommented");
    assert!(out.contains("\t\t\"cl_disable_ragdolls\"\t\"true\"\n"));
    assert!(out.contains("\t\t// CompLock Pack Builder\n\t\t\"citadel_unit_status_healthbar_highlight_speed\"\t\"100\"\n"));
    assert!(out.contains("\t\t// \"sc_clutter_enable\""), "commented out");
    assert_eq!(out.matches('{').count(), text.matches('{').count());
    // CRLF files keep CRLF.
    let crlf = gameinfo_text(&text.replace('\n', "\r\n"), &set, &off).unwrap();
    assert!(crlf.contains("\"r_aspectratio\"\t\"2.30\"\r\n"));
    assert!(gameinfo_text("no block here", &set, &off).is_err());
}

// --- apply, update, turn off ------------------------------------------------------

#[test]
fn apply_installs_the_files_and_writes_the_lines_then_turn_off_puts_everything_back() {
    let w = World::new("apply");
    publish(&w.fake, &list(&w.fake, &w.root, 1, "a"));
    let m = w.manifest();
    let pick = m.default_selection();
    let report = apply(&w.fake, &w.target(), &m, &pick).unwrap();
    assert_eq!(report.installed.len(), 3, "{report:?}");
    // CompLock's own slots when they are free.
    assert_eq!(w.slot_files(), ["pak01_dir.vpk", "pak02_dir.vpk", "pak03_dir.vpk"]);
    let text = w.gameinfo();
    assert!(gameinfo_is_complock(&w.game));
    let values = performance::convar_values(&text);
    assert_eq!(values.get("r_aspectratio").map(String::as_str), Some("2.15"));
    assert_eq!(values.get("r_farz").map(String::as_str), Some("7000"));
    assert!(report.gameinfo.unwrap() > 0);
    // The game still loads mods after the apply.
    assert!(text.contains("citadel/addons"));

    // Installed as ordinary mods, named and marked as CompLock's.
    let library = crate::import::read_library(&crate::import::library_path(&w.data)).unwrap();
    let names: Vec<&str> = library.mods.iter().map(|m| m.name.as_str()).collect();
    assert!(names.contains(&"CompLock: HUD++ (Cumulative damage)"), "{names:?}");
    assert!(library.mods.iter().all(|m| m.source == LIBRARY_SOURCE));

    let state = read_state(&w.data).unwrap();
    assert_eq!(state.paks.len(), 3);
    assert_eq!(state.revision, 1);
    assert!(!update_available(&m, &state, &stock()));

    // Applying the same pick again downloads nothing and changes nothing.
    let asked = w.fake.downloads();
    let again = apply(&w.fake, &w.target(), &m, &pick).unwrap();
    assert!(again.installed.is_empty() && again.removed.is_empty(), "{again:?}");
    assert_eq!(w.fake.downloads(), asked);

    // Turn off: the files go to the trash and Valve's values come back.
    let off = turn_off(&w.target()).unwrap();
    assert_eq!(off.removed.len(), 3);
    assert!(w.slot_files().is_empty());
    let back = w.gameinfo();
    assert!(!gameinfo_is_complock(&w.game));
    assert_eq!(performance::convar_values(&back).get("r_farz").map(String::as_str), Some("10000"));
    assert!(!back.contains("r_aspectratio"));
    assert!(read_state(&w.data).is_none());
    assert!(performance::read_record(&w.data).is_none(), "nothing re-applies after a game update");
}

#[test]
fn a_taken_slot_is_left_alone_and_complock_goes_to_the_next_free_one() {
    let w = World::new("taken");
    let addons = w.game.join("game/citadel/addons");
    let theirs = vpk(&w.root, "theirs", "player's own mod");
    std::fs::write(addons.join("pak01_dir.vpk"), &theirs).unwrap();
    publish(&w.fake, &list(&w.fake, &w.root, 1, "a"));
    let m = w.manifest();
    apply(&w.fake, &w.target(), &m, &m.default_selection()).unwrap();
    assert_eq!(std::fs::read(addons.join("pak01_dir.vpk")).unwrap(), theirs, "the player's mod is untouched");
    let state = read_state(&w.data).unwrap();
    let hud = state.paks.iter().find(|p| p.part == "hud").unwrap();
    assert_ne!(hud.slot, 1);
    turn_off(&w.target()).unwrap();
    assert_eq!(w.slot_files(), ["pak01_dir.vpk"], "only CompLock's files left");
}

#[test]
fn changing_a_variant_swaps_only_that_file() {
    let w = World::new("swap");
    publish(&w.fake, &list(&w.fake, &w.root, 1, "a"));
    let m = w.manifest();
    let mut pick = m.default_selection();
    apply(&w.fake, &w.target(), &m, &pick).unwrap();
    pick.choices.insert("particles".into(), "reduced".into());
    pick.set("soundcap", false);
    pick.set("cloth", true);
    let report = apply(&w.fake, &w.target(), &m, &pick).unwrap();
    assert_eq!(report.kept, ["CompLock: HUD++ (Cumulative damage)"]);
    assert_eq!(report.removed.len(), 2, "{report:?}");
    let state = read_state(&w.data).unwrap();
    let parts: BTreeMap<&str, u16> = state.paks.iter().map(|p| (p.part.as_str(), p.slot)).collect();
    assert_eq!(parts["particles"], 2, "the new variant takes the old one's slot");
    assert_eq!(parts["cloth"], 7);
    assert!(!parts.contains_key("soundcap"));
    // The split file arrived whole.
    let cloth = state.paks.iter().find(|p| p.part == "cloth").unwrap();
    let on_disk = std::fs::read(w.game.join("game/citadel/addons/pak07_dir.vpk")).unwrap();
    assert_eq!(sha(&on_disk), cloth.sha256);
    assert_eq!(performance::convar_values(&w.gameinfo()).get("cloth_update").map(String::as_str), Some("false"));
}

#[test]
fn a_new_complock_version_is_an_update_that_replaces_only_what_changed() {
    let w = World::new("update");
    publish(&w.fake, &list(&w.fake, &w.root, 1, "a"));
    let m1 = w.manifest();
    apply(&w.fake, &w.target(), &m1, &m1.default_selection()).unwrap();
    let state = read_state(&w.data).unwrap();

    // CompLock publishes a new HUD++.
    publish(&w.fake, &list(&w.fake, &w.root, 2, "b"));
    let m2 = w.manifest();
    assert!(update_available(&m2, &state, &stock()));
    assert_eq!(changes(&m2, &state, &stock()), ["HUD++"]);
    let report = apply(&w.fake, &w.target(), &m2, &state.selection).unwrap();
    assert_eq!(report.installed.len(), 1);
    assert_eq!(report.installed[0].1, 1, "same slot as before");
    assert_eq!(report.kept.len(), 2);
    let state = read_state(&w.data).unwrap();
    assert_eq!(state.revision, 2);
    assert!(!update_available(&m2, &state, &stock()));
}

#[test]
fn a_file_that_does_not_match_the_list_is_never_installed() {
    let w = World::new("corrupt");
    let value = list(&w.fake, &w.root, 1, "a");
    publish(&w.fake, &value);
    let m = w.manifest();
    // The server sends other bytes for HUD++.
    let url = fetch::full_url(&m.files["hud.vpk"].pieces[0].urls[0]);
    w.fake.put(&url, deflate(b"not the file CompLock lists"));
    let error = apply(&w.fake, &w.target(), &m, &m.default_selection()).unwrap_err().to_string();
    assert!(error.contains("CompLock lists"), "{error}");
    assert!(w.slot_files().is_empty(), "nothing is written before every file checks out");
    assert!(!gameinfo_is_complock(&w.game));
}

#[test]
fn offline_with_the_files_cached_still_applies_and_without_them_says_so() {
    let w = World::new("offline");
    publish(&w.fake, &list(&w.fake, &w.root, 1, "a"));
    let m = w.manifest();
    let pick = m.default_selection();
    apply(&w.fake, &w.target(), &m, &pick).unwrap();
    w.fake.go_offline();
    // Re-applying the same pick needs no download.
    apply(&w.fake, &w.target(), &m, &pick).unwrap();
    // A new variant needs one, and offline says so without touching the game.
    let before = w.slot_files();
    let mut other = pick.clone();
    other.choices.insert("particles".into(), "reduced".into());
    let error = apply(&w.fake, &w.target(), &m, &other).unwrap_err().to_string();
    assert!(error.contains("Offline"), "{error}");
    assert_eq!(w.slot_files(), before);
}

#[test]
fn a_game_update_reset_puts_complocks_lines_back_and_a_moved_file_is_still_found() {
    let w = World::new("reset");
    publish(&w.fake, &list(&w.fake, &w.root, 1, "a"));
    let m = w.manifest();
    apply(&w.fake, &w.target(), &m, &m.default_selection()).unwrap();
    // A game update puts Valve's file back.
    std::fs::write(performance::gameinfo_path(&w.game), stock()).unwrap();
    let name = performance::reapply_after_reset(&w.game, &w.data, "2026-12-20T10:00:00Z").unwrap();
    assert_eq!(name.as_deref(), Some("CompLock"));
    assert!(gameinfo_is_complock(&w.game));

    // The player moves Sound cap from slot 3 to slot 9 in the load order.
    let addons = w.game.join("game/citadel/addons");
    let files = crate::load_order::read_slot_files(&addons).unwrap();
    let plan = crate::load_order::plan_reorder(&addons, &files, &[crate::load_order::SlotMove { from: 3, to: 9 }], "t1")
        .expect("reorder plan");
    crate::load_order::apply_reorder(&plan, true).unwrap();
    let mut library = crate::import::read_library(&crate::import::library_path(&w.data)).unwrap();
    crate::load_order::remap_library(&mut library, &[crate::load_order::SlotMove { from: 3, to: 9 }]);
    crate::import::write_library(&crate::import::library_path(&w.data), &library).unwrap();
    let state = read_state(&w.data).unwrap();
    let placed = placed(&w.game, &w.data, &state);
    assert!(placed.iter().any(|(part, slot)| part == "soundcap" && *slot == Some(9)), "{placed:?}");
    turn_off(&w.target()).unwrap();
    assert!(w.slot_files().is_empty());
}

/// A check against CompLock's real list, run by hand: `DAH_COMPLOCK_SAMPLE` names a folder with
/// `pack-data.json`, `pack-data.json.sig` and a stock `gameinfo.gi` saved from the live sites.
/// Nothing of CompLock's is kept in the repository.
#[test]
#[ignore = "needs DAH_COMPLOCK_SAMPLE"]
fn the_real_list_verifies_and_its_lines_diff_cleanly() {
    let dir = PathBuf::from(std::env::var("DAH_COMPLOCK_SAMPLE").expect("DAH_COMPLOCK_SAMPLE"));
    let bytes = std::fs::read(dir.join("pack-data.json")).unwrap();
    let sig = std::fs::read(dir.join("pack-data.json.sig")).unwrap();
    fetch::verify(&bytes, &sig, &[fetch::PUBLIC_KEY]).expect("CompLock's signature");
    let m = Manifest::parse(&bytes).unwrap();
    let stock = std::fs::read_to_string(dir.join("gameinfo.gi")).unwrap();
    let mut pick = m.default_selection();
    for part in &m.parts {
        pick.set(&part.id, true);
    }
    let plan = plan(&m, &pick);
    let text = planned_gameinfo(&m, &plan, &stock).unwrap().unwrap();
    let def = crate::performance::catalog::config(ID).unwrap();
    let meta = crate::performance::fetch::CachedConfig {
        id: ID.into(),
        version: m.version(),
        commit: format!("cl{}", m.revision),
        date: m.version(),
        path: "gameinfo.gi".into(),
        blob: String::new(),
        videos: Vec::new(),
    };
    let base = crate::performance::generate::parse(&stock);
    let config = crate::performance::Config::from_texts(def, &meta, &base, &text, &[], None);
    let options = crate::performance::Options {
        opt_ins: config.switchable().map(|o| o.key.clone()).collect(),
        engine: true,
        video: None,
        edits: BTreeMap::new(),
    };
    let patched = crate::performance::apply_text(&stock, &config, &options).unwrap();
    eprintln!(
        "revision {} version {} parts {} paks {:?}\nconvars {} opt-ins {} engine {} held {:?}\nwritten {} skipped {:?}",
        m.revision,
        m.version(),
        m.parts.len(),
        plan.paks.iter().map(|p| &p.file.key).collect::<Vec<_>>(),
        config.body.convars.len(),
        config.body.opt_ins.len(),
        config.body.section_ops.len(),
        config.body.held.iter().map(|h| format!("{} ({})", h.key, h.reason)).collect::<Vec<_>>(),
        patched.written,
        patched.skipped,
    );
    let values = crate::performance::convar_values(&patched.text);
    assert_eq!(values.get("r_aspectratio").map(String::as_str), Some("2.15"));
}

/// The real network, run by hand with `DAH_COMPLOCK_LIVE=1`: CompLock's signed list and its
/// smallest file (Sound cap, about 8 KB) through `Http`.
#[test]
#[ignore = "network: deadlockconfig.com"]
fn the_live_list_and_one_small_file_come_through() {
    assert_eq!(std::env::var("DAH_COMPLOCK_LIVE").as_deref(), Ok("1"));
    let root = scratch("live");
    let m = fetch::fetch_manifest(&Http, &root.join("data")).expect("live list");
    let pak = m.files.values().min_by_key(|f| f.download_size()).unwrap();
    let path = fetch::ensure_pak(&Http, &root.join("cache"), pak).expect("live file");
    eprintln!("revision {} took {} ({} bytes) to {}", m.revision, pak.key, pak.size(), path.display());
}
