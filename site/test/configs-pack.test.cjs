// Pack mode of /deadlock-config: rows to settings, variants, the estimate, the summary and the
// share link (configs-pack.js), against the committed data. Run with plain Node:
//   node site/test/configs-pack.test.cjs
"use strict";

const fs = require("fs");
const path = require("path");
const assert = require("assert");

const site = path.join(__dirname, "..");
function load(name) {
  const sandbox = { module: { exports: {} }, console, Math, JSON };
  require("vm").runInNewContext(fs.readFileSync(path.join(site, name), "utf8"), sandbox, { filename: name });
  return sandbox.module.exports;
}
const data = (name) => JSON.parse(fs.readFileSync(path.join(site, "data", "configs", name), "utf8"));
const plain = (v) => JSON.parse(JSON.stringify(v));

const P = load("configs-pack.js");
const perf = data("perf.json");
const complock = data("complock.json");
const pack = data("pack.json");
const configs = perf.configs.concat([complock.config]);
const m = P.model(pack, complock, configs);
const byId = Object.fromEntries(configs.map((c) => [c.id, c]));
const values = (c) => Object.fromEntries(P.valuesOf(c));
const row = (id) => P.rowById(m, id);
const compose = (rows, base) => P.compose(m, { base: base || "complock", rows: rows || {} });
const lines = (res) => Object.fromEntries(res.config.convars);

let passed = 0;
function check(name, fn) {
  try { fn(); passed++; } catch (error) {
    console.error("FAIL " + name + "\n" + (error && error.stack || error));
    process.exitCode = 1;
  }
}

// ------------------------------------------------------------------ the data

check("every row in pack.json resolves, and every community row has variants", () => {
  const ids = pack.rows.map((r) => (r.complock ? "cl-" + r.complock : r.id));
  assert.deepStrictEqual(plain(m.rows.map((r) => r.id)), ids);
  m.rows.filter((r) => r.kind === "tweak").forEach((r) => assert.ok(r.variants.length, r.id + " has no variant"));
  const groups = pack.groups.map((g) => g.id);
  m.rows.forEach((r) => assert.ok(groups.includes(r.group), r.id + " has an unknown group " + r.group));
});

check("a variant's lines are exactly what its config writes for the row's keys", () => {
  m.rows.filter((r) => r.kind === "tweak").forEach((r) => {
    r.variants.forEach((v) => {
      if (!v.from) return;
      const own = values(byId[v.from]);
      v.lines.forEach(([k, val]) => {
        assert.strictEqual(own[k], val, r.id + "/" + v.id + ": " + k);
        assert.strictEqual(m.owners[k], r.id, k + " belongs to " + m.owners[k]);
      });
      const theirs = Object.keys(own).filter((k) => m.owners[k] === r.id);
      assert.strictEqual(v.lines.length, theirs.length, r.id + "/" + v.id + " left out some of " + v.from + "'s lines");
    });
  });
});

check("CompLock's rows own their exact keys before any pattern", () => {
  assert.strictEqual(m.owners.cloth_update, "cl-cloth");
  assert.strictEqual(m.owners.cl_disable_ragdolls, "cl-ragdolls");
  assert.strictEqual(m.owners.citadel_unit_status_breakpoint_line_small_amt, "cl-ticklines");
  // An exact one-key row wins over a pattern that also matches.
  assert.strictEqual(m.owners.citadel_player_model_force_highest_lod, "hero");
  assert.strictEqual(m.owners.mat_colorcorrection, "colour");
  assert.strictEqual(m.owners.r_drawtracers_firstperson, "tracers");
  // Interface settings are not shadows or lights.
  Object.keys(m.owners).filter((k) => /^panorama_/.test(k)).forEach((k) => assert.notStrictEqual(m.owners[k], "shadows", k));
  Object.keys(m.owners).filter((k) => /highlight/.test(k)).forEach((k) => assert.notStrictEqual(m.owners[k], "lighting", k));
});

check("CompLock's numbers are kept as it publishes them, and no community row carries one", () => {
  assert.strictEqual(row("cl-soundcap").bench.avg, "+9.7%");
  assert.strictEqual(row("cl-soundcap").bench.low, "+11.1%");
  assert.deepStrictEqual(plain(row("cl-particles").choice.map((c) => [c.id, c.bench.avg, c.bench.low])),
    [["stock", "+7.7%", "+5.1%"], ["reduced", "+9.3%", "+6.3%"]]);
  assert.strictEqual(row("cl-hpbars").bench, null);
  m.rows.filter((r) => r.kind === "tweak").forEach((r) => assert.ok(!r.bench, r.id));
  assert.strictEqual(complock.source.license, "MIT");
  assert.ok(/Copyright/.test(complock.source.licenseText));
});

