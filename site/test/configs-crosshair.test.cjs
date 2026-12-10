// Parity: the page's crosshair preview and commands (site/configs-crosshair.js) match Sigil's
// Rust crosshair model. Run with plain Node:  node site/test/configs-crosshair.test.cjs
// Vectors: rust/crates/deadlock-core/tests/fixtures/crosshair-web-parity.json, written and kept
// current by the Rust test `crosshair_web_parity_is_current` (tests/site_export.rs).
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
const assert = require("assert");
const xh = load("configs-crosshair.js");

const repo = path.resolve(__dirname, "..", "..");
const vectors = JSON.parse(fs.readFileSync(
  path.join(repo, "rust/crates/deadlock-core/tests/fixtures/crosshair-web-parity.json"), "utf8"));

let passed = 0;
function check(name, fn) {
  try { fn(); passed++; } catch (error) {
    console.error("FAIL " + name + "\n" + (error && error.message || error));
    process.exitCode = 1;
  }
}

const rect = (r) => [r.x, r.y, r.w, r.h];
const rects = (list) => plainCopy(list).map(rect);

check("defaults", () => {
  assert.deepStrictEqual(plainCopy(xh.normalize(vectors.defaults)), plainCopy(xh.DEFAULTS));
  assert.deepStrictEqual(plainCopy(xh.normalize(vectors.gameDefaults)), plainCopy(xh.GAME_DEFAULTS));
});

check("built-in presets", () => {
  const ours = xh.presets();
  assert.deepStrictEqual(plainCopy(ours.map((p) => [p.id, p.name])), vectors.presets.map((p) => [p.id, p.name]));
  ours.forEach((p, i) => assert.deepStrictEqual(plainCopy(xh.normalize(p.settings)), plainCopy(xh.normalize(vectors.presets[i].settings)), p.id));
});

for (const c of vectors.cases) {
  const settings = xh.normalize(c.settings);
  check(c.name + " commands", () => {
    assert.strictEqual(xh.commands(settings).join("\n"), c.commands);
    assert.strictEqual(xh.consoleLine(settings), c.console);
  });
  for (const l of c.layouts) {
    check(c.name + " layout at " + l.scale, () => {
      const got = xh.layout(settings, l.scale);
      assert.deepStrictEqual(rects(got.pips), l.pips);
      assert.deepStrictEqual(rects(got.pipOutlines), l.pipOutlines);
      assert.deepStrictEqual(rect(plainCopy(got.dot)), l.dot);
      assert.deepStrictEqual(rect(plainCopy(got.dotOutline)), l.dotOutline);
      assert.strictEqual(got.pipOutlineBorder, l.pipOutlineBorder);
      assert.strictEqual(got.dotOutlineBorder, l.dotOutlineBorder);
      assert.strictEqual(got.reach, l.reach);
    });
  }
}

check("autoexec block replaces and keeps other lines", () => {
  const c = xh.normalize(vectors.defaults);
  const once = xh.applyToAutoexec("fps_max 240\n", c);
  assert.ok(once.startsWith("fps_max 240\n" + xh.BEGIN + "\n"));
  const twice = xh.applyToAutoexec(once + "bind x y\n", Object.assign({}, c, { colorR: 9 }));
  assert.strictEqual(twice.split(xh.BEGIN).length, 2);
  assert.ok(twice.includes("citadel_crosshair_color_r 9"));
  // As crosshair::apply_to_autoexec: the lines after the block follow it.
  assert.ok(twice.includes(xh.END + "\nbind x y\n"), JSON.stringify(twice.slice(-80)));
});

console.log((process.exitCode ? "FAILED, " : "ok, ") + passed + " checks passed");
