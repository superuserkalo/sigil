//! The network half of CompLock: its signed list and its mod files, from deadlockconfig.com
//! only (ADR 0020). Behind a trait so tests serve both from memory.
//!
//! The list is checked against CompLock's Ed25519 key before it is read, and a list older than
//! the last one Sigil saw is refused. A mod file arrives as raw DEFLATE, possibly split over
//! several addresses; it is inflated and checked (size, CRC-32, SHA-256, VPK header and
//! directory) before it is kept. Nothing about the player is sent: plain GETs with Sigil's
//! user agent.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use base64::Engine;
use sha2::{Digest, Sha256};

use crate::error::{Error, Result};
use crate::install::DownloadPolicy;
use crate::util::write_atomic;

use super::{Manifest, PakFile, Piece, SITE, state_dir};

/// CompLock's signed list.
pub const FEED_URL: &str = "https://deadlockconfig.com/docs/pack/pack-data.json";
/// CompLock's public key for the list's signature, as its own installer (MIT) ships it.
pub const PUBLIC_KEY: &str = "H39tHmpMMh5GnB4Kg0EgEs2BAKlSdC2yOrdskMBzTsU=";
const MAX_LIST_BYTES: u64 = 2 * 1024 * 1024;
const LIST_FILE: &str = "pack-data.json";
const SIG_FILE: &str = "pack-data.json.sig";
const USER_AGENT: &str = concat!("Sigil/", env!("CARGO_PKG_VERSION"));
const TIMEOUT_SECONDS: u64 = 30;

/// The two requests CompLock support makes.
pub trait Remote: Sync {
    /// A small file (the list, its signature), at most `limit` bytes.
    fn get(&self, url: &str, limit: u64) -> Result<Vec<u8>>;
    /// A large file, streamed into `dir`; returns its path.
    fn download(&self, url: &str, dir: &Path) -> Result<PathBuf>;
}

/// The real network, deadlockconfig.com only.
#[derive(Default)]
pub struct Http;

/// The download policy: `https://deadlockconfig.com` and nothing else, no redirects off it.
pub fn policy() -> DownloadPolicy {
    DownloadPolicy {
        allowed_origins: vec![SITE.to_string()],
        allowed_domains: Vec::new(),
        max_bytes: super::MAX_PAK_BYTES,
        timeout_seconds: 600,
    }
}

fn friendly(status: u16) -> Error {
    match status {
        404 => Error::Network(
            "deadlockconfig.com no longer has that file. CompLock may have just published a new version: check again."
                .into(),
        ),
        403 | 429 => Error::Network(
            "deadlockconfig.com is limiting requests from this network. Try again in a few minutes.".into(),
        ),
        _ => Error::Network(format!("deadlockconfig.com returned HTTP {status}.")),
    }
}

impl Remote for Http {
    fn get(&self, url: &str, limit: u64) -> Result<Vec<u8>> {
        let checked = crate::install::WebUrl::parse(url)?;
        if !policy().allows(&checked) {
            return Err(Error::Network(format!("Sigil only asks deadlockconfig.com for CompLock, not {}.", checked.origin())));
        }
        let agent = crate::net::with_proxy(crate::net::builder())
            .middleware(crate::net::gate)
            .timeout_global(Some(Duration::from_secs(TIMEOUT_SECONDS)))
            .max_redirects(0)
            .http_status_as_error(false)
            .build()
            .new_agent();
        let mut response = agent
            .get(url)
            .header("User-Agent", USER_AGENT)
            .call()
            .map_err(|e| Error::Network(format!("deadlockconfig.com: {e}")))?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(friendly(status));
        }
        response
            .body_mut()
            .with_config()
            .limit(limit)
            .read_to_vec()
            .map_err(|e| Error::Network(format!("deadlockconfig.com: {e}")))
    }

    fn download(&self, url: &str, dir: &Path) -> Result<PathBuf> {
        match crate::install::download_retrying(url, dir, &policy(), None) {
            Ok(report) => Ok(report.path),
            Err(Error::Network(text)) if text.contains("HTTP 404") => Err(friendly(404)),
            Err(Error::Network(text)) if text.contains("HTTP 429") || text.contains("HTTP 403") => Err(friendly(429)),
            Err(other) => Err(other),
        }
    }
}

/// A full URL on CompLock's server for a list path.
pub fn full_url(path: &str) -> String {
    if path.starts_with(SITE) {
        path.to_string()
    } else {
        format!("{SITE}{path}")
    }
}

/// Ok when `sig` (base64, as CompLock publishes it) signs `bytes` under one of `keys`.
pub fn verify(bytes: &[u8], sig: &[u8], keys: &[&str]) -> Result<()> {
    let invalid = || Error::msg("CompLock's list does not carry a valid signature. Sigil did not use it.");
    let text = std::str::from_utf8(sig).map_err(|_| invalid())?.trim();
    let sig = base64::engine::general_purpose::STANDARD.decode(text).map_err(|_| invalid())?;
    if sig.len() != 64 {
        return Err(invalid());
    }
    for key in keys {
        let Ok(raw) = base64::engine::general_purpose::STANDARD.decode(key) else { continue };
        if raw.len() == 32
            && ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, &raw)
                .verify(bytes, &sig)
                .is_ok()
        {
            return Ok(());
        }
    }
    Err(invalid())
}

/// The last list Sigil checked, from app data. Checked again on read.
pub fn cached(data_dir: &Path) -> Option<Manifest> {
    cached_with(data_dir, &[PUBLIC_KEY])
}

