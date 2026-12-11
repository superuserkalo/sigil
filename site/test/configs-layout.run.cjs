// Runs configs-layout.probe.js on every step of /deadlock-config at several widths, in headless
// Chrome, and fails when a box overlaps a sibling, sticks out of its container or the page scrolls
// sideways. No dependencies: Chrome's DevTools protocol over Node's own WebSocket.
//
//   node site/test/configs-layout.run.cjs                 serves site/ itself and probes it
//   node site/test/configs-layout.run.cjs http://host     probes a server that is already running
//   CHROME=/path/to/chrome WIDTHS=1440,1024,390 node ...
//
// Other scripts can require this file for `launch` and `serve` (screenshots, interaction checks).
"use strict";

const { spawn } = require("child_process");
const fs = require("fs");
const http = require("http");
const os = require("os");
const path = require("path");

const CHROME = process.env.CHROME || [
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome",
  "/usr/bin/chromium",
  "/usr/bin/chromium-browser"
].find((p) => fs.existsSync(p));

const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".json": "application/json",
  ".png": "image/png", ".jpg": "image/jpeg", ".woff": "font/woff", ".woff2": "font/woff2", ".ico": "image/x-icon",
  ".md": "text/markdown", ".txt": "text/plain", ".xml": "application/xml", ".svg": "image/svg+xml" };

// A static server for site/: /name serves name.html, as the deployed site does.
function serve(dir) {
  return new Promise((ok) => {
    const server = http.createServer((req, res) => {
      let p = decodeURIComponent(req.url.split("?")[0]);
      if (p === "/") p = "/index.html";
      let file = path.join(dir, p);
      if (!file.startsWith(dir)) { res.writeHead(403); res.end(); return; }
      if (!fs.existsSync(file) && fs.existsSync(file + ".html")) file += ".html";
      fs.readFile(file, (err, data) => {
        if (err) { res.writeHead(404); res.end("not found"); return; }
        res.writeHead(200, { "Content-Type": TYPES[path.extname(file)] || "application/octet-stream", "Cache-Control": "no-store" });
        res.end(data);
      });
    });
    server.listen(0, "127.0.0.1", () => ok({ url: "http://127.0.0.1:" + server.address().port, close: () => server.close() }));
  });
}

