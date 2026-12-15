// The showcase manifest, the dates, the field of view maths and the one-zip download of
// /deadlock-config. Run with plain Node:  node site/test/configs-showcase.test.cjs
"use strict";

const fs = require("fs");
const path = require("path");
const assert = require("assert");
const { execFileSync } = require("child_process");

function load(name) {
  const sandbox = { module: { exports: {} }, TextEncoder, console, Math };
  require("vm").runInNewContext(fs.readFileSync(path.join(__dirname, "..", name), "utf8"), sandbox, { filename: name });
  return sandbox.module.exports;
}
const plainCopy = (v) => JSON.parse(JSON.stringify(v));

const SC = load("configs-showcase.js");
const Z = load("configs-zip.js");
const site = path.join(__dirname, "..");
const perf = JSON.parse(fs.readFileSync(path.join(site, "data", "configs", "perf.json"), "utf8"));

let passed = 0;
function check(name, fn) {
  try { fn(); passed++; } catch (error) {
    console.error("FAIL " + name + "\n" + (error && error.stack || error));
    process.exitCode = 1;
  }
}
const near = (a, b, msg) => assert.ok(Math.abs(a - b) < 1e-9, (msg || "") + " " + a + " != " + b);
const tan = (deg) => Math.tan(deg * Math.PI / 360);

// ------------------------------------------------------------------ the manifest

const good = { poster: "config-boot.webp", webm: "config-boot.webm", mp4: "config-boot.mp4", alt: "The mid lane at boot's Max FPS.", w: 1280, h: 720 };

check("the committed manifest reads, and every file it names exists", () => {
  const raw = JSON.parse(fs.readFileSync(path.join(site, "data", "showcase.json"), "utf8"));
  const m = SC.parse(raw);
  assert.deepStrictEqual(plainCopy(m.dropped), []);
  Object.keys(m.items).forEach((id) => {
    const e = m.items[id];
    [e.poster, e.webm, e.mp4].filter(Boolean).forEach((url) => {
      assert.ok(fs.existsSync(path.join(site, url)), id + ": " + url + " is missing");
    });
  });
});

check("a full entry maps to files under /img/showcase/", () => {
  const m = SC.parse({ items: { "config:boot": good } });
  assert.deepStrictEqual(plainCopy(m.items["config:boot"]), {
    poster: "/img/showcase/config-boot.webp", alt: good.alt, w: 1280, h: 720,
    webm: "/img/showcase/config-boot.webm", mp4: "/img/showcase/config-boot.mp4"
  });
});

check("a poster alone is enough", () => {
  const m = SC.parse({ items: { "set:citadel_hud_visible": { poster: "hud.jpg", alt: "HUD", w: 640, h: 360 } } });
  assert.ok(m.items["set:citadel_hud_visible"]);
  assert.strictEqual(m.items["set:citadel_hud_visible"].webm, undefined);
});

check("bad entries are left out and named; good ones stay", () => {
  const m = SC.parse({ items: {
    "config:boot": good,
    "config:../x": good,
    "nope": good,
    "config:a": Object.assign({}, good, { poster: "../../etc/passwd.webp" }),
    "config:b": Object.assign({}, good, { poster: "https://example.com/x.webp" }),
    "config:c": Object.assign({}, good, { poster: "c.gif" }),
    "config:d": Object.assign({}, good, { webm: "d.mp4" }),
    "config:e": Object.assign({}, good, { alt: "  " }),
    "config:f": Object.assign({}, good, { w: 0 }),
    "config:g": Object.assign({}, good, { h: 1.5 }),
    "config:h": "poster.webp",
    "fov": Object.assign({}, good)
  } });
  assert.deepStrictEqual(Object.keys(m.items), ["config:boot"]);
  assert.strictEqual(m.dropped.length, 11);
  assert.ok(m.dropped.some((d) => /^fov: .*shotFov/.test(d)));
});

check("the fov entry needs the field of view it was taken at", () => {
  const m = SC.parse({ items: { fov: Object.assign({}, good, { shotFov: 150 }) } });
  assert.strictEqual(m.items.fov.shotFov, 150);
  assert.strictEqual(SC.parse({ items: { fov: Object.assign({}, good, { shotFov: 170 }) } }).dropped.length, 1);
});

