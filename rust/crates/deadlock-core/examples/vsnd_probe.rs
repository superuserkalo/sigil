//! Reads a VPK or a single `.vsnd_c` with Sigil's own Rust code and prints one JSON line per
//! entry: the CRC check, the resource blocks, the decoded `CTRL` fields and what
//! `morphic::extract_vsnd_audio` (the decoder the app's sound preview uses) makes of the clip.
//! The site's hitsound builder test (`site/test/hitsound.test.mjs`) runs it on the VPK its
//! JavaScript writer produced.
//!
//!   cargo run -q -p deadlock-core --example vsnd_probe -- <file.vpk | file.vsnd_c> [--ctrl]
//!
//! `--ctrl` adds the whole decoded `CTRL` and `RED2` trees (Rust debug form) for a format study.
//! `VSND_PROBE_DUMP=<dir>` also writes each clip's decoded audio (WAV or MP3) into `<dir>`.

use std::path::Path;

use deadlock_core::vpk::{crc32, read_vpk_directory, read_vpk_entry_data};
use morphic::kv3::{self, Value};
use morphic::resource::Resource;
use serde_json::{Map, json};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(path) = args.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("usage: vsnd_probe <file.vpk | file.vsnd_c> [--ctrl]");
        std::process::exit(2);
    };
    let ctrl = args.iter().any(|a| a == "--ctrl");
    let path = Path::new(path);
    if path.extension().and_then(|e| e.to_str()) == Some("vpk") {
        let directory = match read_vpk_directory(path) {
            Ok(directory) => directory,
            Err(error) => {
                println!("{}", json!({ "error": error.to_string() }));
                std::process::exit(1);
            }
        };
        println!(
            "{}",
            json!({ "vpk": path.display().to_string(), "version": directory.header.version,
                    "entries": directory.entries.len(), "skipped": directory.skipped })
        );
        for entry in &directory.entries {
            let mut line = Map::new();
            line.insert("path".into(), json!(entry.path));
            match read_vpk_entry_data(&directory, entry) {
                Ok(bytes) => {
                    line.insert("crcOk".into(), json!(crc32(&bytes) == entry.crc32));
                    line.insert("bytes".into(), json!(bytes.len()));
                    if entry.path.ends_with(".vsnd_c") {
                        probe(&bytes, ctrl, &mut line);
                    }
                }
                Err(error) => {
                    line.insert("error".into(), json!(error.to_string()));
                }
            }
            println!("{}", serde_json::Value::Object(line));
        }
    } else {
        let bytes = std::fs::read(path).expect("read file");
        let mut line = Map::new();
        line.insert("path".into(), json!(path.display().to_string()));
        line.insert("bytes".into(), json!(bytes.len()));
        probe(&bytes, ctrl, &mut line);
        println!("{}", serde_json::Value::Object(line));
    }
}

fn probe(bytes: &[u8], dump: bool, line: &mut Map<String, serde_json::Value>) {
    match Resource::parse(bytes) {
        Ok(resource) => {
            let blocks: Vec<_> = resource
                .blocks()
                .iter()
                .map(|b| json!({ "kind": String::from_utf8_lossy(&b.kind), "offset": b.offset, "size": b.size }))
                .collect();
            line.insert("blocks".into(), json!(blocks));
            line.insert(
                "fileSizeField".into(),
                json!(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
            );
            line.insert(
                "resourceVersion".into(),
                json!(u16::from_le_bytes([bytes[6], bytes[7]])),
            );
            if let Some(ctrl) = resource.find_block(*b"CTRL") {
                if let Ok(format) = kv3::Format::from_payload(ctrl) {
                    line.insert(
                        "kv3Format".into(),
                        json!(format.name().unwrap_or("unknown")),
                    );
                    line.insert("kv3Guid".into(), json!(format.guid()));
                }
                line.insert(
                    "kv3Magic".into(),
                    json!(format!(
                        "{:08x}",
                        u32::from_le_bytes([ctrl[0], ctrl[1], ctrl[2], ctrl[3]])
                    )),
                );
                match kv3::decode(ctrl) {
                    Ok(root) => {
                        line.insert(
                            "className".into(),
                            json!(root.get("_class").and_then(Value::as_str)),
                        );
                        if let Some(sound) = root.get("m_vSound") {
                            let mut fields = Map::new();
                            for (key, value) in sound.as_object().unwrap_or(&[]) {
                                fields.insert(key.clone(), scalar(value));
                            }
                            line.insert("sound".into(), serde_json::Value::Object(fields));
                        }
                        if dump {
                            line.insert("ctrl".into(), json!(format!("{root:?}")));
                            if let Some(red2) = resource.find_block(*b"RED2") {
                                let red2 = kv3::decode(red2).map(|v| format!("{v:?}"));
                                line.insert(
                                    "red2".into(),
                                    json!(red2.unwrap_or_else(|e| e.to_string())),
                                );
                            }
                        }
                    }
                    Err(error) => {
                        line.insert("ctrlError".into(), json!(error.to_string()));
                    }
                }
            }
        }
        Err(error) => {
            line.insert("resourceError".into(), json!(error.to_string()));
        }
    }
    match morphic::extract_vsnd_audio(bytes) {
        Ok(morphic::VsndAudio::Mp3(mp3)) => {
            line.insert("audio".into(), json!({ "kind": "mp3", "bytes": mp3.len() }));
            save(&mp3, "mp3", line);
        }
        Ok(morphic::VsndAudio::WavPcm16 {
            wav,
            rate,
            channels,
            sample_count,
        }) => {
            line.insert(
                "audio".into(),
                json!({ "kind": "pcm16", "wavBytes": wav.len(), "rate": rate, "channels": channels,
                        "sampleCount": sample_count }),
            );
            save(&wav, "wav", line);
        }
        Err(error) => {
            line.insert("audioError".into(), json!(error.to_string()));
        }
    }
}

/// With `VSND_PROBE_DUMP=<dir>`, writes the decoded audio there (`a__b__c.wav` for `a/b/c.vsnd_c`)
/// and names the file in the line as `saved`.
fn save(bytes: &[u8], extension: &str, line: &mut Map<String, serde_json::Value>) {
    let Ok(dir) = std::env::var("VSND_PROBE_DUMP") else {
        return;
    };
    let name = line
        .get("path")
        .and_then(|p| p.as_str())
        .unwrap_or("clip")
        .rsplit_once(".vsnd_c")
        .map_or("clip", |(stem, _)| stem)
        .replace(['/', '\\'], "__");
    let out = Path::new(&dir).join(format!("{name}.{extension}"));
    if std::fs::write(&out, bytes).is_ok() {
        line.insert("saved".into(), json!(out.display().to_string()));
    }
}

fn scalar(value: &Value) -> serde_json::Value {
    match value {
        Value::Null => serde_json::Value::Null,
        Value::Bool(b) => json!(b),
        Value::Int(i) => json!(i),
        Value::UInt(u) => json!(u),
        Value::Double(d) => json!(d),
        Value::String(s) => json!(s),
        Value::Binary(b) => json!(format!("<{} bytes>", b.len())),
        Value::Array(a) => json!(format!("<array of {}>", a.len())),
        Value::Object(o) => json!(format!("<object of {}>", o.len())),
    }
}