async function launch() {
  if (!CHROME) throw new Error("Chrome not found. Set CHROME to its path.");
  const profile = fs.mkdtempSync(path.join(process.env.PROBE_TMP || os.tmpdir(), "cb-probe-"));
  const chrome = spawn(CHROME, ["--headless=new", "--disable-gpu", "--hide-scrollbars", "--no-first-run", "--no-default-browser-check",
    "--remote-debugging-port=0", "--user-data-dir=" + profile, "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
  const wsUrl = await new Promise((ok, fail) => {
    let buf = "";
    chrome.stderr.on("data", (d) => {
      buf += d;
      const m = /DevTools listening on (ws:\/\/\S+)/.exec(buf);
      if (m) ok(m[1]);
    });
    chrome.on("exit", () => fail(new Error("Chrome exited before it was ready")));
    setTimeout(() => fail(new Error("Chrome did not start")), 20000);
  });
  const ws = new WebSocket(wsUrl);
  await new Promise((ok, fail) => { ws.onopen = ok; ws.onerror = fail; });
  let seq = 0;
  const waiting = new Map();
  const listeners = [];
  ws.onmessage = (e) => {
    const msg = JSON.parse(e.data);
    if (msg.id && waiting.has(msg.id)) {
      const w = waiting.get(msg.id);
      waiting.delete(msg.id);
      if (msg.error) w.fail(new Error(msg.error.message + " (" + w.method + ")")); else w.ok(msg.result);
    } else listeners.forEach((fn) => fn(msg));
  };
  const send = (method, params, sessionId) => new Promise((ok, fail) => {
    const id = ++seq;
    waiting.set(id, { ok, fail, method });
    ws.send(JSON.stringify({ id, method, params: params || {}, sessionId }));
  });

  async function page() {
    const { targetId } = await send("Target.createTarget", { url: "about:blank" });
    const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
    const cmd = (method, params) => send(method, params, sessionId);
    await cmd("Page.enable");
    await cmd("Runtime.enable");
    const errors = [];
    listeners.push((msg) => {
      if (msg.sessionId !== sessionId) return;
      if (msg.method === "Runtime.exceptionThrown") errors.push(msg.params.exceptionDetails.exception ? msg.params.exceptionDetails.exception.description : msg.params.exceptionDetails.text);
      if (msg.method === "Runtime.consoleAPICalled" && msg.params.type === "error") errors.push(msg.params.args.map((a) => a.value || a.description).join(" "));
    });
    const once = (name) => new Promise((ok) => {
      const fn = (msg) => {
        if (msg.sessionId === sessionId && msg.method === name) { listeners.splice(listeners.indexOf(fn), 1); ok(msg.params); }
      };
      listeners.push(fn);
    });
    const api = {
      errors,
      cmd,
      async size(width, height, touch) {
        await cmd("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: touch ? 2 : 1, mobile: !!touch });
        await cmd("Emulation.setTouchEmulationEnabled", { enabled: !!touch });
      },
      async goto(url) {
        const loaded = once("Page.loadEventFired");
        await cmd("Page.navigate", { url });
        await loaded;
      },
      // Runtime.evaluate in the page under test: the expressions are this repo's own test scripts.
      async eval(expression) {
        const r = await cmd("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true, userGesture: true });
        if (r.exceptionDetails) throw new Error((r.exceptionDetails.exception && r.exceptionDetails.exception.description) || r.exceptionDetails.text);
        return r.result.value;
      },
      wait(ms) { return new Promise((ok) => setTimeout(ok, ms)); },
      async until(expression, ms) {
        const end = Date.now() + (ms || 8000);
        while (Date.now() < end) {
          if (await api.eval("!!(" + expression + ")")) return true;
          await api.wait(50);
        }
        throw new Error("Timed out waiting for: " + expression);
      },
      async shot(file, full) {
        let clip;
        if (full) {
          const m = await cmd("Page.getLayoutMetrics");
          clip = { x: 0, y: 0, width: m.cssContentSize.width, height: Math.min(m.cssContentSize.height, 12000), scale: 1 };
        }
        const r = await cmd("Page.captureScreenshot", { format: "png", clip, captureBeyondViewport: !!full });
        fs.mkdirSync(path.dirname(file), { recursive: true });
        fs.writeFileSync(file, Buffer.from(r.data, "base64"));
      },
      async files(selector, paths) {
        const { root } = await cmd("DOM.getDocument", { depth: 0 });
        const { nodeId } = await cmd("DOM.querySelector", { nodeId: root.nodeId, selector });
        if (!nodeId) throw new Error("No element for " + selector);
        await cmd("DOM.setFileInputFiles", { nodeId, files: paths });
      },
      async key(key, extra) {
        const codes = { Enter: 13, Escape: 27, Tab: 9, ArrowDown: 40, ArrowUp: 38, ArrowLeft: 37, ArrowRight: 39, Home: 36, End: 35, " ": 32 };
        const base = Object.assign({ key, code: key === " " ? "Space" : key, windowsVirtualKeyCode: codes[key] || key.toUpperCase().charCodeAt(0) }, extra || {});
        if (key.length === 1) base.text = key;
        if (key === "Enter") base.text = "\r";
        await cmd("Input.dispatchKeyEvent", Object.assign({ type: "keyDown" }, base));
        await cmd("Input.dispatchKeyEvent", Object.assign({ type: "keyUp" }, base));
      },
      async click(x, y) {
        await cmd("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
        await cmd("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button: "left", clickCount: 1 });
        await cmd("Input.dispatchMouseEvent", { type: "mouseReleased", x, y, button: "left", clickCount: 1 });
      },
      async downloads(dir) {
        fs.mkdirSync(dir, { recursive: true });
        await send("Browser.setDownloadBehavior", { behavior: "allow", downloadPath: dir });
      },
      async reducedMotion(on) {
        await cmd("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: on ? "reduce" : "no-preference" }] });
      },
      close() { return send("Target.closeTarget", { targetId }); }
    };
    return api;
  }

  return {
    page,
    close() {
      try { ws.close(); } catch (_) { /* already closed */ }
      chrome.kill();
      try { fs.rmSync(profile, { recursive: true, force: true }); } catch (_) { /* Chrome may still hold it */ }
    }
  };
}

const PROBE = fs.readFileSync(path.join(__dirname, "configs-layout.probe.js"), "utf8");

// The states to probe: [name, hash, script run in the page before probing].
const STATES = [
  ["config", "#performance", ""],
  ["config-tune", "#performance", "document.querySelector('[data-tune-open]') && document.querySelector('[data-tune-open]').click()"],
  ["crosshair", "#crosshair", ""],
  ["binds", "#binds", ""],
  ["settings", "#settings", ""],
  ["hud", "#hud", ""],
  ["files", "#files", ""],
  ["server", "#server", ""]
];

async function probeAll(base, widths) {
  const browser = await launch();
  const failures = [];
  try {
    const p = await browser.page();
    for (const width of widths) {
      await p.size(width, width < 700 ? 844 : 900, width < 700);
      for (const [name, hash, script] of STATES) {
        await p.goto("about:blank");
        await p.goto(base + "/deadlock-config" + hash);
        await p.until("document.querySelector('.cb.is-ready') || document.querySelector('[data-mount=build] > *')");
        await p.wait(250);
        if (script) { await p.eval(script); await p.wait(250); }
        await p.eval(PROBE);
        const r = await p.eval("window.cbLayoutProbe()");
        const n = r.overlaps.length + r.overflows.length + r.hidden.length + r.covered.length + (r.hscroll ? 1 : 0);
        console.log((n ? "FAIL " : "ok   ") + width + " " + name + (n ? "" : ""));
        if (n) {
          failures.push({ width, name, r });
          if (r.hscroll) console.log("       page scrolls sideways by " + r.hscroll + " px");
          r.overlaps.forEach((o) => console.log("       overlap " + o.by + " at scroll " + o.scrollY + ": " + o.a + "  /  " + o.b));
          r.overflows.forEach((o) => console.log("       overflow " + o.by + ": " + o.el + "  in  " + o.container));
          r.hidden.forEach((o) => console.log("       hidden at scroll " + o.scrollY + ": " + o.el + "  under  " + o.under));
          r.covered.forEach((o) => console.log("       covered: " + o.el + "  under  " + o.under));
        }
      }
      if (p.errors.length) { console.log("       page errors: " + p.errors.join(" | ")); failures.push({ width, errors: p.errors.slice() }); p.errors.length = 0; }
    }
  } finally {
    browser.close();
  }
  return failures;
}

module.exports = { launch, serve, PROBE, probeAll, STATES };

if (require.main === module) {
  (async () => {
    const widths = (process.env.WIDTHS || "1920,1440,1024,768,390,360").split(",").map(Number);
    let base = process.argv[2];
    let server = null;
    if (!base) { server = await serve(path.join(__dirname, "..")); base = server.url; }
    const failures = await probeAll(base.replace(/\/$/, ""), widths);
    if (server) server.close();
    if (failures.length) { console.log("\n" + failures.length + " state(s) with layout problems."); process.exit(1); }
    console.log("\nNo overlaps, no overflow, no sideways scroll.");
  })().catch((err) => { console.error(err); process.exit(1); });
}
