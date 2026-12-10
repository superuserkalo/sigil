// A share link is someone else's text: the config builder must never write a hostile line from
// one. Run with plain Node:  node site/test/configs-guard.test.cjs
// Uses the page's own data (site/data/configs/convars.json and commands.json).
"use strict";

const fs = require("fs");
const path = require("path");
const assert = require("assert");

function load(name) {
  const sandbox = { module: { exports: {} }, TextEncoder, console };
  require("vm").runInNewContext(fs.readFileSync(path.join(__dirname, "..", name), "utf8"), sandbox, { filename: name });
  return sandbox.module.exports;
}
const plainCopy = (v) => JSON.parse(JSON.stringify(v));

const G = load("configs-guard.js");
const X = load("configs-crosshair.js");
const data = path.join(__dirname, "..", "data", "configs");
const convars = JSON.parse(fs.readFileSync(path.join(data, "convars.json"), "utf8")).convars;
const commands = JSON.parse(fs.readFileSync(path.join(data, "commands.json"), "utf8")).commands;
const ALL_TABS = ["performance", "crosshair", "binds", "settings", "hud", "server"];

let passed = 0;
function check(name, fn) {
  try { fn(); passed++; } catch (error) {
    console.error("FAIL " + name + "\n" + (error && error.message || error));
    process.exitCode = 1;
  }
}