check("a missing or broken manifest is an empty one", () => {
  [null, undefined, 3, "x", {}, { items: null }, { items: [] }].forEach((raw) => {
    assert.deepStrictEqual(Object.keys(SC.parse(raw).items), []);
  });
});

check("lookup takes the first id the manifest has", () => {
  const m = SC.parse({ items: { "set:citadel_damage_text_cumulative_mode": Object.assign({}, good, { poster: "any.webp" }),
    "set:citadel_damage_text_cumulative_mode=2": Object.assign({}, good, { poster: "two.webp" }) } });
  assert.strictEqual(SC.lookup(m, ["set:citadel_damage_text_cumulative_mode=2", "set:citadel_damage_text_cumulative_mode"]).poster, "/img/showcase/two.webp");
  assert.strictEqual(SC.lookup(m, ["set:citadel_damage_text_cumulative_mode=1", "set:citadel_damage_text_cumulative_mode"]).poster, "/img/showcase/any.webp");
  assert.strictEqual(SC.lookup(m, ["config:boot"]), null);
  assert.strictEqual(SC.lookup(null, ["config:boot"]), null);
});

check("media: a lazy poster, a clip that loads nothing until it plays", () => {
  const e = SC.parse({ items: { "config:boot": good } }).items["config:boot"];
  const html = SC.mediaHtml(e, { tag: "span", cls: "cb-cfg__media" });
  assert.ok(/^<span class="sc cb-cfg__media" style="aspect-ratio:1280 \/ 720" data-sc>/.test(html), html);
  assert.ok(/<img [^>]*loading="lazy"/.test(html));
  assert.ok(/<video [^>]*muted loop playsinline[^>]*preload="none"/.test(html));
  assert.ok(!/<video[^>]*poster=/.test(html), "the poster is the lazy img, not an eager video poster");
  assert.ok(html.indexOf('type="video/webm"') < html.indexOf('type="video/mp4"'), "webm first");
  assert.ok(/<\/span>$/.test(html));
});

check("media with reduced motion, or without a clip: the poster only", () => {
  const e = SC.parse({ items: { "config:boot": good } }).items["config:boot"];
  [SC.mediaHtml(e, { still: true }), SC.mediaHtml(SC.parse({ items: { "config:boot": { poster: "p.webp", alt: "x", w: 2, h: 1 } } }).items["config:boot"])].forEach((html) => {
    assert.ok(!/<video/.test(html) && !/data-sc>/.test(html), html);
    assert.ok(/<img /.test(html));
  });
  assert.strictEqual(SC.mediaHtml(null), "");
});

check("alt text is escaped", () => {
  const e = SC.parse({ items: { "config:boot": Object.assign({}, good, { alt: '"><script>x</script>' }) } }).items["config:boot"];
  assert.ok(!/<script>/.test(SC.mediaHtml(e)));
});

// ------------------------------------------------------------------ freshness

check("dates read as day, month and year; anything else is no date", () => {
  assert.strictEqual(SC.fmtDate("2026-12-01"), "1 Dec 2026");
  assert.strictEqual(SC.fmtDate("2026-09-30"), "30 Sep 2026");
  ["", null, "2026-13-01", "2026-1-1", "yesterday", "2026-12-00"].forEach((d) => assert.strictEqual(SC.fmtDate(d), ""));
});

check("every config in perf.json has a date the cards can show", () => {
  perf.configs.forEach((c) => assert.ok(SC.fmtDate(c.date), c.id + " " + c.date));
});

check("the history link is the config's file at its pinned commit", () => {
  const c = perf.configs.find((x) => x.id === "piggy");
  assert.strictEqual(SC.historyUrl(c.link), c.link.replace("/blob/", "/commits/"));
  perf.configs.forEach((x) => assert.ok(SC.historyUrl(x.link).startsWith("https://github.com/"), x.id));
  assert.strictEqual(SC.historyUrl("https://gamebanana.com/mods/1"), "");
  assert.strictEqual(SC.historyUrl("javascript:alert(1)//github.com/a/b/blob/" + "0".repeat(40) + "/x"), "");
});

