// Parity: the page's patcher (site/configs-patch.js) writes exactly what Sigil's Rust engine
// writes. Run with plain Node, no dependencies:  node site/test/configs-patch.test.cjs
//
// - every case in rust/crates/deadlock-core/tests/fixtures/performance/web-parity.json (written by
//   the Rust test `web_parity_vectors_are_current`, which also checks the golden fixtures),
//   byte for byte, plus turning the config off again;
// - the two golden fixtures themselves;
// - every config in site/data/configs/perf.json against the hash of Rust's output on the stock
//   fixture;
// - video.txt cases, byte for byte.
"use strict";

// The site scripts are plain browser scripts (the repository root is an ES module package), so
// they run here in a sandbox that gives them `module.exports`.
function load(name) {
  const sandbox = { module: { exports: {} }, TextEncoder, console };
  require("vm").runInNewContext(require("fs").readFileSync(require("path").join(__dirname, "..", name), "utf8"), sandbox, { filename: name });
  return sandbox.module.exports;
}
// Values from the sandbox carry its own Array and Object: compare plain copies.
const plainCopy = (v) => JSON.parse(JSON.stringify(v));

const fs = require("fs");
const path = require("path");
const crypto = require("crypto");
const assert = require("assert");
const patch = load("configs-patch.js");

const repo = path.resolve(__dirname, "..", "..");
const fixtures = path.join(repo, "rust/crates/deadlock-core/tests/fixtures");
const stock = fs.readFileSync(path.join(fixtures, "stock-gameinfo.gi"), "utf8");
const vectors = JSON.parse(fs.readFileSync(path.join(fixtures, "performance/web-parity.json"), "utf8"));

let passed = 0;
function check(name, fn) {
  try {
    fn();
    passed++;
  } catch (error) {
    console.error("FAIL " + name);
    console.error(error && error.message ? error.message.slice(0, 2000) : error);
    process.exitCode = 1;
  }
}

function firstDifference(a, b) {
  const n = Math.min(a.length, b.length);
  for (let i = 0; i < n; i++) if (a[i] !== b[i]) return i;
  return a.length === b.length ? -1 : n;
}

function same(actual, expected, label) {
  if (actual === expected) return;
  const at = firstDifference(actual, expected);
  throw new Error(label + ": differs at " + at + "\n  got:      " + JSON.stringify(actual.slice(Math.max(0, at - 60), at + 60)) +
    "\n  expected: " + JSON.stringify(expected.slice(Math.max(0, at - 60), at + 60)));
}

for (const c of vectors.cases) {
  check("gameinfo " + c.name, () => {
    const input = c.input == null ? stock : c.input;
    const out = patch.applyText(input, c.config, c.options);
    same(out.text, c.expected, c.name);
    if (c.golden) same(out.text, fs.readFileSync(path.join(fixtures, "performance", c.golden), "utf8"), c.golden);
    same(patch.removeText(out.text), c.removed, c.name + " turned off");
    const on = patch.applied(out.text);
    assert.strictEqual(on.kind, "config");
    assert.strictEqual(on.id, c.config.id);
  });
}

check("refuses Grimoire's own config", () => {
  assert.throws(() => patch.applyText(stock + "\n// grimoire-perf\n", vectors.cases[0].config, vectors.cases[0].options), /Grimoire/);
});

check("refuses a file without ConVars", () => {
  assert.throws(() => patch.applyText("GameInfo\n{\n\tgame \"citadel\"\n}\n", vectors.cases[0].config, vectors.cases[0].options), /ConVars/);
});

check("stock fixture reads as gameinfo", () => {
  assert.ok(patch.looksLikeGameinfo(stock));
  assert.ok(!patch.looksLikeGameinfo("\"config\"\n{\n}\n"));
});

for (const v of vectors.video || []) {
  check("video " + v.name, () => {
    const out = patch.applyVideo(v.input, v.settings);
    same(out.text, v.expected, v.name);
    assert.strictEqual(out.written, v.written, v.name + " written count");
  });
}

check("the addons folder and the lines a modded game needs are mounted, as deploy.rs writes them", () => {
  const bare = "GameInfo\n{\n\tFileSystem\n\t{\n\t\tSearchPaths\n\t\t{\n\t\t\t// Game citadel\n\t\t\tGame\t\tcitadel\n\t\t\tGame\t\tcore\n\t\t}\n\t}\n}\n";
  const want = bare.replace("\t\t\tGame\t\tcitadel\n", "\t\t\tGame citadel/addons\n\t\t\tGame_UILanguage\t\tcitadel_*LANGUAGE*\n\t\t\tGame_LowViolence\t\tcitadel_lv\n\t\t\tGame\t\tcitadel\n")
    .replace("core\n\t\t}", "core\n\t\t\tMod\t\tcitadel\n\t\t\tWrite\t\tcitadel\n\t\t\tMod\t\tcore\n\t\t\tWrite\t\tcore\n\t\t}");
  same(patch.mountAddons(bare), want, "bare");
  same(patch.mountAddons(want), want, "a second time");
  const crlf = (t) => t.split("\n").join("\r\n");
  same(patch.mountAddons(crlf(bare)), crlf(want), "CRLF");
  assert.throws(() => patch.mountAddons("GameInfo {}"));
  // Turning the config off leaves only the mounts.
  const perf = JSON.parse(fs.readFileSync(path.join(repo, "site/data/configs/perf.json"), "utf8")).configs[0];
  same(patch.removeText(patch.mountAddons(patch.applyText(stock, perf, {}).text)), patch.mountAddons(stock), "removed");
});

const perfPath = path.join(repo, "site/data/configs/perf.json");
if (fs.existsSync(perfPath)) {
  const perf = JSON.parse(fs.readFileSync(perfPath, "utf8"));
  for (const config of perf.configs) {
    check("real config " + config.id, () => {
      const options = {
        optIns: config.optIns.filter((o) => o.on).map((o) => o.key),
        engine: true,
        edits: {}
      };
      const text = patch.applyText(stock, config, options).text;
      const hash = crypto.createHash("sha256").update(text, "utf8").digest("hex");
      assert.strictEqual(hash, config.stockSha256, config.id + " differs from Rust's output");
      same(patch.removeText(text), stock, config.id + " turned off");
    });
  }
} else {
  console.error("note: " + perfPath + " missing; real configs not checked");
}

console.log((process.exitCode ? "FAILED, " : "ok, ") + passed + " checks passed");