// ------------------------------------------------------------------ rows to settings

check("a pack nobody touched writes exactly its base", () => {
  const off = Object.fromEntries(m.rows.filter((r) => r.kind === "complock").map((r) => [r.id, "0"]));
  ["piggy", "sqooky", "deadlock-max-fps", "complock"].forEach((id) => {
    const res = compose(off, id);
    assert.ok(res.pristine, id);
    assert.strictEqual(res.config, byId[id]);
  });
});

check("rows start as the base has them", () => {
  const base = byId.complock;
  assert.strictEqual(P.defaultState(m, base, row("drawdist")), "base");      // CompLock writes 7000
  assert.strictEqual(P.defaultState(m, base, row("shadows")), "0");          // CompLock leaves shadows
  assert.strictEqual(P.defaultState(m, base, row("aspect")), "2.15");        // the same line as OptiLock's
  assert.strictEqual(P.defaultState(m, byId.sqooky, row("drawdist")), "6800");
  assert.strictEqual(P.defaultState(m, base, row("cl-hud")), "cumulative");
  assert.strictEqual(P.defaultState(m, base, row("cl-soundcap")), "1");
  assert.strictEqual(P.defaultState(m, base, row("cl-cloth")), "0");
});

check("a variant replaces the base's lines for its row; off removes them; other lines stay", () => {
  const base = values(byId.complock);
  assert.strictEqual(base.r_farz, "7000");
  const near = lines(compose({ drawdist: "4500" }));
  assert.strictEqual(near.r_farz, "4500");
  assert.strictEqual(near.r_mapextents, "4500");
  const off = lines(compose({ drawdist: "0" }));
  assert.ok(!("r_farz" in off) && !("r_mapextents" in off));
  assert.strictEqual(off.cl_show_splashes, base.cl_show_splashes);   // a line no row changed
  const shadows = lines(compose({ shadows: "on" }));
  assert.strictEqual(shadows.lb_enable_shadow_casting, "false");
  assert.strictEqual(shadows.r_farz, "7000");
});

check("CompLock rows add their lines: cloth, ragdolls, tick lines and the damage numbers", () => {
  const res = lines(compose({ "cl-cloth": "1", "cl-ragdolls": "1", "cl-ticklines": "1", "cl-hud": "hidden" }));
  assert.strictEqual(res.cloth_update, "false");                     // CompLock's own file has true
  assert.strictEqual(res.cl_disable_ragdolls, "true");
  assert.strictEqual(res.citadel_unit_status_breakpoint_line_small_amt, "1000000");
  assert.strictEqual(res.citadel_damage_text_batching_window_individual, "2");
  const vanilla = lines(compose({ "cl-hud": "vanilla" }));
  assert.ok(!("citadel_damage_text_batching_window_individual" in vanilla));
  const off = lines(compose({ "cl-cloth": "0" }));
  assert.strictEqual(off.cloth_update, "true");
});

check("a changed pack is a config of its own that names every source and licence", () => {
  const res = compose({ shadows: "on", models: "lowest" }, "complock");
  assert.strictEqual(res.config.id, P.PACK_ID);
  assert.deepStrictEqual(plain(res.sources.map((s) => s.id)), ["complock", "optilock-fps", "optilock-ultra-potato"]);
  assert.strictEqual(res.config.source.license, "MIT and GPL-3.0");
  assert.ok(/CompLock by HoppCX/.test(res.config.credit) && /OptiLock FPS by dacooder/.test(res.config.credit));
  assert.match(res.config.commit, /^[0-9a-f]{8}$/);
  assert.deepStrictEqual(plain(res.config.sectionOps), byId.complock.sectionOps);
  // The same pack gets the same marker; another pack another one.
  assert.strictEqual(compose({ shadows: "on", models: "lowest" }).config.commit, res.config.commit);
  assert.notStrictEqual(compose({ shadows: "on" }).config.commit, res.config.commit);
});

check("the field of view row writes gameinfo.gi, past Valve's 90", () => {
  assert.strictEqual(lines(compose({ fov: "120" })).citadel_camera_hero_fov, "120");
  assert.strictEqual(P.defaultState(m, byId["optilock-fps"], row("fov")), "100");
  assert.ok(!("citadel_camera_hero_fov" in lines(compose({ fov: "0" }, "optilock-fps"))));
});

check("the patched gameinfo.gi of a pack carries Sigil's markers and its sources", () => {
  const SP = load("configs-patch.js");
  const stock = fs.readFileSync(path.join(site, "..", "rust", "crates", "deadlock-core", "tests", "fixtures", "stock-gameinfo.gi"), "utf8");
  const res = compose({ shadows: "on" });
  const out = SP.applyText(stock, res.config, { optIns: [], engine: true, edits: {} });
  const state = SP.applied(out.text);
  assert.strictEqual(state.kind, "config");
  assert.strictEqual(state.id, P.PACK_ID);
  assert.ok(out.text.includes("CompLock by HoppCX") && out.text.includes("OptiLock FPS by dacooder"));
  assert.strictEqual(SP.convarValues(out.text).lb_enable_shadow_casting, "false");
  assert.strictEqual(SP.removeText(out.text), stock);
});

