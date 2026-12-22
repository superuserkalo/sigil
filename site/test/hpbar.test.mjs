// The HP bar builder's files, read back by Sigil's own Rust code. Builds mods with
// site/hpbar-core.js (the same code the page runs), writes each as a pakNN_dir.vpk, then:
//   1. `dah vpk inspect --verify --json` reads the VPK directory and checks every CRC32;
//   2. the `panorama_probe` example (rust/crates/deadlock-core/examples) parses each file with
//      morphic's resource and KV3 readers: the blocks, the stylesheet text and its source map,
//      and the layout tree, which must be the panel tree the page wrote.
//
//   node site/test/hpbar.test.mjs              # builds the two Rust tools with cargo (one at a time)
//   HPBAR_NO_RUST=1 node site/test/hpbar.test.mjs   # the JavaScript checks only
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
// The page's scripts as the browser runs them (plain scripts, not modules), in page order.
const first = { module: { exports: {} }, TextEncoder };
runInNewContext(readFileSync(join(HERE, "..", "hitsound-core.js"), "utf8"), first, { filename: "hitsound-core.js" });
const sandbox = { SigilHitsound: first.module.exports, module: { exports: {} }, TextEncoder };
runInNewContext(readFileSync(join(HERE, "..", "hpbar-core.js"), "utf8"), sandbox, { filename: "hpbar-core.js" });
const B = sandbox.module.exports;

let passed = 0;
function check(name, fn) {
  try { fn(); passed++; } catch (error) {
    console.error("FAIL " + name + "\n" + (error && error.stack || error));
    process.exitCode = 1;
  }
}
const plain = (v) => JSON.parse(JSON.stringify(v));
// The tree as the reader gives it back: KV3 integers as plain numbers.
function plainTree(v) {
  if (Array.isArray(v)) return v.map(plainTree);
  if (v && typeof v === "object") {
    if (v.kv3) return v.v;
    return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, plainTree(x)]));
  }
  return v;
}

// ---------------------------------------------------------------- the JavaScript alone

check("stock writes an empty stylesheet", () => {
  assert.deepEqual(plain(B.rules({})), []);
  assert.deepEqual(plain(B.rules(B.preset("stock"))), []);
  assert.equal(B.presetOf({}), "stock");
});

check("normalize clamps ranges and refuses bad colours", () => {
  const s = B.normalize({ width: 9999, height: -4, size: "x", enemy: { health: "zzz", damage: "abc" }, number: "loud" });
  assert.equal(s.width, B.RANGE.width[1]);
  assert.equal(s.height, B.RANGE.height[0]);
  assert.equal(s.size, B.STOCK.size);
  assert.equal(s.enemy.health, B.STOCK.enemy.health);
  assert.equal(s.enemy.damage, "#aabbcc");
  assert.equal(s.number, "game");
});

check("every preset is its own and round-trips", () => {
  for (const p of B.PRESETS) assert.equal(B.presetOf(B.preset(p.id)), p.id);
});

check("a colour change writes one rule for that side only", () => {
  const r = plain(B.rules({ enemy: { health: "#00ff00" } }));
  assert.deepEqual(r, [[".player.enemy #UnitHealthbarInner #unit_healthbar_lagging", [["wash-color", "#00ff00"]]]]);
});

