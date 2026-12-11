// Runs site/test/layout-probe.js over the built site at several widths, in headless Chrome, and
// optionally saves screenshots. No dependencies: Node 22 or newer (built-in WebSocket) and Chrome.
//
//   python3 site/build.py
//   node site/test/layout-run.mjs                      # every page type at 1440, 1024 and 390
//   node site/test/layout-run.mjs --shots out/dir      # also top, middle, bottom and full shots
//   node site/test/layout-run.mjs --pages /,/patches --widths 390
//   node site/test/layout-run.mjs --all-patches        # every patch page, not the sample
//   node site/test/layout-run.mjs --skip /deadlock-config   # leave a page out
//   node site/test/layout-run.mjs --open               # open every details element first
//
// It serves site/ itself (clean URLs as on Vercel) unless --base http://host:port is given.
// Exit code 1 when the probe reports anything. CHROME=/path/to/chrome overrides the browser.
import { spawn } from "node:child_process";
import { createServer } from "node:http";
import { readFileSync, existsSync, mkdirSync, writeFileSync, mkdtempSync, rmSync, readdirSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, extname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const SITE = resolve(HERE, "..");
const args = process.argv.slice(2);
const opt = (name, fallback) => {
  const i = args.indexOf("--" + name);
  return i === -1 ? fallback : args[i + 1];
};
const flag = (name) => args.includes("--" + name);

const widths = String(opt("widths", "1440,1024,390")).split(",").map(Number);
const shots = opt("shots", null);
const only = opt("pages", null);
const CHROME = process.env.CHROME || "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";

function defaultPages() {
  const pages = ["/"];
  for (const f of readdirSync(join(SITE, "content")).sort()) pages.push("/" + f.replace(/\.md$/, ""));
  pages.push("/404", "/patches");
  // Update pages only (their names start with the date); /patches/undocumented is listed itself.
  const ids = readdirSync(join(SITE, "patches")).filter((f) => /^\d{4}-.*\.html$/.test(f)).map((f) => f.slice(0, -5));
  pages.push("/patches/undocumented");
  if (flag("all-patches")) return pages.concat(ids.sort().map((id) => "/patches/" + id));
  // A sample by size: the largest pages, a middle one, the smallest, and the newest.
  const bySize = ids.map((id) => [statSync(join(SITE, "patches", id + ".html")).size, id]).sort((a, b) => a[0] - b[0]);
  const pick = new Set([bySize[0][1], bySize[Math.floor(bySize.length / 2)][1], bySize[bySize.length - 1][1],
    bySize[bySize.length - 2][1], ids.sort()[ids.length - 1]]);
  return pages.concat([...pick].map((id) => "/patches/" + id));
}

const TYPES = { ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".json": "application/json",
  ".webp": "image/webp", ".png": "image/png", ".jpg": "image/jpeg", ".ico": "image/x-icon", ".woff": "font/woff",
  ".xml": "application/xml", ".md": "text/markdown; charset=utf-8", ".txt": "text/plain; charset=utf-8" };

function serve() {
  const server = createServer((req, res) => {
    let p = decodeURIComponent(new URL(req.url, "http://x").pathname);
    if (p.endsWith("/")) p += "index.html";
    let file = join(SITE, p);
    if (!file.startsWith(SITE)) { res.writeHead(403).end(); return; }
    if (!extname(file) && existsSync(file + ".html")) file += ".html";
    let status = 200;
    if (!existsSync(file) || statSync(file).isDirectory()) { file = join(SITE, "404.html"); status = 404; }
    if (!existsSync(file)) { res.writeHead(404).end("not found"); return; }
    res.writeHead(status, { "Content-Type": TYPES[extname(file)] || "application/octet-stream", "Cache-Control": "no-store" });
    res.end(readFileSync(file));
  });
  return new Promise((ok) => server.listen(0, "127.0.0.1", () => ok(server)));
}

function launch() {
  const profile = mkdtempSync(join(tmpdir(), "sigil-probe-"));
  const child = spawn(CHROME, ["--headless=new", "--remote-debugging-port=0", "--user-data-dir=" + profile,
    "--no-first-run", "--no-default-browser-check", "--disable-gpu", "--hide-scrollbars", "--mute-audio", "about:blank"],
    { stdio: ["ignore", "ignore", "pipe"] });
  return new Promise((ok, fail) => {
    let buf = "";
    const timer = setTimeout(() => fail(new Error("Chrome did not start: " + buf)), 20000);
    child.stderr.on("data", (d) => {
      buf += d;
      const m = buf.match(/DevTools listening on (ws:\/\/\S+)/);
      if (m) { clearTimeout(timer); ok({ child, ws: m[1], profile }); }
    });
    child.on("exit", () => fail(new Error("Chrome exited: " + buf)));
  });
}

function connect(url) {
  const ws = new WebSocket(url);
  let id = 0;
  const waiting = new Map();
  const listeners = new Set();
  ws.onmessage = (e) => {
    const m = JSON.parse(e.data);
    if (m.id && waiting.has(m.id)) {
      const { ok, fail } = waiting.get(m.id);
      waiting.delete(m.id);
      m.error ? fail(new Error(m.error.message)) : ok(m.result);
    } else for (const l of listeners) l(m);
  };
  const send = (method, params = {}, sessionId) => new Promise((ok, fail) => {
    waiting.set(++id, { ok, fail });
    ws.send(JSON.stringify({ id, method, params, sessionId }));
  });
  const once = (method, sessionId, ms = 30000) => new Promise((ok, fail) => {
    const t = setTimeout(() => { listeners.delete(l); fail(new Error("timeout waiting for " + method)); }, ms);
    const l = (m) => {
      if (m.method === method && m.sessionId === sessionId) { clearTimeout(t); listeners.delete(l); ok(m.params); }
    };
    listeners.add(l);
  });
  return new Promise((ok) => { ws.onopen = () => ok({ send, once, close: () => ws.close() }); });
}

const PROBE = readFileSync(join(HERE, "layout-probe.js"), "utf8");
const slug = (p) => (p === "/" ? "home" : p.replace(/^\//, "").replace(/\//g, "_"));

async function run() {
  const server = opt("base", null) ? null : await serve();
  const base = opt("base", null) || "http://127.0.0.1:" + server.address().port;
  const skip = String(opt("skip", "")).split(",").filter(Boolean);
  const pages = (only ? only.split(",") : defaultPages()).filter((p) => !skip.includes(p));
  const chrome = await launch();
  const cdp = await connect(chrome.ws);
  let total = 0;
  const report = [];
  try {
    for (const width of widths) {
      const height = width <= 640 ? 844 : 900;
      const { targetId } = await cdp.send("Target.createTarget", { url: "about:blank" });
      const { sessionId } = await cdp.send("Target.attachToTarget", { targetId, flatten: true });
      const s = (m, p) => cdp.send(m, p, sessionId);
      await s("Page.enable");
      await s("Runtime.enable");
      await s("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: width <= 640 });
      if (width <= 640) await s("Emulation.setTouchEmulationEnabled", { enabled: true });
      if (flag("reduced-motion")) await s("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
      const evaluate = async (expression) => {
        const r = await s("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
        if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
        return r.result.value;
      };
      for (const page of pages) {
        const loaded = cdp.once("Page.loadEventFired", sessionId);
        await s("Page.navigate", { url: base + page });
        await loaded;
        // Let fonts settle, then pull every lazy image in so heights are final.
        await evaluate(`(async () => {
          document.querySelectorAll('img[loading="lazy"]').forEach((i) => { i.loading = "eager"; });
          await document.fonts.ready;
          await Promise.all([...document.images].map((i) => i.complete ? 0 : new Promise((ok) => { i.onload = i.onerror = ok; })));
          await new Promise((ok) => setTimeout(ok, 700));
        })()`);
        // --open: also look inside everything that starts closed (questions, months, heroes).
        if (flag("open")) await evaluate(`(document.querySelectorAll("details").forEach((d) => { d.open = true; }), new Promise((ok) => setTimeout(ok, 500)))`);
        await evaluate(PROBE);
        const found = await evaluate("layoutProbe()");
        const dims = await evaluate("({ h: document.documentElement.scrollHeight, w: document.documentElement.clientWidth })");
        total += found.length;
        report.push({ page, width, height: dims.h, found });
        const line = `${String(width).padStart(4)}  ${page.padEnd(44)} ${String(dims.h).padStart(6)} px  ${found.length ? found.length + " finding(s)" : "clean"}`;
        console.log(line);
        const grouped = new Map();
        for (const f of found) {
          const k = f.kind + "  " + f.where.replace(/#[\w-]+/g, "#*");
          if (!grouped.has(k)) grouped.set(k, { n: 0, first: f });
          grouped.get(k).n++;
        }
        for (const [, g] of grouped) console.log(`        ${g.first.kind.padEnd(9)} ${g.first.where}  ${g.first.detail}${g.n > 1 ? "  (x" + g.n + ")" : ""}`);
        if (shots) {
          const dir = join(shots, String(width));
          mkdirSync(dir, { recursive: true });
          const snap = async (name, y, h) => {
            const r = await s("Page.captureScreenshot", { format: "png", captureBeyondViewport: true,
              clip: { x: 0, y, width, height: h, scale: 1 } });
            writeFileSync(join(dir, `${slug(page)}-${name}.png`), Buffer.from(r.data, "base64"));
          };
          const scrollTo = (y) => evaluate(`(document.documentElement.style.scrollBehavior = "auto", window.scrollTo(0, ${y}), new Promise((ok) => setTimeout(ok, 120)))`);
          // Viewport shots are taken after a real scroll, so sticky chrome is where a reader sees it.
          const view = async (name, y) => {
            await scrollTo(y);
            const at = await evaluate("window.scrollY");
            const r = await s("Page.captureScreenshot", { format: "png", clip: { x: 0, y: at, width, height, scale: 1 }, captureBeyondViewport: true });
            writeFileSync(join(dir, `${slug(page)}-${name}.png`), Buffer.from(r.data, "base64"));
          };
          await view("top", 0);
          if (dims.h > height * 1.5) await view("mid", Math.max(0, Math.round(dims.h / 2 - height / 2)));
          if (dims.h > height) await view("bottom", dims.h - height);
          await scrollTo(0);
          if (!flag("no-full")) await snap("full", 0, Math.min(dims.h, 9000));
        }
      }
      await cdp.send("Target.closeTarget", { targetId });
    }
  } finally {
    cdp.close();
    chrome.child.kill();
    if (server) server.close();
    try { rmSync(chrome.profile, { recursive: true, force: true }); } catch { /* Chrome may still hold it */ }
  }
  if (opt("json", null)) writeFileSync(opt("json"), JSON.stringify(report, null, 1));
  console.log(total ? `\n${total} finding(s)` : "\nNo findings.");
  process.exit(total ? 1 : 0);
}

run().catch((e) => { console.error(e); process.exit(2); });