// Nothing hostile in a list of lines: no second statement, no line break, no quote outside a bind's
// own two quoted fields, and none of the commands a link must never reach.
function clean(lines) {
  for (const line of lines) {
    assert.ok(!/[\r\n]/.test(line), "line break: " + JSON.stringify(line));
    const body = line.startsWith('bind "') ? line.replace(/^bind "[^"]*" "([^"]*)"$/, "$1") : line;
    assert.ok(!/[";]/.test(body), "quote or ; in " + JSON.stringify(line));
    assert.ok(!/\b(connect|exec|alias|quit|unbindall|disconnect|rcon_password|sv_cheats|password|say)\b/i.test(body), "hostile command in " + JSON.stringify(line));
  }
}

const hostile = {
  p: {
    i: "optilock-fps",
    e: {
      r_farz: "5000\n}\nConVars {",
      sv_cheats: "1",
      rcon_password: "x",
      r_shadows: '0" exec evil "',
      citadel_camera_hero_fov: "85"
    }
  },
  x: { colorR: "255\nquit", pipGap: "1; exec evil", dotOpacity: 9 },
  b: [
    ["F5", "toggleconsole; quit"],
    ["F5", "connect 203.0.113.9"],
    ["F6", "exec evil"],
    ["F7", "alias x quit"],
    ["F8", 'say "hi"'],
    ["F9", "unbindall"],
    ["nokey", "toggleconsole"],
    ["F10", "toggleconsole\nquit"],
    ["F11", "fps_max 240"],
    ["F12", "toggleconsole"]
  ],
  s: {
    connect: "203.0.113.9",
    exec: "evil",
    alias: "x quit",
    unknown_convar_xyz: "1",
    citadel_camera_hero_fov: "170",
    fps_max: "240\nquit",
    volume: '1" ; quit',
    sv_cheats: "1",
    name: "victim",
    password: "x",
    sensitivity: "1.5",
    fps_max_ui: ""
  },
  l: { api: "vulkan -exec evil", w: "1920; quit", h: "1080", novid: true, high: "yes", extra: "+exec evil" }
};

const res = G.cleanLink(hostile, { convars, commands, tabs: ALL_TABS, config: { convars: [["r_farz", "8000"], ["r_shadows", "0"]], optIns: [] } });
const st = plainCopy(res.state);

check("gameinfo edits from a link", () => {
  assert.deepStrictEqual(Object.keys(st.p.e).sort(), ["citadel_camera_hero_fov"]);
  assert.strictEqual(st.p.e.citadel_camera_hero_fov, "85");
});

check("binds from a link", () => {
  assert.deepStrictEqual(st.b, [["F11", "fps_max 240"], ["F12", "toggleconsole"]]);
});

check("settings from a link", () => {
  assert.deepStrictEqual(st.s, { sensitivity: "1.5" });
});

check("launch options from a link", () => {
  assert.deepStrictEqual(st.l, { novid: true, h: "1080" });
  assert.strictEqual(G.launchLine(hostile.l), "-novid");
});

check("everything dropped is listed", () => {
  const dropped = plainCopy(res.dropped).join("\n");
  for (const word of ["sv_cheats", "rcon_password", "connect", "exec", "alias", "unknown_convar_xyz", "unbindall", "nokey", "extra"]) {
    assert.ok(dropped.includes(word), word + " not listed as dropped");
  }
});

check("autoexec.cfg lines from the cleaned link", () => {
  const lines = plainCopy(G.autoexecLines(convars, commands, st.s, st.b));
  assert.deepStrictEqual(lines, ["sensitivity 1.5", 'bind "F11" "fps_max 240"', 'bind "F12" "toggleconsole"']);
  clean(lines);
});

check("writers check again: a hostile state never reaches a line", () => {
  const lines = plainCopy(G.autoexecLines(convars, commands, hostile.s, hostile.b));
  clean(lines);
  assert.ok(lines.every((l) => !l.includes("citadel_camera_hero_fov 170")));
});

check("crosshair values from a link are numbers in range", () => {
  const xh = X.clamp(X.normalize(Object.assign({}, X.DEFAULTS, hostile.x)));
  const text = X.commands(xh).join("\n");
  assert.ok(!/quit|exec|;/.test(text), text);
  assert.strictEqual(xh.dotOpacity, 1);
  assert.strictEqual(xh.colorR, X.DEFAULTS.colorR);
});

check("tabs not on the page ignore their part of a link", () => {
  const r = G.cleanLink({ b: [["F5", "toggleconsole"]], s: { sensitivity: "2" }, x: { pipGap: 3 }, l: { novid: true } },
    { convars, commands, tabs: ["performance"] });
  const s = plainCopy(r.state);
  assert.deepStrictEqual(Object.keys(s), []);
  assert.strictEqual(r.dropped.length, 4);
});

check("typed server values cannot break out of their cfg line", () => {
  assert.strictEqual(G.cfgSafe('My "server"'), false);
  assert.strictEqual(G.cfgSafe("a\nrcon_password x"), false);
  assert.strictEqual(G.cfgSafe("a; quit"), false);
  assert.strictEqual(G.cfgSafe("Friends only 2"), true);
});

check("link text shown on the page is escaped", () => {
  assert.strictEqual(G.escapeHtml('<img src=x onerror="alert(1)">'), "&lt;img src=x onerror=&quot;alert(1)&quot;&gt;");
});

// gameinfo.gi edits from a link go through the same rule as every other setting from someone else;
// only exactly the chosen config's own value passes without it.
const P = load("configs-patch.js");
const perf = JSON.parse(fs.readFileSync(path.join(data, "perf.json"), "utf8"));
const stock = fs.readFileSync(path.join(__dirname, "..", "..", "rust/crates/deadlock-core/tests/fixtures/stock-gameinfo.gi"), "utf8");
const config = perf.configs.find((c) => c.id === "optilock-fps");
const own = config.convars.find((kv) => !convars[kv[0]]); // a config key Valve's player list lacks
const values = G.configValues(config);

check("config values ignore prototype keys", () => {
  assert.strictEqual(Object.getPrototypeOf(values), null);
  assert.strictEqual(G.checkEdit(convars, commands, values, "__proto__", "1"), null);
  assert.strictEqual(G.checkEdit(convars, commands, values, "constructor", "1"), null);
});

// Parsed from JSON, as a link is, so __proto__ and constructor are own keys.
const hostileEdits = JSON.parse(JSON.stringify({
  ai_debug_decisionmaking: "true",        // a server-only variable
  ai_debug_shoot_positions: "1",          // cheat-protected
  disconnect: "1",                        // a console command
  toggleconsole: "1",                     // a console command
  constructor: "1",
  [own[0]]: "1; exec evil",                // the config's own key with a value that is not plain
  sv_pvs_max_distance: "9999",            // the config's own key, but a server variable
  rcon_password: "x"
}).replace("{", '{"__proto__":"1",'));

check("hostile gameinfo.gi edits from a link are dropped", () => {
  assert.ok(Object.prototype.hasOwnProperty.call(hostileEdits, "__proto__"));
  const e = JSON.parse(JSON.stringify({ citadel_camera_hero_fov: "85" }).replace("}", "," + JSON.stringify(hostileEdits).slice(1)));
  const res = G.cleanLink({ p: { i: config.id, e } }, { convars, commands, tabs: ALL_TABS, config });
  assert.deepStrictEqual(plainCopy(res.state.p.e), { citadel_camera_hero_fov: "85" });
});

check("a config's own key takes another plain value of the same kind, nothing else", () => {
  assert.strictEqual(G.checkEdit(convars, commands, values, own[0], own[1]), own[1]);
  assert.strictEqual(G.checkEdit(convars, commands, values, "r_farz", "9000"), "9000");
  assert.strictEqual(G.checkEdit(convars, commands, values, "r_farz", "far"), null);
  assert.strictEqual(G.checkEdit(convars, commands, values, "r_farz", "9000 exec"), null);
  assert.strictEqual(G.checkEdit(convars, commands, values, "sv_pvs_max_distance", "9999"), null);
  assert.strictEqual(G.checkEdit(convars, commands, values, "sv_pvs_max_distance", values.sv_pvs_max_distance), values.sv_pvs_max_distance);
  assert.strictEqual(G.checkEdit(convars, commands, values, "r_farz_not_in_config", "1"), null);
});

check("the gameinfo.gi a hostile build makes holds none of it", () => {
  // As the page writes the file: every edit checked again (none of these was typed on the page).
  const edits = JSON.parse(JSON.stringify({ citadel_camera_hero_fov: "85" }).replace("}", "," + JSON.stringify(hostileEdits).slice(1)));
  assert.ok(Object.prototype.hasOwnProperty.call(edits, "__proto__"));
  const clean = G.cleanEdits(convars, commands, values, edits, Object.create(null));
  const options = { optIns: config.optIns.filter((o) => o.on).map((o) => o.key), engine: true, edits: plainCopy(clean.edits) };
  const text = P.applyText(stock, config, options).text;
  const block = text.slice(text.indexOf("Sigil Performance Config BEGIN"));
  for (const k of ["ai_debug_decisionmaking", "ai_debug_shoot_positions", "disconnect", "toggleconsole", "rcon_password", "__proto__", "constructor", "exec"]) {
    assert.ok(!new RegExp("^\\s*" + k + "\\s", "m").test(block), k + " reached gameinfo.gi");
  }
  const ownLine = new RegExp("^\\s*" + own[0] + "\\s+\"([^\"]*)\"", "m").exec(text);
  assert.ok(!ownLine || ownLine[1] === own[1], own[0] + " changed: " + (ownLine && ownLine[1]));
  assert.ok(/citadel_camera_hero_fov\s+"85"/.test(text));
  assert.ok(!/sv_pvs_max_distance\s+"9999"/.test(text), "a server variable changed");
});

check("an edit typed on the page keeps only the line rule", () => {
  const typed = Object.create(null);
  typed.r_custom_thing = true;
  const clean = G.cleanEdits(convars, commands, values, { r_custom_thing: "3", r_bad: "1\n}" }, typed);
  assert.deepStrictEqual(plainCopy(clean.edits), { r_custom_thing: "3" });
});

console.log((process.exitCode ? "FAILED, " : "ok, ") + passed + " checks passed");