check("every selector is for heroes and names a panel of the layout", () => {
  const all = { ...B.preset("slim"), flash: false, enemy: { health: "#123456", ticks: "#ffffff" }, ally: { frame: "#222222" }, ticks: true };
  const ids = new Set([...B.layout().source.matchAll(/id="([^"]+)"/g)].map((m) => m[1]));
  for (const [sel] of B.rules(all)) {
    for (const one of sel.split(",")) {
      assert.match(one, /^\.player[.\s]/, one);
      for (const m of one.matchAll(/#([A-Za-z_]+)/g)) assert.ok(ids.has(m[1]), "no panel " + m[1] + " in " + one);
    }
  }
});

check("the source map points at the same text in the source", () => {
  const sheet = B.css({ ...B.preset("contrast"), width: 120, flash: false, place: "above" });
  const src = sheet.source.split("\n");
  assert.ok(sheet.map.length > 20);
  for (const [at, line, col] of sheet.map) {
    const a = sheet.text[at], b = src[line - 1][col - 1];
    if (a === ";" || a === "}") continue; // a semicolon or brace points back at its declaration or rule
    assert.equal(a, b, `text[${at}] ${JSON.stringify(sheet.text.slice(at, at + 12))} vs ${line}:${col}`);
  }
  assert.ok(!/\s{2}|\n/.test(sheet.text), "whitespace left in the compiled text");
});

check("the layout keeps the game's panel tree and adds one stylesheet", () => {
  const lay = B.layout();
  const root = plain(plainTree(lay.tree)).m_AST.m_pRoot;
  assert.deepEqual(root.vecChildren.map((n) => n.eType), ["STYLES", "SNIPPETS", "PANEL"]);
  const styles = root.vecChildren[0].vecChildren.map((n) => n.child.name);
  assert.deepEqual(styles, ["panorama/styles/unit_status_v2.vcss", "panorama/styles/sigil_hpbar.vcss"]);
  for (const id of ["UnitStatus", "UnitHealthbar", "UnitHealthbarInner", "unit_healthbar_lagging", "unit_healthbar_delta",
    "UnitHealthbarLines", "UnitHealthbarValue", "UnitShieldbar", "StatusEffects", "CriticalIndicator"]) {
    assert.ok(lay.source.includes('id="' + id + '"'), id);
  }
  // Every node's line and column point at its tag in the source.
  const lines = lay.source.split("\r\n");
  (function walk(n) {
    if (n.sourceLineColumn && n.sourceLineColumn.length) {
      const [line, col] = n.sourceLineColumn;
      const tag = { STYLES: "styles", SNIPPETS: "snippets", SNIPPET: "snippet", INCLUDE: "include" }[n.eType] || n.name;
      assert.equal(lines[line - 1].slice(col - 1, col - 1 + tag.length), tag, n.eType + " at " + line + ":" + col);
    }
    (n.vecChildren || []).concat(n.child ? [n.child] : []).forEach(walk);
  })(root);
});

check("the health number sits where the game's stylesheet puts it", () => {
  // Stock: right aligned 10 px inside the bar's right end, its box 5 px below the bar's top.
  assert.deepEqual(plain(B.numberAt({})), { anchor: "right", x: 69, top: 5 });
  for (const width of [50, 79, 140]) {
    assert.equal(B.numberAt({ width, place: "center" }).x, width / 2, "centre at width " + width);
    assert.equal(B.numberAt({ width, place: "above" }).x, width / 2);
  }
  assert.equal(B.numberAt({ place: "above", size: 20 }).top, -24);
  assert.equal(B.numberAt({ width: 140, place: "left" }).x, 4);
});

check("file names stay in pak01 to pak99", () => {
  assert.equal(B.fileName(3), "pak03_dir.vpk");
  assert.equal(B.fileName(140), "pak99_dir.vpk");
});

// ---------------------------------------------------------------- the mod, read back in Rust

const cases = {
  stock: B.preset("stock"),
  contrast: B.preset("contrast"),
  custom: { ...B.preset("slim"), width: 140, height: 30, flash: false, ticks: true, number: "off",
            enemy: { health: "#00ffaa", damage: "#ff00ff", missing: "#202020", frame: "#000000", ticks: "#ffffff" } },
};
const dir = mkdtempSync(join(tmpdir(), "sigil-hpbar-"));

function cargo(args) {
  return execFileSync("cargo", ["run", "-q", ...args], {
    cwd: RUST, encoding: "utf8", env: process.env, stdio: ["ignore", "pipe", "inherit"], maxBuffer: 64 * 1024 * 1024,
  });
}

if (process.env.HPBAR_NO_RUST) {
  console.log("Rust read-back skipped (HPBAR_NO_RUST).");
} else {
  const layout = B.layout();
  for (const [name, choices] of Object.entries(cases)) {
    const mod = B.buildMod(choices);
    const sheet = B.css(choices);
    const vpk = join(dir, name + "_" + B.fileName(42));
    writeFileSync(vpk, mod.bytes);

    const inspect = JSON.parse(cargo(["-p", "dah-rs", "--", "vpk", "inspect", "--verify", "--json", vpk]));
    check(name + ": dah vpk inspect reads the directory and every CRC32 matches", () => {
      assert.equal(inspect.ok, true);
      assert.equal(inspect.version, 2);
      assert.equal(inspect.entries, 2);
      assert.equal(inspect.checked, 2);
      assert.deepEqual(inspect.failures, []);
      assert.deepEqual(inspect.archives, [0x7fff]);
    });

    const lines = cargo(["-p", "deadlock-core", "--example", "panorama_probe", "--", vpk]).trim().split("\n").map((l) => JSON.parse(l));
    const head = lines.shift();
    const byPath = Object.fromEntries(lines.map((l) => [l.path, l]));
    check(name + ": the Rust VPK reader sees the layout and the stylesheet", () => {
      assert.equal(head.entries, 2);
      assert.equal(head.skipped, 0);
      assert.deepEqual(Object.keys(byPath).sort(), [B.LAYOUT_PATH, B.STYLE_PATH].sort());
    });

    check(name + ": the stylesheet parses as Valve's compiled ones do", () => {
      const s = byPath[B.STYLE_PATH];
      assert.equal(s.crcOk, true);
      assert.equal(s.resourceVersion, 3);
      assert.equal(s.fileSizeField, s.bytes);
      assert.deepEqual(s.blocks.map((b) => b.kind), ["RED2", "DATA", "SrMa"]);
      assert.equal(s.data.text, sheet.text);
      assert.equal(s.data.crcOk, true);
      assert.equal(s.data.names, 0);
      assert.equal(s.kv3.RED2.format, "generic");
      assert.equal(s.kv3.SrMa.format, "generic");
      assert.deepEqual(s.kv3.SrMa.json.DBITSLC, plain(sheet.map));
      const red2 = s.kv3.RED2.json;
      assert.equal(red2.m_InputDependencies[0].m_RelativeFilename, "panorama/styles/sigil_hpbar.css");
      assert.deepEqual(red2.m_SpecialDependencies.map((d) => d.m_String),
        ["Panorama Preprocessor Presence/Version", "Panorama Style Compiler Version"]);
    });

    check(name + ": the layout parses and holds the page's panel tree", () => {
      const l = byPath[B.LAYOUT_PATH];
      assert.equal(l.crcOk, true);
      assert.equal(l.resourceVersion, 3);
      assert.equal(l.fileSizeField, l.bytes);
      assert.deepEqual(l.blocks.map((b) => b.kind), ["RED2", "DATA", "LaCo"]);
      assert.equal(l.data.bytes, 6);
      assert.equal(l.data.names, 0);
      assert.equal(l.data.crc, l.kv3.RED2.json.m_InputDependencies[1].m_nFileCRC);
      assert.equal(l.kv3.LaCo.format, "generic");
      assert.deepEqual(l.kv3.LaCo.json, plain(plainTree(layout.tree)));
    });
  }
}


rmSync(dir, { recursive: true, force: true });
console.log(`${passed} checks passed` + (process.exitCode ? ", some failed" : ""));
