//! Reads a VPK or a single compiled Panorama file (`.vcss_c`, `.vxml_c`) with Sigil's own Rust
//! code and prints one JSON line per entry: the CRC check, the resource blocks, the Panorama
//! `DATA` block (its CRC32 and source text) and every KV3 block decoded. The site's HP bar
//! builder test (`site/test/hpbar.test.mjs`) runs it on the VPK its JavaScript writer produced.
//!
//!   cargo run -q -p deadlock-core --example panorama_probe -- <file.vpk | file.vcss_c> [--kv3]
//!
//! `--kv3` adds each decoded KV3 tree (Rust debug form) for a format study.

use std::path::Path;

use deadlock_core::vpk::{crc32, read_vpk_directory, read_vpk_entry_data};
use morphic::kv3::{self, Value};
use morphic::resource::Resource;
use serde_json::{Map, json};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(path) = args.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("usage: panorama_probe <file.vpk | file.vcss_c> [--kv3]");
        std::process::exit(2);
    };
    let dump = args.iter().any(|a| a == "--kv3");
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
                    probe(&bytes, dump, &mut line);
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
        probe(&bytes, dump, &mut line);
        println!("{}", serde_json::Value::Object(line));
    }
}

fn probe(bytes: &[u8], dump: bool, line: &mut Map<String, serde_json::Value>) {
    let resource = match Resource::parse(bytes) {
        Ok(resource) => resource,
        Err(error) => {
            line.insert("resourceError".into(), json!(error.to_string()));
            return;
        }
    };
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
    if let Some(data) = resource.find_block(*b"DATA") {
        line.insert("data".into(), panorama_data(data));
    }
    let mut trees = Map::new();
    for block in resource.blocks() {
        if &block.kind == b"DATA" {
            continue;
        }
        let Some(payload) = resource.find_block(block.kind) else {
            continue;
        };
        let kind = String::from_utf8_lossy(&block.kind).to_string();
        let mut info = Map::new();
        if let Ok(format) = kv3::Format::from_payload(payload) {
            info.insert("format".into(), json!(format.name().unwrap_or("unknown")));
        }
        info.insert(
            "magic".into(),
            json!(format!(
                "{:08x}",
                u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]])
            )),
        );
        match kv3::decode(payload) {
            Ok(root) => {
                info.insert("json".into(), to_json(&root));
                if dump {
                    info.insert("debug".into(), json!(format!("{root:?}")));
                }
            }
            Err(error) => {
                info.insert("error".into(), json!(error.to_string()));
            }
        }
        trees.insert(kind, serde_json::Value::Object(info));
    }
    line.insert("kv3".into(), serde_json::Value::Object(trees));
}

/// A Panorama `DATA` block: CRC32 of the source, a u16 count of name entries (each a NUL
/// terminated string and two u32), then the source text itself.
fn panorama_data(data: &[u8]) -> serde_json::Value {
    if data.len() < 6 {
        return json!({ "bytes": data.len() });
    }
    let crc = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    let names = u16::from_le_bytes([data[4], data[5]]);
    let mut at = 6usize;
    for _ in 0..names {
        while at < data.len() && data[at] != 0 {
            at += 1;
        }
        at += 1 + 8;
    }
    let text = &data[at.min(data.len())..];
    json!({
        "bytes": data.len(),
        "crc": crc,
        "crcOk": crc32(text) == crc,
        "names": names,
        "text": String::from_utf8_lossy(text),
    })
}

fn to_json(value: &Value) -> serde_json::Value {
    match value {
        Value::Null => serde_json::Value::Null,
        Value::Bool(b) => json!(b),
        Value::Int(i) => json!(i),
        Value::UInt(u) => json!(u),
        Value::Double(d) => json!(d),
        Value::String(s) => json!(s),
        Value::Binary(b) => json!(format!("<{} bytes>", b.len())),
        Value::Array(a) => serde_json::Value::Array(a.iter().map(to_json).collect()),
        Value::Object(o) => {
            let mut map = Map::new();
            for (key, value) in o {
                map.insert(key.clone(), to_json(value));
            }
            serde_json::Value::Object(map)
        }
    }
}