check("Recently updated is the newest date in the data", () => {
  const n = SC.newest(perf.configs);
  const max = perf.configs.map((c) => c.date).sort().pop();
  assert.strictEqual(n.date, max);
  assert.strictEqual(SC.newest([{ date: "2026-01-02", id: "a" }, { date: "2026-03-01", id: "b" }, { date: "bad", id: "c" }]).id, "b");
  assert.strictEqual(SC.newest([]), null);
});

// ------------------------------------------------------------------ field of view

check("width gain follows tan(fov / 2)", () => {
  near(SC.widthGain(90, 90), 0);
  near(SC.widthGain(90, 100), tan(100) / tan(90) - 1);
  assert.strictEqual(Math.round(SC.widthGain(90, 100) * 100), 19);
  assert.strictEqual(Math.round(SC.widthGain(90, 110) * 100), 43);
  assert.strictEqual(Math.round(SC.widthGain(90, 150) * 100), 273);
  assert.ok(SC.widthGain(90, 75) < 0, "a narrower view is a negative gain");
});

const facts = { citadel_camera_hero_fov: "90", citadel_camera_override_fov: "90", citadel_camera_overrides_enabled: "false" };
const dflt = (k) => facts[k];
const none = () => null;

check("build fov: the game's default when nothing sets it", () => {
  assert.deepStrictEqual(plainCopy(SC.buildFov({}, none, dflt)), { stock: 90, fov: 90, asked: 90, capped: false, key: "citadel_camera_hero_fov", from: "default", unlocked: false });
});

check("build fov: the config's gameinfo.gi value, then the visitor's autoexec.cfg value", () => {
  const cfg = (k) => (k === "citadel_camera_hero_fov" ? "100" : null);
  assert.strictEqual(SC.buildFov({}, cfg, dflt).fov, 100);
  assert.strictEqual(SC.buildFov({}, cfg, dflt).from, "gameinfo");
  const mine = SC.buildFov({ citadel_camera_hero_fov: "85" }, cfg, dflt);
  assert.strictEqual(mine.fov, 85);
  assert.strictEqual(mine.from, "autoexec");
});

check("build fov: an unlocked camera uses the override, its default 90 until set", () => {
  const cfg = (k) => (k === "citadel_camera_hero_fov" ? "100" : null);
  let st = SC.buildFov({ citadel_camera_overrides_enabled: "true" }, cfg, dflt);
  assert.strictEqual(st.key, "citadel_camera_override_fov");
  assert.strictEqual(st.fov, 90);
  assert.ok(st.unlocked);
  st = SC.buildFov({ citadel_camera_overrides_enabled: "1", citadel_camera_override_fov: "120" }, cfg, dflt);
  assert.strictEqual(st.fov, 120);
  assert.strictEqual(st.stock, 90);
});

check("build fov: a value that is not a number falls back to stock", () => {
  assert.strictEqual(SC.buildFov({ citadel_camera_hero_fov: "wide" }, none, dflt).fov, 90);
});

// Valve's ranges, as the page reads them (site/data/configs/convars.json: [default, min, max, ...]).
const convars = JSON.parse(fs.readFileSync(path.join(site, "data", "configs", "convars.json"), "utf8")).convars;
const valveRange = (k) => (convars[k] ? [convars[k][1], convars[k][2]] : [null, null]);
const valveDefault = (k) => (convars[k] ? convars[k][0] : "");

check("clamp: the value the game uses, inside the convar's range", () => {
  assert.deepStrictEqual(plainCopy(SC.clamp("100", 75, 90)), { value: "90", capped: true });
  assert.deepStrictEqual(plainCopy(SC.clamp("60", 75, 90)), { value: "75", capped: true });
  assert.deepStrictEqual(plainCopy(SC.clamp("85", 75, 90)), { value: "85", capped: false });
  assert.deepStrictEqual(plainCopy(SC.clamp('"90"', 75, 90)), { value: "90", capped: false });
  assert.deepStrictEqual(plainCopy(SC.clamp("200", 50, 150)), { value: "150", capped: true });
  assert.deepStrictEqual(plainCopy(SC.clamp("5000", null, null)), { value: "5000", capped: false });
  assert.deepStrictEqual(plainCopy(SC.clamp("-1", 0, null)), { value: "0", capped: true });
  assert.deepStrictEqual(plainCopy(SC.clamp("true", 0, 1)), { value: "true", capped: false }, "text is left as it is");
});

