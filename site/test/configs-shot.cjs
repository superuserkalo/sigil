// Screenshots of /deadlock-config and /server-hosting in headless Chrome, for a look by eye.
//   node site/test/configs-shot.cjs <out dir> [width] [hash or path] [script run before the shot] [name]
//   VIEW=1 takes the viewport only (an open popover or the dock stay as they are).
"use strict";
const path = require("path");
const { launch, serve } = require("./configs-layout.run.cjs");

(async () => {
  const out = process.argv[2] || ".";
  const width = Number(process.argv[3] || 1440);
  const where = process.argv[4] || "";
  const script = process.argv[5] || "";
  const server = await serve(path.join(__dirname, ".."));
  const browser = await launch();
  try {
    const p = await browser.page();
    await p.size(width, width < 700 ? 844 : 900, width < 700);
    const url = server.url + (where.startsWith("/") ? where : "/deadlock-config" + where);
    await p.goto(url);
    if (!where.startsWith("/server")) await p.until("document.querySelector('.cb.is-ready')");
    await p.wait(400);
    if (script) { await p.eval("(async () => { " + script + " })()"); await p.wait(500); }
    const name = width + "-" + (process.argv[6] || where.replace(/[^a-z0-9]+/gi, "-").replace(/^-|-$/g, "").slice(0, 40) || "default");
    await p.shot(path.join(out, name + ".png"), !process.env.VIEW);
    if (p.errors.length) console.log("page errors: " + p.errors.join(" | "));
    console.log(path.join(out, name + ".png"));
  } finally {
    browser.close();
    server.close();
  }
})().catch((e) => { console.error(e); process.exit(1); });