// ------------------------------------------------------------------ the estimate

check("the default pack's estimate is CompLock's own: +48.2% average, +44.1% 1% low", () => {
  const e = P.estimate(m, { base: "complock", rows: {} });
  assert.strictEqual(P.signed(e.avg), "+48.2%");
  assert.strictEqual(P.signed(e.low), "+44.1%");
  assert.deepStrictEqual(plain(e.counted.map((r) => r.id)), ["cl-hud", "cl-soundcap", "cl-particles"]);
  assert.deepStrictEqual(plain(e.left), []);
});

check("the damage numbers count against vanilla's, as CompLock measured them", () => {
  const def = P.estimate(m, { base: "complock", rows: {} });
  const vanilla = P.estimate(m, { base: "complock", rows: { "cl-hud": "vanilla" } });
  const hidden = P.estimate(m, { base: "complock", rows: { "cl-hud": "hidden" } });
  assert.ok(vanilla.avg < def.avg && hidden.avg > def.avg);
  assert.deepStrictEqual(plain(vanilla.left), []);
});

check("every CompLock row on gives CompLock's measured full pack", () => {
  const all = { "cl-lowdetailmap": "1", "cl-brighterlighting": "1", "cl-cloth": "1", "cl-ragdolls": "1", "cl-ticklines": "1", "cl-hpbars": "1", "cl-particles": "reduced" };
  const e = P.estimate(m, { base: "complock", rows: all });
  assert.ok(e.avg > 0.5 && e.avg < 0.7, P.signed(e.avg));
  assert.deepStrictEqual(plain(e.left.map((r) => r.id)), ["cl-hpbars"]);
});

check("no estimate off CompLock's base or without HUD++; unmeasured rows are named", () => {
  assert.deepStrictEqual(plain(P.estimate(m, { base: "sqooky", rows: {} })), { none: "base" });
  assert.deepStrictEqual(plain(P.estimate(m, { base: "complock", rows: { "cl-hud": "0" } })), { none: "hud" });
  const e = P.estimate(m, { base: "complock", rows: { shadows: "on", drawdist: "4500" } });
  assert.deepStrictEqual(plain(e.left.map((r) => r.id)), ["shadows", "drawdist"]);
  assert.strictEqual(P.signed(e.avg), "+48.2%");
});

// ------------------------------------------------------------------ the summary

check("the summary lists what is on, with variant names, and the mods to fetch", () => {
  const s = P.summary(m, { base: "complock", rows: { shadows: "on", "cl-particles": "reduced", "cl-cloth": "1" } });
  const on = Object.fromEntries(s.on.map((x) => [x.row.id, x.label]));
  assert.strictEqual(on["cl-particles"], "Reduced tracers and hit effects");
  assert.strictEqual(on.drawdist, "As CompLock has it");
  assert.strictEqual(on.shadows, "");
  assert.strictEqual(on["cl-hud"], "Cumulative damage");
  assert.ok(!("colour" in on));
  assert.deepStrictEqual(plain(s.mods.map((x) => x.row.cid)), ["soundcap", "particles", "cloth", "hud"]);
  assert.strictEqual(s.settings, s.config.convars.length);
});

// ------------------------------------------------------------------ the share link

check("the default pack is an empty link part; changes round-trip", () => {
  assert.deepStrictEqual(plain(P.encode(m, { base: "complock", rows: {} })), {});
  const p = { base: "sqooky", rows: { shadows: "on", drawdist: "4500", "cl-hud": "hidden", "cl-soundcap": "0" } };
  const o = P.encode(m, p);
  assert.deepStrictEqual(plain(o), { b: "sqooky", r: { "cl-soundcap": "0", shadows: "on", drawdist: "4500", "cl-hud": "hidden" } });
  const back = P.decode(m, JSON.parse(JSON.stringify(o)));
  assert.deepStrictEqual(plain(back.dropped), []);
  assert.deepStrictEqual(plain(P.encode(m, back.pack)), plain(o));
  assert.deepStrictEqual(plain(compose(back.pack.rows, back.pack.base).config.convars), plain(compose(p.rows, p.base).config.convars));
});