check("Valve's ranges for the field of view settings are the ones the clamp relies on", () => {
  assert.deepStrictEqual(valveRange("citadel_camera_hero_fov"), [75, 90]);
  assert.deepStrictEqual(valveRange("citadel_camera_override_fov"), [50, 150]);
});

check("build fov: a config's 100 for the base field of view takes effect as 90", () => {
  const c = perf.configs.find((x) => x.id === perf.defaultId);
  const opt = c.optIns.find((o) => o.key === "citadel_camera_hero_fov");
  assert.ok(opt && opt.on, "the default config sets the field of view, switched on");
  assert.ok(Number(opt.value) > 90, "it asks for more than the range allows");
  const st = SC.buildFov({}, (k) => (k === opt.key ? opt.value : null), valveDefault, valveRange);
  assert.strictEqual(st.fov, 90);
  assert.strictEqual(st.asked, Number(opt.value));
  assert.strictEqual(st.capped, true);
  assert.strictEqual(st.from, "gameinfo");
  assert.strictEqual(Math.round(SC.widthGain(st.stock, st.fov) * 100), 0, "no wider than stock");
});

check("build fov: every config's base field of view is clamped to 75..90", () => {
  perf.configs.forEach((c) => {
    const values = Object.fromEntries(c.convars.concat(c.optIns.filter((o) => o.on).map((o) => [o.key, o.value])));
    const st = SC.buildFov({}, (k) => (k in values ? values[k] : null), valveDefault, valveRange);
    assert.ok(st.fov >= 75 && st.fov <= 90, c.id + " " + st.fov);
  });
});

check("build fov: the unlocked camera is clamped to 50..150, and only it goes past 90", () => {
  let st = SC.buildFov({ citadel_camera_overrides_enabled: "true", citadel_camera_override_fov: "200" }, none, valveDefault, valveRange);
  assert.strictEqual(st.fov, 150);
  assert.ok(st.capped);
  assert.strictEqual(st.from, "autoexec");
  st = SC.buildFov({ citadel_camera_overrides_enabled: "true", citadel_camera_override_fov: "20" }, none, valveDefault, valveRange);
  assert.strictEqual(st.fov, 50);
  st = SC.buildFov({ citadel_camera_overrides_enabled: "true", citadel_camera_override_fov: "120" }, none, valveDefault, valveRange);
  assert.strictEqual(st.fov, 120);
  assert.strictEqual(st.capped, false);
  st = SC.buildFov({ citadel_camera_hero_fov: "120" }, none, valveDefault, valveRange);
  assert.strictEqual(st.fov, 90, "the base field of view never passes 90");
});

check("screenshot frames: the wider view fills the box, the narrower is framed in it", () => {
  let v = SC.shotView(150, 90, 110);
  assert.strictEqual(v.outer, 110);
  assert.strictEqual(v.innerIs, "stock");
  near(v.frame, tan(90) / tan(110));
  near(v.imgScale, tan(150) / tan(110));
  assert.strictEqual(v.clamped, false);
  v = SC.shotView(150, 90, 75);
  assert.strictEqual(v.innerIs, "yours");
  near(v.frame, tan(75) / tan(90));
  v = SC.shotView(150, 90, 90);
  near(v.frame, 1);
  near(v.imgScale, tan(150) / tan(90));
});

check("screenshot frames: a view wider than the picture is cut at the picture", () => {
  const v = SC.shotView(130, 90, 150);
  assert.ok(v.clamped);
  assert.strictEqual(v.outer, 130);
  near(v.imgScale, 1);
  near(v.frame, tan(90) / tan(130));
});

