// The /deadlock-config flow in headless Chrome: the seven steps with Back and Next, a slider's
// value written into the files as it is (not the nearest config's), the FPS figure measured for
// CompLock and estimated for another config, the zip with the visitor's own gameinfo.gi patched,
// share links (new, Pack and Advanced ones from before) opening the same build, and old links to
// Server mode landing on /server-hosting. Skips when Chrome is not installed.
//   node site/test/configs-flow.test.cjs
"use strict";

const fs = require("fs");
const os = require("os");
const path = require("path");
const assert = require("assert");
const { launch, serve } = require("./configs-layout.run.cjs");

const b64 = (o) => Buffer.from(JSON.stringify(o)).toString("base64").replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
const STOCK = path.join(__dirname, "..", "..", "rust", "crates", "deadlock-core", "tests", "fixtures", "stock-gameinfo.gi");

let passed = 0;
async function check(name, fn) {
  try { await fn(); passed++; } catch (error) {
    console.error("FAIL " + name + "\n" + (error && error.stack || error));
    process.exitCode = 1;
  }
}

(async () => {
  let browser;
  try { browser = await launch(); } catch (e) { console.log("skipped: " + e.message); return; }
  const server = await serve(path.join(__dirname, ".."));
  const p = await browser.page();
  await p.size(1440, 900, false);
  const open = async (hash) => {
    await p.goto("about:blank");
    await p.goto(server.url + "/deadlock-config" + (hash || ""));
    await p.until("document.querySelector('.cb.is-ready')");
    await p.wait(150);
  };
  const ev = (js) => p.eval("(() => { " + js + " })()");
  // The lines a file's "i" shows: what the file writes.
  const lines = async (which) => ev(
    "var b = document.querySelector('.res [data-info=\"file:" + which + "\"]'); b.click();" +
    "var pre = document.querySelector('[data-pop] .pop__lines'); var t = pre ? pre.textContent : ''; b.click(); return t;");
  const step = () => ev("return document.querySelector('.cb').getAttribute('data-step')");
  const fps = () => ev("return { avg: document.querySelector('.res [data-n=avg]').textContent, est: document.querySelector('[data-fps]').getAttribute('data-est') }");

  try {
    await check("the steps run Config to Files with Next and back with Back", async () => {
      await open("");
      assert.strictEqual(await step(), "config");
      const seen = [await step()];
      for (let i = 0; i < 6; i++) {
        await ev("document.querySelector('[data-next]').click()");
        seen.push(await step());
      }
      assert.deepStrictEqual(seen, ["config", "performance", "crosshair", "binds", "settings", "hud", "files"]);
      assert.strictEqual(await ev("return document.querySelector('[data-next]').hidden"), true);
      await ev("document.querySelector('[data-back]').click()");
      assert.strictEqual(await step(), "hud");
      assert.strictEqual(await ev("return document.querySelectorAll('.pane:not([hidden])').length"), 1);
      // The result is on every step.
      assert.strictEqual(await ev("return !!document.querySelector('.well--rail [data-dl]').offsetParent"), true);
    });

    await check("CompLock's gain is measured; another config's is an estimate", async () => {
      await open("");
      const own = await fps();
      assert.strictEqual(own.est, "0");
      assert.match(own.avg, /^\+\d+\.\d%$/);
      await ev("document.querySelector('[data-presets] [data-v=sqooky]').click()");
      await p.wait(700);
      const other = await fps();
      assert.strictEqual(other.est, "1");
      assert.notStrictEqual(other.avg, own.avg);
      assert.match(await ev("return location.hash"), /^#config~/);
    });

    await check("a slider writes the value itself into gameinfo.gi", async () => {
      await open("#performance");
      // CompLock's far plane is 7000: eighteen steps of 100 down is 5200, which no config ships.
      await ev("var s = document.querySelector('[data-row=drawdist] .sl'); for (var i = 0; i < 18; i++) s.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft', bubbles: true }));");
      await p.wait(300);
      assert.strictEqual(await ev("return document.querySelector('[data-row=drawdist] [data-val]').textContent"), "5200");
      const gi = await lines("gi");
      assert.match(gi, /^r_farz 5200$/m);
      await ev("document.querySelector('[data-steps] [data-v=settings]').click()");
      await ev("var s = document.querySelector('[data-row=fov] .sl'); for (var i = 0; i < 17; i++) s.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));");
      await p.wait(300);
      assert.match(await lines("gi"), /^citadel_camera_hero_fov 107$/m);
      assert.match(await ev("return document.querySelector('[data-view-over]').textContent"), /over stock/);
      // The link carries the exact values and opens the same file.
      const hash = await ev("return location.hash");
      await open(hash.replace(/^#\w+/, "#files"));
      const again = await lines("gi");
      assert.match(again, /^r_farz 5200$/m);
      assert.match(again, /^citadel_camera_hero_fov 107$/m);
      assert.strictEqual(await step(), "files");
    });

    await check("your own gameinfo.gi comes back patched in the zip", async () => {
      const dir = fs.mkdtempSync(path.join(process.env.PROBE_TMP || os.tmpdir(), "cb-dl-"));
      await p.downloads(dir);
      await open("#files~" + b64({ k: { r: { drawdist: "=5200" } }, s: { fps_max: "240" }, l: { novid: true } }));
      await p.files("#file-gi", [STOCK]);
      await p.until("document.querySelector('[data-file=gi][data-has=\"1\"]')");
      await ev("document.querySelector('.res [data-dl]').click()");
      let zip = null;
      for (let i = 0; i < 60 && !zip; i++) {
        await p.wait(100);
        const f = fs.readdirSync(dir).filter((n) => n.endsWith(".zip"))[0];
        if (f && fs.statSync(path.join(dir, f)).size > 0) zip = fs.readFileSync(path.join(dir, f), "latin1");
      }
      assert.ok(zip, "no zip arrived");
      ["Install.bat", "Uninstall.bat", "install.sh", "setup/setup.ps1", "setup/setup.py", "setup/build.json", "game/citadel/gameinfo.gi",
        "game/citadel/cfg/autoexec.cfg", "README.txt", "setup/LICENSE-CompLock.txt"].forEach((n) => assert.ok(zip.includes(n), n + " missing"));
      ["hud.vpk", "soundcap.vpk", "particlepruning_stocktracers.vpk"].forEach((n) => assert.ok(zip.includes(n), "the build lacks CompLock's " + n));
      assert.ok(/Game citadel\/addons/.test(zip), "the addons folder is not mounted");
      assert.ok(!zip.includes("Paste into a ConVars section"), "a list of lines to paste went in");
      assert.ok(/r_farz\s+"?5200/.test(zip), "the patched gameinfo.gi lacks the slider's value");
      assert.ok(zip.includes("fps_max 240"), "autoexec.cfg lacks fps_max");
      assert.ok(zip.includes("-novid"), "launch options missing");
      assert.ok(/sigil/i.test(zip), "Sigil's markers missing");
      fs.rmSync(dir, { recursive: true, force: true });
    });

    await check("Pack and Advanced links from before still open their builds", async () => {
      // A Pack mode link: base, community rows, a CompLock choice.
      await open("#pack~" + b64({ k: { b: "sqooky", r: { shadows: "on", drawdist: "4500", fov: "110", "cl-particles": "reduced" } } }));
      assert.strictEqual(await step(), "config");
      assert.strictEqual(await ev("return document.querySelector('[data-presets] [data-v=sqooky]').getAttribute('aria-checked')"), "true");
      let gi = await lines("gi");
      assert.match(gi, /^r_farz 4500$/m);
      assert.match(gi, /^citadel_camera_hero_fov 110$/m);
      // A link from the old /performance page: that config's own file, nothing added.
      await open("#performance~" + b64({ p: { i: "piggy" } }));
      assert.strictEqual(await step(), "performance");
      gi = await lines("gi");
      assert.doesNotMatch(gi, /citadel_damage_text_batching_window_individual/);
      assert.match(await ev("return document.querySelector('[data-config-name]').textContent"), /Light/);
      // An Advanced link with a field of view in autoexec.cfg, binds and a crosshair.
      await open("#tune~" + b64({ p: { i: "optilock-ultra-potato", v: 1 }, x: { dotSize: 8, pipGap: 2 }, s: { fps_max: "240", citadel_camera_hero_fov: "85" }, b: [["F5", "toggleconsole"]], l: { novid: true } }));
      assert.strictEqual(await step(), "performance");
      assert.match(await lines("gi"), /^citadel_camera_hero_fov 85$/m);
      const auto = await lines("auto");
      assert.match(auto, /^bind "F5" "toggleconsole"$/m);
      assert.match(auto, /^fps_max 240$/m);
      assert.match(auto, /pip_gap 2/);
      assert.strictEqual(await ev("return !!document.querySelector('.notice')"), true);
    });

    await check("old links to Server mode land on /server-hosting", async () => {
      for (const where of ["/deadlock-config#server", "/deadlock-config#server~abc", "/deadlock-config?mode=server"]) {
        await p.goto("about:blank");
        await p.goto(server.url + where);
        await p.until("location.pathname === '/server-hosting' && document.querySelector('[data-srv-out] pre')");
      }
      assert.match(await ev("return document.querySelector('[data-srv-out]').textContent"), /hostname "Deadlock server"/);
    });

    if (p.errors.length) { console.error("page errors: " + p.errors.join(" | ")); process.exitCode = 1; }
  } finally {
    browser.close();
    server.close();
  }
  console.log(passed + " passed");
})().catch((e) => { console.error(e); process.exit(1); });