check("a link takes only bases and states the page offers", () => {
  const r = P.decode(m, { b: "evil", r: { shadows: "on", nope: "1", drawdist: "999", "cl-hud": "1", models: "base", "__proto__": "x" } });
  assert.strictEqual(r.pack.base, "complock");
  assert.deepStrictEqual(plain(r.pack.rows), { shadows: "on" });
  assert.strictEqual(r.dropped.length, 5);
  // "As the base has it" only where the base writes the row.
  assert.deepStrictEqual(plain(P.decode(m, { b: "piggy", r: { drawdist: "base" } }).pack.rows), {});
  assert.deepStrictEqual(plain(P.decode(m, null).pack), { base: "complock", rows: {} });
});

check("the showcase manifest takes media for a pack row and for one of its versions", () => {
  const SC = load("configs-showcase.js");
  const entry = { poster: "pack-shadows.webp", alt: "Shadows off.", w: 1280, h: 720 };
  const m = SC.parse({ items: { "pack:shadows": entry, "pack:drawdist:4500": entry, "pack:Bad": entry } });
  assert.ok(m.items["pack:shadows"] && m.items["pack:drawdist:4500"]);
  assert.strictEqual(m.dropped.length, 1);
});

// ------------------------------------------------------------------ sliders: exact values

check("a slider writes the value itself, not the nearest version", () => {
  const res = compose({ drawdist: "=5200", fov: "=105", aspect: "=2.07" });
  const l = lines(res);
  assert.strictEqual(l.r_farz, "5200");
  assert.strictEqual(l.citadel_camera_hero_fov, "105");
  assert.strictEqual(l.r_aspectratio, "2.07");
  // The other lines of the draw distance row come from the version nearest 5200 (4500, kaizu's).
  const kaizu = values(byId.kaizu);
  assert.strictEqual(l.r_mapextents, kaizu.r_mapextents);
  // Over Valve's listed 90: kept as written.
  assert.strictEqual(compose({ fov: "=120" }).config.convars.filter((kv) => kv[0] === "citadel_camera_hero_fov")[0][1], "120");
});

check("an exact value the base already writes changes nothing", () => {
  assert.deepStrictEqual(plain(compose({ drawdist: "=7000", aspect: "=2.15" }).config.convars), plain(compose({}).config.convars));
  assert.deepStrictEqual(plain(compose({ aspect: "=2.3" }, "piggy").config.convars), plain(compose({}, "piggy").config.convars));
});

check("exact values round-trip through the link and refuse what the slider cannot reach", () => {
  const p = { base: "complock", rows: { drawdist: "=5200", fov: "=99" } };
  const o = P.encode(m, p);
  assert.deepStrictEqual(plain(o), { r: { drawdist: "=5200", fov: "=99" } });
  const back = P.decode(m, JSON.parse(JSON.stringify(o)));
  assert.deepStrictEqual(plain(back.pack.rows), plain(p.rows));
  const bad = P.decode(m, { r: { drawdist: "=5250", fov: "=200", aspect: "=1e3", models: "=1", shadows: "=1" } });
  assert.deepStrictEqual(plain(bad.pack.rows), {});
  assert.strictEqual(bad.dropped.length, 5);
  assert.strictEqual(P.exactState(row("aspect"), 2.0700000001), "=2.07");
  assert.strictEqual(P.exactState(row("drawdist"), 5249), "=5200");
});

// ------------------------------------------------------------------ the gain for any pack

check("CompLock's own pack is measured; any other pack is estimated", () => {
  const own = P.gain(m, { base: "complock", rows: {} });
  const exactGain = P.estimate(m, { base: "complock", rows: {} });
  assert.strictEqual(own.est, false);
  assert.ok(Math.abs(own.avg - exactGain.avg) < 1e-12);
  const other = P.gain(m, { base: "sqooky", rows: {} });
  assert.strictEqual(other.est, true);
  assert.ok(other.shared > 0 && other.shared <= other.total);
  assert.ok(other.avg > 0 && other.avg < P.maxGain(m) + 1e-9);
  // A community row on CompLock's file makes it an estimate.
  assert.strictEqual(P.gain(m, { base: "complock", rows: { shadows: "on" } }).est, true);
});

check("the estimate counts measured CompLock rows and nothing CompLock did not measure", () => {
  const base = P.gain(m, { base: "piggy", rows: {} });
  const cloth = P.gain(m, { base: "piggy", rows: { "cl-cloth": "1" } });
  assert.ok(cloth.avg > base.avg, "cloth simulation off is measured and counts");
  const shadows = P.gain(m, { base: "piggy", rows: { shadows: "on" } });
  // Shadows off adds only through the CompLock settings it shares, never by a number of its own.
  assert.ok(shadows.avg >= base.avg);
  const fov = P.gain(m, { base: "piggy", rows: { fov: "=110" } });
  assert.ok(Math.abs(fov.avg - base.avg) < 0.02);
});

console.log(passed + " passed");