check("the cone draws both views", () => {
  const svg = SC.coneSvg(90, 110);
  assert.strictEqual((svg.match(/<path /g) || []).length, 2);
  assert.ok(/aria-hidden="true"/.test(svg));
  assert.ok(!/NaN/.test(SC.coneSvg(90, 150)) && !/NaN/.test(SC.coneSvg(90, 50)));
});

// ------------------------------------------------------------------ the zip

check("crc32 of the check string", () => {
  assert.strictEqual(Z.crc32(new TextEncoder().encode("123456789")), 0xcbf43926);
  assert.strictEqual(Z.crc32(new Uint8Array(0)), 0);
});

const files = [
  { name: "autoexec.cfg", data: "fps_max 240\nbind F5 toggleconsole\n" },
  { name: "README.txt", data: "Edit this build: https://sigilmods.app/deadlock-config\n" },
  { name: "gameinfo.gi", data: "\"GameInfo\"\n{\n\tgame \"citadel\"\n}\n" }
];
const when = new Date(2026, 11, 15, 13, 45, 30);

// Reads a zip back from its central directory.
function unzip(bytes) {
  const b = Buffer.from(bytes);
  const end = b.length - 22;
  assert.strictEqual(b.readUInt32LE(end), 0x06054b50);
  const count = b.readUInt16LE(end + 10);
  let at = b.readUInt32LE(end + 16);
  const out = [];
  for (let i = 0; i < count; i++) {
    assert.strictEqual(b.readUInt32LE(at), 0x02014b50);
    const size = b.readUInt32LE(at + 20), nameLen = b.readUInt16LE(at + 28), offset = b.readUInt32LE(at + 42), crc = b.readUInt32LE(at + 16);
    const name = b.slice(at + 46, at + 46 + nameLen).toString("utf8");
    assert.strictEqual(b.readUInt32LE(offset), 0x04034b50);
    const localName = b.readUInt16LE(offset + 26);
    const data = b.slice(offset + 30 + localName, offset + 30 + localName + size);
    assert.strictEqual(Z.crc32(data), crc, name + " crc");
    out.push({ name, data: data.toString("utf8"), time: b.readUInt16LE(at + 12), date: b.readUInt16LE(at + 14) });
    at += 46 + nameLen;
  }
  return out;
}

check("the zip holds every file byte for byte, in order", () => {
  const bytes = Z.zip(files, when);
  const back = unzip(bytes);
  assert.deepStrictEqual(back.map((f) => [f.name, f.data]), files.map((f) => [f.name, f.data]));
  assert.strictEqual(back[0].date, ((2026 - 1980) << 9) | (12 << 5) | 15);
  assert.strictEqual(back[0].time, (13 << 11) | (45 << 5) | 15);
});

check("the size shown is the zip's size", () => {
  assert.strictEqual(Z.size(files), Z.zip(files, when).length);
  const names = [{ name: "réglages.txt", data: "é" }];
  assert.strictEqual(Z.size(names), Z.zip(names, when).length);
});

check("a file name with a path in it is refused", () => {
  ["../x", "a/b", "c:\\x", ""].forEach((name) => assert.throws(() => Z.zip([{ name, data: "x" }], when)));
});

check("Python's zipfile reads it (skipped without python3)", () => {
  const out = path.join(require("os").tmpdir(), "sigil-zip-test-" + process.pid + ".zip");
  fs.writeFileSync(out, Z.zip(files, when));
  try {
    let text;
    try {
      text = execFileSync("python3", ["-I", "-c",
        "import sys, zipfile\nz = zipfile.ZipFile(sys.argv[1])\nassert z.testzip() is None\nprint('|'.join(i.filename + ':' + str(i.file_size) for i in z.infolist()))", out], { encoding: "utf8" });
    } catch (error) {
      if (error.code === "ENOENT") return;
      throw error;
    }
    assert.strictEqual(text.trim(), files.map((f) => f.name + ":" + Buffer.byteLength(f.data)).join("|"));
  } finally {
    fs.unlinkSync(out);
  }
});

if (!process.exitCode) console.log("ok, " + passed + " checks passed");
