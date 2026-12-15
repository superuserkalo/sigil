// The hitsound builder's files, read back by Sigil's own Rust code. Builds a mod with
// site/hitsound-core.js (the same code the page runs), writes it as a pakNN_dir.vpk, then:
//   1. `dah vpk inspect --verify --json` reads the VPK directory and checks every CRC32;
//   2. the `vsnd_probe` example (rust/crates/deadlock-core/examples) reads each .vsnd_c with
//      morphic's resource and KV3 readers and the app's sound decoder (extract_vsnd_audio) and
//      writes the decoded audio, which must be the exact PCM the page produced.
//
//   node site/test/hitsound.test.mjs            # builds the two Rust tools with cargo (one at a time)
//   HITSOUND_NO_RUST=1 node site/test/hitsound.test.mjs   # the JavaScript checks only
//
// CARGO_TARGET_DIR is passed through, so a warm target directory makes it quick.
import { runInNewContext } from "node:vm";
import { execFileSync } from "node:child_process";
import { mkdtempSync, writeFileSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";

const HERE = dirname(fileURLToPath(import.meta.url));
const RUST = resolve(HERE, "..", "..", "rust");
// The page's script as the browser runs it (a plain script, not a module).
const sandbox = { module: { exports: {} }, TextEncoder };
runInNewContext(readFileSync(join(HERE, "..", "hitsound-core.js"), "utf8"), sandbox, { filename: "hitsound-core.js" });
const H = sandbox.module.exports;

let passed = 0;
function check(name, fn) {
  try { fn(); passed++; } catch (error) {
    console.error("FAIL " + name + "\n" + (error && error.stack || error));
    process.exitCode = 1;
  }
}

// ---------------------------------------------------------------- the JavaScript alone

check("crc32 matches the standard check value", () => {
  assert.equal(H.crc32(new TextEncoder().encode("123456789")), 0xcbf43926);
});

check("file names stay in pak01 to pak99", () => {
  assert.equal(H.fileName(7), "pak07_dir.vpk");
  assert.equal(H.fileName(99), "pak99_dir.vpk");
  assert.equal(H.fileName(0), "pak01_dir.vpk");
  assert.equal(H.fileName(140), "pak99_dir.vpk");
});

check("slots name the game's own hit sound files", () => {
  const all = H.SLOTS.flatMap((s) => s.files);
  assert.equal(new Set(all).size, all.length, "a file in two slots");
  for (const f of all) assert.match(f, /^sounds\/hit_indicators\/[a-z_\/0-9]+\.vsnd_c$/);
  assert.equal(H.SLOTS.find((s) => s.id === "hit").files.length, 6);
});

function tone(seconds, freq, rate = 44100, lead = 0) {
  const n = Math.round(seconds * rate);
  const c = new Float32Array(n);
  for (let i = Math.round(lead * rate); i < n; i++) c[i] = 0.25 * Math.sin((2 * Math.PI * freq * i) / rate);
  return c;
}

check("prepare trims silence, normalises to -1 dBFS and downmixes", () => {
  const left = tone(0.3, 440, 44100, 0.1), right = tone(0.3, 660, 44100, 0.1);
  const out = H.prepare([left, right], 44100, { trim: true, normalize: true, mono: true });
  assert.equal(out.channels.length, 1);
  assert.ok(out.channels[0].length < left.length - 0.09 * 44100, "leading silence kept");
  assert.ok(Math.abs(out.peak - Math.pow(10, -1 / 20)) < 1e-3, "peak " + out.peak);
});

check("prepare resamples 48 kHz to 44.1 kHz and cuts to length", () => {
  const out = H.prepare([tone(1, 440, 48000)], 48000, { cutMs: 250 });
  assert.equal(out.rate, 44100);
  assert.equal(out.channels[0].length, Math.round(0.25 * 44100));
});

check("pcm16 interleaves and clamps", () => {
  const pcm = H.pcm16([new Float32Array([1, -1, 0]), new Float32Array([0.5, 2, -2])]);
  assert.deepEqual(Array.from(pcm), [32767, 16384, -32768, 32767, 0, -32768]);
});

// ---------------------------------------------------------------- the mod, read back in Rust

const hit = H.pcm16(H.prepare([tone(0.18, 1500)], 44100, { normalize: true }).channels);
const stereo = H.prepare([tone(0.45, 900), tone(0.45, 1200)], 44100, { mono: false });
const headshot = H.pcm16(stereo.channels);
const kill = H.pcm16(H.prepare([tone(1.2, 300)], 44100, {}).channels);
const sounds = {
  hit: { pcm: hit, rate: 44100, channels: 1 },
  headshot: { pcm: headshot, rate: 44100, channels: 2 },
  kill: { pcm: kill, rate: 44100, channels: 1 },
};
const mod = H.buildMod(sounds);
const expected = {};
for (const slot of H.SLOTS) for (const f of slot.files) if (sounds[slot.id]) expected[f] = sounds[slot.id];

check("the mod holds every file of the chosen slots and nothing else", () => {
  assert.deepEqual([...mod.paths].sort(), Object.keys(expected).sort());
  assert.equal(mod.paths.length, 18);
  // One copy per sound: the six paths of a set point at the same bytes.
  const clipBytes = (s) => s.pcm.length * 2;
  const audio = clipBytes(sounds.hit) + clipBytes(sounds.headshot) + clipBytes(sounds.kill);
  assert.ok(mod.bytes.length < audio + 3 * 4096, "data stored more than once: " + mod.bytes.length);
});

const dir = mkdtempSync(join(tmpdir(), "sigil-hitsound-"));
const vpk = join(dir, H.fileName(77));
writeFileSync(vpk, mod.bytes);

function cargo(args, env = {}) {
  return execFileSync("cargo", ["run", "-q", ...args], {
    cwd: RUST, encoding: "utf8", env: { ...process.env, ...env }, stdio: ["ignore", "pipe", "inherit"],
    maxBuffer: 64 * 1024 * 1024,
  });
}

if (process.env.HITSOUND_NO_RUST) {
  console.log("Rust read-back skipped (HITSOUND_NO_RUST).");
} else {
  // One cargo build at a time: these run one after the other.
  const inspect = JSON.parse(cargo(["-p", "dah-rs", "--", "vpk", "inspect", "--verify", "--json", "--limit", "100", vpk]));
  check("dah vpk inspect reads the directory and every CRC32 matches", () => {
    assert.equal(inspect.ok, true);
    assert.equal(inspect.version, 2);
    assert.equal(inspect.entries, 18);
    assert.equal(inspect.checked, 18);
    assert.deepEqual(inspect.failures, []);
    assert.equal(inspect.skipped, 0);
    assert.equal(inspect.duplicates, 0);
    assert.deepEqual(inspect.archives, [0x7fff]);
  });

  const lines = cargo(["-p", "deadlock-core", "--example", "vsnd_probe", "--", vpk], { VSND_PROBE_DUMP: dir })
    .trim().split("\n").map((l) => JSON.parse(l));
  const head = lines.shift();
  check("the Rust VPK reader sees a v2 archive with 18 entries", () => {
    assert.equal(head.version, 2);
    assert.equal(head.entries, 18);
    assert.equal(head.skipped, 0);
  });
  for (const line of lines) {
    const want = expected[line.path];
    check("Rust decodes " + line.path, () => {
      assert.ok(want, "unexpected entry");
      assert.equal(line.crcOk, true);
      assert.deepEqual(line.blocks.map((b) => b.kind), ["RED2", "DATA", "CTRL"]);
      assert.equal(line.resourceVersion, 5);
      assert.equal(line.kv3Format, "generic");
      assert.equal(line.className, "CVoiceContainerDefault");
      assert.equal(line.sound.m_nFormat, "PCM16");
      assert.equal(line.sound.m_nRate, 44100);
      assert.equal(line.sound.m_nChannels, want.channels);
      assert.equal(line.sound.m_nSampleCount, want.pcm.length / want.channels);
      assert.equal(line.sound.m_nStreamingSize, want.pcm.length * 2);
      assert.equal(line.fileSizeField + line.sound.m_nStreamingSize, line.bytes);
      assert.equal(line.audio.kind, "pcm16");
      assert.equal(line.audio.rate, 44100);
      assert.equal(line.audio.channels, want.channels);
      // The decoder's WAV carries exactly the samples the page wrote.
      const wav = readFileSync(line.saved);
      const data = wav.subarray(44);
      assert.equal(wav.toString("latin1", 36, 40), "data");
      const mine = Buffer.from(want.pcm.buffer, want.pcm.byteOffset, want.pcm.length * 2);
      assert.equal(data.length, mine.length);
      assert.ok(data.equals(mine), "decoded samples differ from the page's PCM");
    });
  }
}

rmSync(dir, { recursive: true, force: true });
console.log(`${passed} checks passed` + (process.exitCode ? ", some failed" : ""));
