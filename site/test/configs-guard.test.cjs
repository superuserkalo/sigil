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

const res = G.cleanLink(hostile, { convars, commands, tabs: ALL_TABS, configKeys: { r_farz: true, r_shadows: true } });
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

console.log((process.exitCode ? "FAILED, " : "ok, ") + passed + " checks passed");