pub fn cached_with(data_dir: &Path, keys: &[&str]) -> Option<Manifest> {
    let dir = state_dir(data_dir);
    let bytes = std::fs::read(dir.join(LIST_FILE)).ok()?;
    let sig = std::fs::read(dir.join(SIG_FILE)).ok()?;
    verify(&bytes, &sig, keys).ok()?;
    Manifest::parse(&bytes).ok()
}

/// Fetch CompLock's list, check its signature and that it is not older than the one Sigil has,
/// and keep it for offline use. Network.
pub fn fetch_manifest(remote: &dyn Remote, data_dir: &Path) -> Result<Manifest> {
    fetch_manifest_with(remote, data_dir, &[PUBLIC_KEY])
}

pub fn fetch_manifest_with(remote: &dyn Remote, data_dir: &Path, keys: &[&str]) -> Result<Manifest> {
    let bytes = remote.get(FEED_URL, MAX_LIST_BYTES)?;
    let sig = remote.get(&format!("{FEED_URL}.sig"), 1024)?;
    verify(&bytes, &sig, keys)?;
    let manifest = Manifest::parse(&bytes)?;
    if let Some(have) = cached_with(data_dir, keys)
        && have.revision > manifest.revision
    {
        return Err(Error::msg(format!(
            "deadlockconfig.com sent an older CompLock list (revision {}) than the one Sigil has ({}). Sigil kept its own.",
            manifest.revision, have.revision
        )));
    }
    let dir = state_dir(data_dir);
    write_atomic(&dir.join(LIST_FILE), &bytes)?;
    write_atomic(&dir.join(SIG_FILE), &sig)?;
    Ok(manifest)
}

/// The checked file for `pak` in `cache/<sha>/`, downloaded when it is not there. Network.
pub fn ensure_pak(remote: &dyn Remote, cache: &Path, pak: &PakFile) -> Result<PathBuf> {
    let folder = cache.join(pak.sha());
    let mut dir_path = None;
    for piece in &pak.pieces {
        let path = folder.join(&piece.name);
        if !matches_piece(&path, piece) {
            fetch_piece(remote, &folder, piece)?;
        }
        if piece.name.ends_with("_dir.vpk") {
            dir_path = Some(path);
        }
    }
    let dir_path = dir_path.ok_or_else(|| Error::msg(format!("{} has no directory file.", pak.title)))?;
    // The game reads the directory: it must parse as a VPK.
    crate::vpk::read_vpk_directory(&dir_path)
        .map_err(|e| Error::msg(format!("{} is not a VPK the game can read: {e}", pak.title)))?;
    Ok(dir_path)
}

/// A file already in the cache with the expected size and SHA-256.
fn matches_piece(path: &Path, piece: &Piece) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.len() == piece.size)
        && file_sha(path).is_ok_and(|sha| sha == piece.sha256)
}

fn file_sha(path: &Path) -> Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher)?;
    Ok(super::hex(&hasher.finalize()))
}

/// Download every address of `piece`, inflate the one DEFLATE stream they make, and keep the
/// result only when it is exactly the file CompLock lists.
fn fetch_piece(remote: &dyn Remote, folder: &Path, piece: &Piece) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    let incoming = folder.join("incoming");
    let _ = std::fs::remove_dir_all(&incoming);
    std::fs::create_dir_all(&incoming)?;
    let result = (|| {
        let mut parts = Vec::new();
        let mut compressed = 0u64;
        for url in &piece.urls {
            let path = remote.download(&full_url(url), &incoming)?;
            compressed += std::fs::metadata(&path)?.len();
            parts.push(path);
        }
        if compressed != piece.csize {
            return Err(Error::msg(format!(
                "{} arrived as {compressed} bytes where CompLock lists {}. Try again.",
                piece.name, piece.csize
            )));
        }
        let mut chained: Box<dyn Read> = Box::new(std::io::empty());
        for path in &parts {
            chained = Box::new(chained.chain(std::fs::File::open(path)?));
        }
        let mut decoder = flate2::read::DeflateDecoder::new(chained).take(piece.size + 1);
        let out_path = incoming.join(&piece.name);
        let mut out = std::fs::File::create(&out_path)?;
        let mut hasher = Sha256::new();
        let mut crc = crc32fast::Hasher::new();
        let mut written = 0u64;
        let mut head = [0u8; 4];
        let mut buffer = vec![0u8; 256 * 1024];
        loop {
            let n = decoder
                .read(&mut buffer)
                .map_err(|e| Error::msg(format!("{} did not unpack: {e}", piece.name)))?;
            if n == 0 {
                break;
            }
            if written < 4 {
                let take = (4 - written as usize).min(n);
                head[written as usize..written as usize + take].copy_from_slice(&buffer[..take]);
            }
            hasher.update(&buffer[..n]);
            crc.update(&buffer[..n]);
            out.write_all(&buffer[..n])?;
            written += n as u64;
        }
        out.sync_all()?;
        drop(out);
        let sha = super::hex(&hasher.finalize());
        let bad = |what: &str| Err(Error::msg(format!("{} {what} CompLock lists. Sigil did not keep it.", piece.name)));
        if written != piece.size {
            return bad("does not have the size");
        }
        if crc.finalize() != piece.crc {
            return bad("does not match the CRC-32");
        }
        if sha != piece.sha256 {
            return bad("does not match the SHA-256");
        }
        if piece.name.ends_with("_dir.vpk") && u32::from_le_bytes(head) != 0x55aa_1234 {
            return Err(Error::msg(format!("{} is not a VPK file.", piece.name)));
        }
        std::fs::rename(&out_path, folder.join(&piece.name))?;
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&incoming);
    result
}
