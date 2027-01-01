// sigilmods.app/deadlock-config: the config builder. Plain script, no framework. Reads the site's
// own data files (site/data/configs/*.json); files the visitor picks are read in the browser and
// never sent anywhere. The whole build lives in the address's hash, so a link shares it.
//
// One builder in seven steps (Config, Performance, Crosshair, Binds, Settings, HUD, Files), one on
// screen, Back and Next under it, the result (FPS gain and Download) always beside it or docked
// under it. The gameinfo.gi is a pack (configs-pack.js): a base config and rows. This file holds
// the state, the share link, the files and the zip, the flow, the result, the "i" popover, and the
// Config, Performance, View and Files parts. Crosshair, Binds, Settings and HUD register from
// their own scripts. The controls are configs-ui.js; the styles config-builder.css.
(function () {
  "use strict";

  // Server mode moved to its own page. Old links to it (#server, #server~..., ?mode=server) go there.
  (function () {
    var tab = location.hash.replace(/^#/, "").split("~")[0];
    var q = location.search;
    if (tab === "server" || /[?&](mode|tab)=server(&|$)/.test(q) || /[?&]server(&|=|$)/.test(q)) location.replace("/server-hosting");
  })();

  var root = document.querySelector(".cb");
  if (!root || !window.SigilPatch || !window.SigilGuard || !window.SigilUI || !window.SigilPack) return;
  var P = window.SigilPatch;
  var G = window.SigilGuard;
  var X = window.SigilCrosshair;
  var SC = window.SigilShowcase;
  var Z = window.SigilZip;
  var SP = window.SigilPack;
  var U = window.SigilUI;
  var $ = U.$, $$ = U.$$, h = U.esc, clamp = U.clamp;

  var SITE = "https://sigilmods.app/deadlock-config";
  var STEPS = $$(".steps__b", root).map(function (a) { return { id: a.getAttribute("data-v"), label: $(".steps__l", a).textContent }; });
  var STEP_IDS = STEPS.map(function (s) { return s.id; });
  // Hashes older links use: Pack mode and its Tune step are the Config and Performance steps now.
  var ALIAS = { pack: "config", tune: "performance", "": "config" };
  var docked = window.matchMedia("(max-width: 1100px)");

  function has(o, k) { return Object.prototype.hasOwnProperty.call(o, k); }
  function plural(n, one, many) { return n + " " + (n === 1 ? one : many || one + "s"); }
  function pctText(x) { return (x < 0 ? "−" : "+") + Math.abs(x).toFixed(1) + "%"; }
  function intText(x) { return String(Math.round(x)); }
  function isTrue(v) { return /^(1|true)$/i.test(String(v == null ? "" : v).trim().replace(/^"|"$/g, "")); }
  function sameValue(a, b) {
    if (a == null || b == null) return false;
    var x = String(a).trim().replace(/^"|"$/g, "").toLowerCase(), y = String(b).trim().replace(/^"|"$/g, "").toLowerCase();
    var bool = { "true": "1", "false": "0" };
    x = bool[x] || x; y = bool[y] || y;
    return x === y || (x !== "" && y !== "" && !isNaN(Number(x)) && !isNaN(Number(y)) && Number(x) === Number(y));
  }
  var ARROW_OUT = '<svg class="arrow" viewBox="0 0 10 10" aria-hidden="true"><path d="M1.5 8.5 8.5 1.5M3 1.5h5.5V7"/></svg>';

  function b64encode(text) {
    var bytes = new TextEncoder().encode(text);
    var bin = "";
    for (var i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
    return btoa(bin).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
  }
  function b64decode(code) {
    var bin = atob(code.replace(/-/g, "+").replace(/_/g, "/"));
    var bytes = new Uint8Array(bin.length);
    for (var i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
    return new TextDecoder().decode(bytes);
  }

  function download(name, text, type) {
    var blob = new Blob([].concat(text), { type: type || "application/octet-stream" });
    var url = URL.createObjectURL(blob);
    var a = document.createElement("a");
    a.href = url;
    a.download = name;
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(function () { URL.revokeObjectURL(url); }, 60000);
  }

  function copy(text, button) {
    var done = function () {
      if (!button) return;
      var label = button.textContent;
      button.textContent = "Copied";
      setTimeout(function () { button.textContent = label; }, 1400);
    };
    if (navigator.clipboard && window.isSecureContext) navigator.clipboard.writeText(text).then(done, function () {});
    else {
      var ta = document.createElement("textarea");
      ta.value = text;
      document.body.appendChild(ta);
      ta.select();
      try { document.execCommand("copy"); done(); } catch (_) { /* nothing to do */ }
      ta.remove();
    }
  }

  var live = document.createElement("p");
  live.className = "vh";
  live.setAttribute("aria-live", "polite");
  root.appendChild(live);
  function say(text) { live.textContent = ""; setTimeout(function () { live.textContent = text; }, 30); }

  // ---------------------------------------------------------------- data

  var D = { perf: null, convars: {}, commands: {}, crosshairs: [], pack: null, complock: null };
  var PM = null;          // the pack model (SigilPack.model)
  var stockValues = {};
  // In-game captures the owner has put in site/img/config/ (build.py lists them on the page).
  var SHOTS = (root.getAttribute("data-captures") || "").split(" ").filter(Boolean);

  function fact(key) {
    var f = D.convars[key];
    if (!f) return null;
    return { d: f[0], min: f[1], max: f[2], help: f[3], flags: f[4] ? f[4].split(" ") : [], gi: f[5] };
  }
  function stockOf(key) {
    if (has(stockValues, key)) return stockValues[key];
    var f = fact(key);
    return f ? f.d : null;
  }

  // ---------------------------------------------------------------- state and the share link

  var S = {
    tab: "config",
    // The gameinfo.gi: a base config and the rows the visitor changed (SigilPack).
    pack: { base: null, rows: {} },
    // The config the files are written from (the pack's, by id), its switches and single edits
    // a link brought (older Advanced links). Kept so those links still write the same files.
    perf: { id: null, edits: {}, off: [], on: [], engine: true, video: 0 },
    xh: X ? X.normalize(X.DEFAULTS) : null,
    binds: [],
    set: {},
    launch: {},
    // The parts the visitor keeps as they are in their game: { step: true }. Nothing of them is written.
    keep: {}
  };
  var last = {};   // row -> the state it had before it was switched off

  function configById(id) {
    if (!D.perf) return null;
    for (var i = 0; i < D.perf.configs.length; i++) if (D.perf.configs[i].id === id) return D.perf.configs[i];
    return null;
  }

  var packRes = null;   // the last SigilPack.compose result

  // Puts the pack's config in place: composed again, its look worked out as for any config, and
  // listed with the configs so a link's edits are checked against it. Returns the compose result.
  function syncPack() {
    if (!PM) return null;
    if (!S.pack.base || !PM.configs[S.pack.base]) S.pack.base = PM.base.default;
    var res = SP.compose(PM, packNow());
    if (!res.pristine) {
      var values = {};
      res.config.convars.forEach(function (kv) { values[kv[0]] = kv[1]; });
      var q = quality(function (k) { return has(values, k) ? values[k] : null; });
      res.config.group = q.group;
      res.config.quality = { drawDistance: q.drawDistance, models: q.models, textures: q.textures, colour: q.colour, line: q.line };
      var list = D.perf.configs, at = -1;
      for (var i = 0; i < list.length; i++) if (list[i].id === SP.PACK_ID) at = i;
      if (at === -1) list.push(res.config); else list[at] = res.config;
    }
    packRes = res;
    var before = S.perf.id;
    S.perf.id = res.config.id;
    // Switches belong to a config's own file; the pack has none of its own.
    if (before && before !== S.perf.id) { S.perf.off = []; S.perf.on = []; }
    return res;
  }
  function currentConfig() { return configById(S.perf.id); }
  function usingPack() { return !!packRes && !packRes.pristine; }

  function shareState() {
    var o = {};
    var p = S.perf;
    var k = PM ? SP.encode(PM, S.pack) : {};
    var kept = PARTS.filter(function (x) { return S.keep[x]; });
    if (kept.length) k.o = kept;
    if (Object.keys(k).length) o.k = k;
    if (Object.keys(p.edits).length || p.off.length || p.on.length || !p.engine || p.video) {
      o.p = { i: p.id };
      if (Object.keys(p.edits).length) o.p.e = p.edits;
      if (p.off.length) o.p.f = p.off;
      if (p.on.length) o.p.n = p.on;
      if (!p.engine) o.p.g = 0;
      if (p.video) o.p.v = p.video;
    }
    if (X && S.xh) {
      var diff = {};
      X.FIELDS.forEach(function (f) { if (S.xh[f[0]] !== X.DEFAULTS[f[0]]) diff[f[0]] = S.xh[f[0]]; });
      if (Object.keys(diff).length) o.x = diff;
    }
    if (S.binds.length) o.b = S.binds;
    if (Object.keys(S.set).length) o.s = S.set;
    if (Object.keys(S.launch).length) o.l = S.launch;
    return o;
  }

  function shareLink(tab) {
    var o = shareState();
    var code = Object.keys(o).length ? "~" + b64encode(JSON.stringify(o)) : "";
    return SITE + "#" + (tab || S.tab) + code;
  }

  // A shared link is someone else's text. readHash only takes the tab and the raw build; applyLink
  // puts it in place once Valve's lists are loaded, through SigilGuard.cleanLink, and remembers what
  // it dropped so the notice can say so.
  var pendingLink = null;
  var lastCode = null;
  // gameinfo.gi edits the visitor made on this page. Every other edit came from a link and is
  // checked by SigilGuard each time a file is made (gameinfoOptions).
  var typed = Object.create(null);
  // Values a link suggests for the config's own settings: never written until the visitor applies one.
  var suggestions = [];
  var linkReport = null;   // { dropped: [text] } once a link was applied

  function tabOf(hash) {
    var t = hash.replace(/^#/, "").split("~")[0];
    if (has(ALIAS, t)) t = ALIAS[t];
    return STEP_IDS.indexOf(t) !== -1 ? t : null;
  }
  function readHash() {
    var hash = location.hash.replace(/^#/, "");
    var at = hash.indexOf("~");
    var tab = tabOf(hash);
    if (tab) S.tab = tab;
    if (at === -1) return false;
    var code = hash.slice(at + 1);
    if (code === lastCode) return false;
    lastCode = code;
    try {
      var o = JSON.parse(b64decode(code));
      if (!o || typeof o !== "object") throw new Error("not a build");
      pendingLink = o;
      return true;
    } catch (_) {
      say("That build link could not be read. Starting from the defaults.");
      return false;
    }
  }

  function applyLink() {
    if (!pendingLink || !D.perf || !PM) return;
    var o = pendingLink;
    pendingLink = null;
    S.keep = {};
    var dropped = [];
    var named = o.p && typeof o.p.i === "string" ? o.p.i : "";
    if (o.k) {
      var dk = SP.decode(PM, o.k);
      S.pack = dk.pack;
      if (Array.isArray(o.k.o)) o.k.o.forEach(function (x) { if (PARTS.indexOf(x) !== -1) S.keep[x] = true; });
      dropped = dropped.concat(dk.dropped);
    } else if (named && named !== SP.PACK_ID && PM.configs[named]) {
      // A link from before the pack (Advanced): that config's own file, without CompLock's rows,
      // so its switches, version and edits write what they wrote then.
      var rows = {};
      PM.rows.forEach(function (r) { if (r.kind === "complock" && SP.defaultState(PM, PM.configs[named], r) !== "0") rows[r.id] = "0"; });
      S.pack = { base: named, rows: rows };
    } else S.pack = { base: PM.base.default, rows: {} };
    S.perf = { id: null, edits: {}, off: [], on: [], engine: true, video: 0 };
    syncPack();
    var config = currentConfig();
    // The link's edits are checked against the config it was made on.
    var res = G.cleanLink(o, { convars: D.convars, commands: D.commands, tabs: STEP_IDS.concat(["pack", "tune", "performance"]), config: configById(named) || config });
    var st = res.state;
    typed = Object.create(null);
    suggestions = [];
    if (st.p) {
      S.perf.edits = st.p.e || {};
      S.perf.off = st.p.f || [];
      S.perf.on = st.p.n || [];
      S.perf.engine = st.p.g !== 0;
      S.perf.video = st.p.v || 0;
      suggestions = st.p.suggest || [];
    }
    if (X) S.xh = st.x ? X.clamp(X.normalize(Object.assign({}, X.DEFAULTS, st.x))) : X.normalize(X.DEFAULTS);
    S.binds = st.b || [];
    S.set = st.s || {};
    S.launch = st.l || {};
    // The field of view now lives in gameinfo.gi (Settings, View). One set in autoexec.cfg by an
    // older link moves there when the slider can show it; the game reads the same value either way.
    var fovRow = SP.rowById(PM, "fov");
    var fov = Number(S.set.citadel_camera_hero_fov);
    if (fovRow && fovRow.range && has(S.set, "citadel_camera_hero_fov") && fov >= fovRow.range.min && fov <= fovRow.range.max && !has(S.pack.rows, "fov")) {
      S.pack.rows.fov = fov === 90 ? "0" : SP.exactState(fovRow, fov);
      delete S.set.citadel_camera_hero_fov;
      syncPack();
    }
    dropped = dropped.concat(res.dropped);
    var keys = Object.keys(o).filter(function (k) { return k !== "k"; });
    // A link that only names pack choices sets nothing but the page's own data: no review needed.
    linkReport = keys.length || dropped.length ? { dropped: dropped } : null;
  }

  var writing = 0;
  function writeHash() {
    clearTimeout(writing);
    writing = setTimeout(function () {
      var link = shareLink();
      var hash = link.slice(link.indexOf("#"));
      var at = hash.indexOf("~");
      lastCode = at === -1 ? null : hash.slice(at + 1);
      if (location.hash !== hash) history.replaceState(history.state, "", hash);
    }, 150);
  }

  // ---------------------------------------------------------------- the gameinfo.gi config

  // The switches a gameinfo.gi is written with: every edit checked again here, as the file is made.
  function gameinfoOptions(config) {
    var o = optionsFor(config);
    var clean = G.cleanEdits(D.convars, D.commands, G.configValues(config), o.edits, typed);
    return { optIns: o.optIns, engine: o.engine, edits: clean.edits };
  }
  function optionsFor(config) {
    var on = config.optIns.filter(function (o) {
      if (S.perf.off.indexOf(o.key) !== -1) return false;
      if (S.perf.on.indexOf(o.key) !== -1) return true;
      return o.on;
    }).map(function (o) { return o.key; });
    return { optIns: on, engine: S.perf.engine, edits: S.perf.edits };
  }
  // exchange::effective: what the apply writes, in file order.
  function effective(config, options) {
    var out = [], seen = {};
    var push = function (k, v) {
      if (seen[k]) return;
      seen[k] = true;
      out.push([k, has(options.edits, k) ? options.edits[k] : v]);
    };
    config.convars.forEach(function (kv) { push(kv[0], kv[1]); });
    config.optIns.forEach(function (o) { if (options.optIns.indexOf(o.key) !== -1) push(o.key, o.value); });
    Object.keys(options.edits).sort().forEach(function (k) { push(k, options.edits[k]); });
    return out;
  }
  function giLines(c) {
    if (!c) return [];
    return effective(c, gameinfoOptions(c));
  }
  // quality::Quality::from_values, for the level a pack lands in.
  function quality(get) {
    var num = function (v) { if (v == null) return null; var n = Number(String(v).trim().replace(/^"|"$/g, "")); return isNaN(n) ? null : n; };
    var far = num(get("r_farz")), lod = num(get("sc_screen_size_lod_scale_override")), tex = num(get("r_texture_stream_max_resolution"));
    var colourText = get("mat_colorcorrection");
    var q = {
      drawDistance: far != null && far > 0 && far < 7000 ? "cut" : far != null && far > 0 ? "lowered" : "kept",
      models: lod != null && lod >= 0 && lod < 0.05 ? "cut" : lod != null && lod >= 0.05 ? "lowered" : "kept",
      textures: tex != null && tex < 4096 ? "lowered" : "kept",
      colour: colourText != null && /^(false|0)$/i.test(String(colourText).trim().replace(/^"|"$/g, "")) ? "cut" : "kept"
    };
    var axes = [q.drawDistance, q.models, q.textures, q.colour];
    var hard = axes.filter(function (c) { return c === "cut"; }).length;
    q.group = q.colour === "cut" || hard >= 2 ? "potato" : hard === 1 ? "maxfps" : axes.indexOf("lowered") !== -1 ? "balanced" : "light";
    var names = [["drawDistance", "draw distance"], ["models", "model detail"], ["textures", "textures"], ["colour", "colour"]];
    var parts = [];
    [["cut", "Cuts"], ["lowered", "Lowers"], ["kept", "Keeps"]].forEach(function (pair) {
      var list = names.filter(function (n) { return q[n[0]] === pair[0]; }).map(function (n) { return n[1]; });
      if (!list.length) return;
      parts.push(pair[1] + " " + (list.length === 1 ? list[0] : list.slice(0, -1).join(", ") + " and " + list[list.length - 1]) + ".");
    });
    q.line = parts.join(" ");
    return q;
  }
  // What the build's gameinfo.gi writes, key -> value.
  function configValues() {
    var out = Object.create(null);
    giLines(currentConfig()).forEach(function (kv) { out[kv[0]] = kv[1]; });
    return out;
  }

  // ---------------------------------------------------------------- autoexec.cfg and launch options

  var OUR_BEGIN = "// sigilmods.app begin";
  var OUR_END = "// sigilmods.app end";
  var autoexecFile = null;  // { name, text }
  var gameinfoFile = null;
  var videoFile = null;

  function xhChanged() {
    if (!X || S.keep.crosshair) return false;
    return X.FIELDS.some(function (f) { return S.xh[f[0]] !== X.DEFAULTS[f[0]]; });
  }
  // Settings and binds, checked again as they are written (SigilGuard.autoexecLines).
  function ourLines() {
    var set = {};
    Object.keys(S.set).forEach(function (k) { if (!S.keep[hudKeys().indexOf(k) !== -1 ? "hud" : "settings"]) set[k] = S.set[k]; });
    return G.autoexecLines(D.convars, D.commands, set, S.keep.binds ? [] : S.binds);
  }
  function creditLines() {
    var link = shareLink("config");
    var out = ["// Built at " + SITE];
    if (link.length <= 1500) out.push("// Edit this build: " + link);
    out.push("// Sigil applies it for you: https://sigilmods.app");
    return out;
  }
  function hasAutoexec() { return xhChanged() || ourLines().length > 0; }
  function autoexecText() {
    var base = autoexecFile ? autoexecFile.text.split("\r\n").join("\n") : "";
    // Our earlier block goes first, so a file built here twice holds one copy.
    var b = base.indexOf(OUR_BEGIN);
    if (b !== -1) {
      var e = base.indexOf(OUR_END, b);
      if (e !== -1) base = base.slice(0, b) + base.slice(e + OUR_END.length).replace(/^\n/, "");
    }
    var block = [OUR_BEGIN].concat(creditLines(), ourLines(), [OUR_END]).join("\n");
    var head = base.replace(/\s+$/, "");
    var text = (head ? head + "\n" : "") + block + "\n";
    if (xhChanged()) text = X.applyToAutoexec(text, S.xh);
    return text;
  }
  function autoexecLineList() { return ourLines().concat(xhChanged() ? X.commands(S.xh) : []); }
  function launchText() { return S.keep.settings ? "" : G.launchLine(S.launch); }

  // ---------------------------------------------------------------- the files and the zip

  function fmtBytes(n) { return n < 1048576 ? Math.max(1, Math.round(n / 1024)) + " KB" : (n / 1048576).toFixed(n < 10485760 ? 1 : 0) + " MB"; }
  function videoSet(c) { return c.video[Math.min(S.perf.video, c.video.length - 1)]; }

  function fileStatus(f) {
    var state = P.applied(f.text);
    if (state.kind === "foreign") return { ok: false, text: "Grimoire has a performance config in this file. Turn it off there first." };
    if (!P.looksLikeGameinfo(f.text)) return { ok: false, text: "This is not Deadlock's gameinfo.gi. Pick game/citadel/gameinfo.gi." };
    if (state.kind === "config") {
      var c = configById(state.id);
      return { ok: true, text: "Holds " + (c ? c.name : state.id) + " v" + state.version.replace(/^v/, "") + ". It is replaced.", applied: true };
    }
    return { ok: true, text: "" };
  }
  // Valve's current gameinfo.gi, read from the public game file tracker when a file is made:
  // { text, sha }. The site keeps no copy of it.
  var STOCK_URLS = ["https://raw.githubusercontent.com/SteamTracking/GameTracking-Deadlock/master/game/citadel/gameinfo.gi",
    "https://cdn.jsdelivr.net/gh/SteamTracking/GameTracking-Deadlock@master/game/citadel/gameinfo.gi"];
  var stockGet = null;
  function fetchBytes(url) {
    var stop = new AbortController();
    var timer = setTimeout(function () { stop.abort(); }, 10000);
    return fetch(url, { signal: stop.signal }).then(function (r) {
      if (!r.ok) throw new Error(url + " " + r.status);
      return r.arrayBuffer();
    }).finally(function () { clearTimeout(timer); });
  }
  function stockGameinfo() {
    if (stockGet) return stockGet;
    var from = function (i) {
      return fetchBytes(STOCK_URLS[i]).then(function (buf) {
        var text = new TextDecoder().decode(buf);
        if (buf.byteLength > 1024 * 1024 || !P.looksLikeGameinfo(text)) throw new Error("Not a gameinfo.gi");
        if (!window.crypto || !crypto.subtle) return { text: text, sha: "" };
        return crypto.subtle.digest("SHA-256", buf).then(function (d) {
          return { text: text, sha: Array.prototype.map.call(new Uint8Array(d), function (x) { return ("0" + x.toString(16)).slice(-2); }).join("") };
        });
      }).catch(function (err) { if (i + 1 < STOCK_URLS.length) return from(i + 1); throw err; });
    };
    stockGet = from(0).catch(function (err) {
      if (window.console) console.error(err);
      stockGet = null;
      throw new Error("Deadlock's gameinfo.gi did not load. Try again, or choose yours under Files.");
    });
    return stockGet;
  }
  // The whole gameinfo.gi of the build, on the visitor's own file or Valve's current one, with the
  // addons folder mounted: { text, sha }, sha for Valve's.
  function builtGameinfo(c) {
    var own = gameinfoFile && fileStatus(gameinfoFile).ok;
    return (own ? Promise.resolve({ text: gameinfoFile.text, sha: "" }) : stockGameinfo()).then(function (base) {
      return { text: P.mountAddons(P.applyText(base.text, c, gameinfoOptions(c)).text), sha: base.sha };
    });
  }
  function patchedVideo(c) {
    if (!videoFile || !c.video.length || !P.looksLikeVideo(videoFile.text)) return null;
    try { return P.applyVideo(videoFile.text, videoSet(c).settings).text; } catch (_) { return null; }
  }
  // The scripts that put the build into the game, kept in site/setup/.
  function setupList() {
    return sigilDownload().os === "linux" ? [["install.sh", "install.sh"], ["setup.py", "setup/setup.py"]]
      : [["Install.bat", "Install.bat"], ["Uninstall.bat", "Uninstall.bat"], ["setup.ps1", "setup/setup.ps1"]];
  }
  var setupGet = null;
  function setupFiles() {
    if (!setupGet) {
      setupGet = Promise.all(setupList().map(function (f) {
        return fetchBytes("/setup/" + f[0]).then(function (buf) {
          var text = new TextDecoder().decode(buf).replace(/\r\n/g, "\n");
          return { name: f[1], data: /\.(bat|ps1)$/.test(f[0]) ? text.replace(/\n/g, "\r\n") : text, run: /\.sh$/.test(f[0]) };
        });
      })).catch(function () { setupGet = null; throw new Error("The download did not load. Try again."); });
    }
    return setupGet;
  }

  function packMods() { return SP.summary(PM, packNow()).mods.filter(function (m) { return m.pak; }); }
  function modTitle(m) { return m.row.title + (m.label ? " (" + m.label + ")" : ""); }
  function modBytes(mods) { return mods.reduce(function (n, m) { return n + m.pak.size; }, 0); }
  function usesComplock() {
    var c = currentConfig();
    if (!c || !D.complock) return false;
    if (c.id === D.complock.config.id) return true;
    return usingPack() && packRes.sources.some(function (x) { return x.id === D.complock.config.id; });
  }
  function readme(c, mods, launch, held) {
    var link = shareLink("config");
    var sources = usingPack() ? (packRes || syncPack()).sources : [{ name: c.name, author: c.author, license: c.source.license, link: c.link }];
    var linux = sigilDownload().os === "linux";
    var out = ["Deadlock config from " + SITE, "",
      "Close Deadlock, extract this zip, " + (linux ? "run ./install.sh" : "double-click Install.bat"), "",
      mods.length && !held ? "It downloads " + plural(mods.length, "mod") + " (" + fmtBytes(modBytes(mods)) + ") from deadlockconfig.com and installs" : "It installs",
    ];
    if (giLines(c).length) out.push("- gameinfo.gi: " + plural(giLines(c).length, "setting"));
    if (!S.keep.performance && c.video.length) out.push("- video.txt: " + plural(videoSet(c).settings.length, "setting"));
    if (hasAutoexec()) out.push("- autoexec.cfg: " + plural(autoexecLineList().length, "line"));
    mods.forEach(function (m) { out.push("- " + modTitle(m)); });
    var yours = PARTS.filter(function (x) { return !partCount(x); });
    if (yours.length) out.push("", "It leaves your " + listOf(yours.map(function (x) { return PART_NAMES[x]; })) + " as " + (yours.length === 1 && !/s$/.test(PART_NAMES[yours[0]]) ? "it is" : "they are"));
    if (launch) out.push("", "Launch options (Steam, Deadlock, Properties)", launch);
    out.push("", (linux ? "./install.sh --uninstall" : "Uninstall.bat") + " takes it out again.");
    if (link.length <= 1500) out.push("", "After a Deadlock update, download it again:", link);
    out.push("", "Sources");
    sources.forEach(function (s) { out.push("- " + s.name + " by " + s.author + " (" + s.license + "): " + s.link); });
    if (mods.length) out.push("- Mods by " + D.complock.source.authors + ": " + D.complock.source.site);
    out.push("");
    return out.join("\r\n");
  }
  // CompLock's mods for the zip, read from its own site through this one (/complock in vercel.json)
  // when Download is pressed. Each is checked against CompLock's list. onBytes(n) hears every n
  // bytes. Resolves to [{ num, files: [{ name, suffix, size, sha256, data, crc }] }], in the
  // order of `mods`.
  var modGet = {};   // address -> the promise of its file, so a second download reads nothing twice
  function hex(buf) { return Array.prototype.map.call(new Uint8Array(buf), function (x) { return ("0" + x.toString(16)).slice(-2); }).join(""); }
  function readAll(stream, onChunk) {
    var reader = stream.getReader(), chunks = [], n = 0;
    var next = function () {
      return reader.read().then(function (r) {
        if (r.done) {
          var out = new Uint8Array(n), at = 0;
          chunks.forEach(function (x) { out.set(x, at); at += x.length; });
          return out;
        }
        chunks.push(r.value);
        n += r.value.length;
        if (onChunk) onChunk(r.value);
        return next();
      });
    };
    return next();
  }
  function fetchPart(part, title, onBytes) {
    var urls = [].concat(part.url), suffix = /^pak\d\d(_(?:dir|\d{3})\.vpk)$/.exec(part.name);
    if (!suffix || !urls.every(function (u) { return /^\/dl\/pack\/[A-Za-z0-9._-]+$/.test(u); })) return Promise.reject(new Error("CompLock's list has a file this page does not know: " + title));
    var key = urls.join(" ");
    if (modGet[key]) return modGet[key];
    modGet[key] = Promise.all(urls.map(function (u) {
      return fetch("/complock/dl/" + u.split("/").pop(), { credentials: "omit" }).then(function (r) {
        if (!r.ok) throw new Error(u + " " + r.status);
        return readAll(r.body, function (x) { onBytes(x.length); });
      });
    })).then(function (got) {
      var crc = 0, data = new Uint8Array(got.reduce(function (n, x) { return n + x.length; }, 0)), at = 0;
      got.forEach(function (x) { data.set(x, at); at += x.length; });
      return readAll(new Blob([data]).stream().pipeThrough(new DecompressionStream("deflate-raw")), function (x) { crc = Z.crc32(x, crc); }).then(function (raw) {
        return crypto.subtle.digest("SHA-256", raw).then(function (d) {
          if (raw.length !== part.size || hex(d) !== part.sha256) throw new Error(title + " did not download correctly.");
          return { suffix: suffix[1], size: part.size, sha256: part.sha256, data: data, crc: crc };
        });
      });
    }).catch(function (err) { delete modGet[key]; throw err; });
    return modGet[key];
  }
  function fetchMods(mods, onBytes) {
    if (!mods.length) return Promise.resolve([]);
    return fetch("/complock/list", { credentials: "omit" }).then(function (r) {
      if (!r.ok) throw new Error("CompLock's list " + r.status);
      return r.json();
    }).then(function (list) {
      return Promise.all(mods.map(function (m) {
        var f = list.files[m.pak.file], title = modTitle(m);
        if (!f) throw new Error("CompLock no longer has " + title);
        return Promise.all(f.parts.map(function (part) { return fetchPart(part, title, onBytes); })).then(function (parts) {
          return { num: f.num, files: parts.map(function (x) {
            return Object.assign({ name: "mods/" + title.replace(/[\\/:*?"<>|]/g, "") + (parts.length > 1 ? x.suffix : ".vpk") }, x);
          }) };
        });
      }));
    });
  }
  // The zip: the mods, the files for the game, the scripts that install them and what the scripts
  // need to know (setup/build.json). Where the mods do not load here, the scripts fetch them.
  function bundle(onBytes) {
    var c = currentConfig(), picked = packMods();
    var gets = fetchMods(picked, onBytes || function () {}).catch(function (err) { if (window.console) console.warn(err); return null; });
    // Performance kept: the installer adds the other lines to the player's own gameinfo.gi.
    var own = !!S.keep.performance;
    return Promise.all([own ? null : builtGameinfo(c), setupFiles(), gets]).then(function (got) {
      var mods = picked, launch = launchText(), held = got[2];
      var files = got[1].slice();
      (held || []).forEach(function (m) {
        m.files.forEach(function (f) { files.push({ name: f.name, data: f.data, packed: { size: f.size, crc: f.crc } }); });
      });
      if (!own) files.push({ name: "setup/files/gameinfo.gi", data: got[0].text });
      if (hasAutoexec()) files.push({ name: "setup/files/autoexec.cfg", data: autoexecText() });
      var video = !own && c.video.length ? patchedVideo(c) : null;
      if (video) files.push({ name: "setup/files/video.txt", data: video });
      files.push({ name: "setup/build.json", data: JSON.stringify({
        link: shareLink("config"),
        stock: own ? "" : got[0].sha,
        own: own,
        set: own ? giLines(c).map(function (kv) { return [kv[0], String(kv[1])]; }) : [],
        lines: giLines(c).length,
        mods: mods.map(function (m, i) {
          var o = { title: modTitle(m), pak: m.pak.file };
          if (held) {
            o.num = held[i].num;
            o.files = held[i].files.map(function (f) { return { file: f.name, suffix: f.suffix, size: f.size, sha256: f.sha256 }; });
          }
          return o;
        }),
        video: !own && c.video.length ? videoSet(c).settings.map(function (kv) { return [kv[0], String(kv[1])]; }) : [],
        wholeAutoexec: !!autoexecFile,
        launch: launch
      }, null, 1) + "\n" });
      if (usesComplock() && D.complock.source.licenseText) files.push({ name: "setup/LICENSE-CompLock.txt", data: D.complock.source.licenseText });
      files.push({ name: "README.txt", data: readme(c, mods, launch, !!held) });
      return { files: files, config: c };
    });
  }

  var dlTimer = 0;
  function downloadZip() {
    var btns = $$("[data-dl]", root);
    if (!Z || !PM || (btns[0] && /busy|load/.test(btns[0].getAttribute("data-s")))) return;
    var show = function (s, text) { btns.forEach(function (x) { x.setAttribute("data-s", s); $(".dlk__t", x).textContent = text; }); };
    clearTimeout(dlTimer);
    show("busy", "Packing");
    // The mods can be 100 MB: the key counts them in.
    var all = modBytes(packMods()), have = 0, drawn = 0;
    var onBytes = function (n) {
      have += n;
      var now = Date.now();
      if (all < 1048576 || now - drawn < 120) return;
      drawn = now;
      btns.forEach(function (x) { x.style.setProperty("--p", Math.min(1, have / all).toFixed(3)); });
      show("load", Math.min(have, all) >= 1048576 ? Math.round(Math.min(have, all) / 1048576) + " of " + fmtBytes(all) : "Packing");
    };
    // Long enough for the press to be seen.
    var seen = new Promise(function (go) { setTimeout(go, U.reduce.matches ? 60 : 800); });
    Promise.all([bundle(onBytes), seen]).then(function (got) {
      var b = got[0];
      download("deadlock-config-" + b.config.id + ".zip", Z.pieces(b.files), "application/zip");
      if (window.SigilCount) window.SigilCount(sigilDownload().os, "config-pack");
      say("Downloaded. Extract the zip and run " + setupName() + ".");
      show("done", "Downloaded");
      dlTimer = setTimeout(function () { show("", "Download"); }, 2200);
    }).catch(function (err) {
      if (window.console) console.error(err);
      say(err.message);
      show("bad", "Try again");
    });
  }
  // What the installer puts into the game, under Download.
  function addsText(mods, lines) {
    return "Adds " + (mods ? plural(mods, "mod") + " and " : "") + plural(lines, "setting");
  }
  function setupName() { return sigilDownload().os === "linux" ? "install.sh" : "Install.bat"; }

  // The app download the page already resolved for this system (site.js swaps it on Linux),
  // counted by site.js with position "config-handoff".
  function sigilDownload() {
    var a = document.querySelector("a[data-dl-main]");
    return {
      href: (a && a.getAttribute("href")) || "https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe",
      os: (a && a.getAttribute("data-os")) || "windows",
      name: (a && a.getAttribute("data-os-name")) || "Windows",
      kind: (a && a.getAttribute("data-os-kind")) || "installer, .exe"
    };
  }

  // ---------------------------------------------------------------- the rows of the pack

  // Where each of the model's rows lives.
  var PERF = [
    { label: "World", rows: ["drawdist", "models", "textures", "cl-lowdetailmap", "world"] },
    { label: "Lighting", rows: ["shadows", "lighting", "cl-brighterlighting", "colour", "post"] },
    { label: "Effects", rows: ["cl-particles", "particles", "gore", "tracers", "glow", "shake"] },
    { label: "Heroes", rows: ["cl-cloth", "cl-ragdolls", "animation", "hero"] },
    { label: "Engine", rows: ["cl-soundcap", "framecap"] }
  ];
  var VIEW_ROWS = ["fov", "aspect"], HUD_ROWS = ["cl-hud", "cl-hpbars", "cl-ticklines"];
  var STEP_ROWS = { performance: PERF.reduce(function (a, g) { return a.concat(g.rows); }, []), settings: VIEW_ROWS, hud: HUD_ROWS };
  // The before and after captures behind a row's "i" (captures.md): [off, on]. Rows a still
  // picture cannot show have none.
  var CAPTURE = {
    drawdist: ["a-stock", "a-drawdist"], textures: ["a-stock", "a-textures"], "cl-lowdetailmap": ["a-stock", "a-lowdetailmap"],
    world: ["a-stock", "a-world"], shadows: ["a-stock", "a-shadows"], lighting: ["a-stock", "a-lighting"],
    "cl-brighterlighting": ["a-stock", "a-brighterlighting"], colour: ["a-stock", "a-colour-post"], post: ["a-stock", "a-colour-post"],
    models: ["b-stock", "b-models"], hero: ["b-stock", "b-hero"], "cl-cloth": ["b-stock", "b-cloth"], glow: ["b-stock", "b-glow"],
    "cl-hpbars": ["b-stock", "b-hpbars"], "cl-ticklines": ["b-stock", "b-ticklines"], "cl-hud": ["b-stock", "b-hud"],
    "cl-particles": ["c-stock", "c-particles-pruning"], particles: ["c-stock", "c-particles-detail"], tracers: ["c-stock", "c-tracers"],
    gore: ["c-stock", "c-gore"]
  };
  function shot(name) {
    for (var i = 0; i < SHOTS.length; i++) if (SHOTS[i].replace(/\.\w+$/, "") === name) return "/img/config/" + SHOTS[i];
    return "";
  }

  var CARDS = [];   // [{ id, label }] from pack.json's chips
  function nameOf(cfg) {
    var c = CARDS.filter(function (x) { return x.id === cfg.id; })[0];
    return c ? c.label : cfg.name;
  }
  // The parts of a pack, each of which the visitor can keep as it is in their game.
  var PARTS = ["performance", "crosshair", "binds", "settings", "hud"];
  var PART_NAMES = { performance: "gameinfo.gi", crosshair: "crosshair", binds: "binds", settings: "settings", hud: "HUD" };
  function listOf(a) { return a.length < 2 ? a.join("") : a.slice(0, -1).join(", ") + " and " + a[a.length - 1]; }
  function partOfRow(id) { return STEP_ROWS.settings.indexOf(id) !== -1 ? "settings" : STEP_ROWS.hud.indexOf(id) !== -1 ? "hud" : "performance"; }
  function hudKeys() { return (modules.hud && modules.hud.keys) || []; }
  // The part a gameinfo.gi setting belongs to: its row's, the camera's or the HUD step's, else performance.
  function partOfKey(key) {
    var owner = PM.owners[key];
    if (owner) return partOfRow(owner);
    if (baseCfg().optIns.some(function (o) { return o.key === key && o.group === "camera"; })) return "settings";
    return hudKeys().indexOf(key) !== -1 ? "hud" : "performance";
  }
  // The pack as it is written: the visitor's rows without the parts they keep.
  function packNow() {
    if (!PARTS.some(function (x) { return S.keep[x]; })) return S.pack;
    var rows = Object.assign({}, S.pack.rows);
    PM.rows.forEach(function (r) { if (S.keep[partOfRow(r.id)]) rows[r.id] = "0"; });
    return { base: S.pack.base, rows: rows, skip: function (key) { return !!S.keep[partOfKey(key)]; } };
  }
  // How much of a part the pack holds; 0 where the visitor's own stays.
  function partCount(x) { return stepCounts()[x] || 0; }
  function setPart(x, on) {
    if (on) delete S.keep[x]; else S.keep[x] = true;
    syncPack();
    changed();
  }
  // A change inside a part that was kept puts the part back, with its rows as they were shown: off.
  function take(x) {
    if (!S.keep[x]) return;
    delete S.keep[x];
    if (x !== "performance") (STEP_ROWS[x] || []).forEach(function (id) {
      if (defOf(row(id)) === "0") delete S.pack.rows[id]; else S.pack.rows[id] = "0";
    });
  }
  function baseCfg() { return PM.configs[S.pack.base]; }
  function row(id) { return SP.rowById(PM, id); }
  function stateOf(r) { return S.keep[partOfRow(r.id)] ? "0" : SP.stateOf(PM, S.pack, r); }
  function defOf(r) { return SP.defaultState(PM, baseCfg(), r); }

  // The visitor switched a row, picked a level or moved its slider. Edits a link made on the
  // row's settings give way to the row.
  function setRow(id, state) {
    var r = row(id);
    if (!r) return;
    take(partOfRow(id));
    if (state !== "0" && SP.exact(r, state) === null) last[id] = state;
    if (state === defOf(r)) delete S.pack.rows[id];
    else S.pack.rows[id] = String(state);
    Object.keys(S.perf.edits).forEach(function (k) {
      if (PM.owners[k] === id) { delete S.perf.edits[k]; delete typed[k]; }
    });
    syncPack();
    changed();
  }
  // A new base: the community rows start again from it, CompLock's rows stay.
  function setBase(id) {
    if (!PM || !PM.configs[id] || (S.pack.base === id && !S.keep.performance)) return;
    delete S.keep.performance;
    var keep = {};
    Object.keys(S.pack.rows).forEach(function (k) {
      var r = row(k);
      if (r && r.kind === "complock") keep[k] = S.pack.rows[k];
    });
    S.pack = { base: id, rows: keep };
    S.perf = { id: null, edits: {}, off: [], on: [], engine: true, video: 0 };
    typed = Object.create(null);
    suggestions = [];
    last = {};
    syncPack();
    buildRowControls();
    Object.keys(modules).forEach(function (m) { if (modules[m].base) modules[m].base(); });
    changed();
    say(nameOf(baseCfg()) + " picked.");
  }
  // The state a row goes to when it is switched on.
  function onState(r) {
    var prev = last[r.id];
    if (prev && prev !== "0") {
      var probe = {};
      probe[r.id] = prev;
      if (SP.stateOf(PM, { base: S.pack.base, rows: probe }, r) === prev) return prev;
    }
    var d = defOf(r);
    if (d !== "0") return d;
    if (r.kind === "complock") {
      var c = r.choice.filter(function (x) { return x.isDefault; })[0] || r.choice[0];
      return c ? c.id : "1";
    }
    return r.variants[0].id;
  }
  // The named levels a row offers besides off: a CompLock row's choices, or a row's versions
  // where they are words. Numbers get a slider instead (SLIDERS).
  function options(r) {
    if (r.kind === "complock") {
      return r.choice.map(function (c) {
        var b = c.bench && /\d/.test(String(c.bench.avg)) ? c.bench.avg : "";
        return [c.id, c.label.split(" ")[0], b];
      });
    }
    if (r.variants.length < 2) return [];
    var o = [];
    if (defOf(r) === "base") o.push(["base", nameOf(baseCfg())]);
    r.variants.forEach(function (v) { o.push([v.id, v.label || "On"]); });
    return o;
  }
  // What a CompLock row adds inside a pack, as CompLock prints it.
  function gainOf(r, st) {
    if (r.kind !== "complock") return "";
    var c = r.choice.filter(function (x) { return x.id === st; })[0] || r.choice.filter(function (x) { return x.isDefault; })[0];
    var b = c && c.bench && r.cid !== "hud" ? c.bench : r.bench;
    var v = b ? (b.estAvg != null ? b.estAvg : b.avg) : "";
    return v && /\d/.test(String(v)) && !/^±/.test(v) ? v : "";
  }

  // The value a row's key has in a state: its exact value, the base's, or its version's.
  function keyValue(r, st) {
    var key = r.range.key;
    if (st === "0") return null;
    var n = SP.exact(r, st);
    if (n !== null) return n;
    var lines = st === "base" ? SP.baseLines(PM, baseCfg(), r) : ((r.variants.filter(function (x) { return x.id === st; })[0] || {}).lines || []);
    var kv = lines.filter(function (x) { return x[0] === key; })[0];
    return kv ? Number(kv[1]) : null;
  }
  // The rows whose versions are numbers: one slider each. `own` is what the config itself writes.
  var SLIDERS = {
    drawdist: function (r) {
      // The scale runs to 8000, or to the config's own far plane where that is further; one step
      // past its end is stock (the line is not written).
      var d = defOf(r), own = d === "0" ? null : keyValue(r, d);
      var top = Math.min(r.range.max, Math.max(8000, Math.ceil((own || 0) / 100) * 100)), stock = top + r.range.step;
      var cur = keyValue(r, stateOf(r));
      return {
        min: r.range.min, max: stock, step: r.range.step, value: cur == null ? stock : Math.min(cur, top),
        ends: [String(r.range.min), "Stock"],
        marks: own != null ? [{ v: own, label: nameOf(baseCfg()) }] : [],
        fmt: function (v) { return v > top ? "Stock" : String(v); },
        state: function (v) { return v > top ? "0" : own != null && v === own ? d : SP.exactState(r, v); }
      };
    },
    fov: function (r) {
      var d = defOf(r), own = d === "0" ? null : keyValue(r, d), cur = keyValue(r, stateOf(r));
      return {
        min: r.range.min, max: r.range.max, step: r.range.step, value: cur == null ? 90 : cur, ends: [String(r.range.min), String(r.range.max)],
        marks: [{ v: 90, label: "Stock" }].concat(own != null && own !== 90 ? [{ v: own, label: nameOf(baseCfg()) }] : []),
        fmt: function (v) { return String(v); },
        state: function (v) { return own != null && v === own ? d : v === 90 ? "0" : SP.exactState(r, v); }
      };
    },
    aspect: function (r) {
      var d = defOf(r), own = d === "0" ? null : keyValue(r, d), cur = keyValue(r, stateOf(r)), lo = r.range.min;
      return {
        min: lo, max: r.range.max, step: r.range.step, value: cur == null ? lo : cur, ends: ["Stock", r.range.max.toFixed(2)],
        marks: own != null ? [{ v: own, label: nameOf(baseCfg()) }] : [],
        fmt: function (v) { return v <= lo ? "Stock" : v.toFixed(2); },
        state: function (v) { return own != null && v === own ? d : v <= lo ? "0" : SP.exactState(r, v); }
      };
    },
    // A scale of sizes: the ones the configs ship, the config's own budget where it is none of them.
    textures: function (r) {
      var stops = r.variants.map(function (v) { return v.id; }).sort(function (a, b) { return Number(a) - Number(b); });
      if (defOf(r) === "base") stops.push("base");
      stops.push("0");
      var name = function (id) { return id === "0" ? "Stock" : id === "base" ? nameOf(baseCfg()) : id; };
      return {
        min: 0, max: stops.length - 1, step: 1, stops: true, value: Math.max(0, stops.indexOf(stateOf(r))),
        marks: stops.map(function (id, i) { return { v: i, label: name(id) }; }),
        fmt: function (i) { return name(stops[i]); },
        state: function (i) { return stops[i]; }
      };
    }
  };

  function infoBtn(what, label) {
    return '<button class="i" type="button" aria-label="About ' + h(label) + '" aria-haspopup="dialog" data-info="' + h(what) + '" data-probe-ok="target">i</button>';
  }
  // A row of the model: a slider where its versions are numbers, else the switch (and its named
  // levels). The whole row is the switch. Name, measured gain, control: the rest is behind "i".
  function rowHtml(id, stack) {
    var r = row(id);
    if (!r) return "";
    var txt = '<span class="rowx__txt"><span class="rowx__name">' + h(r.title) + "</span></span>" +
      (r.mod ? '<span class="tag rowx__mod">Mod</span>' : "");
    var info = infoBtn("row:" + id, r.title);
    if (SLIDERS[id]) {
      return '<div class="rowx rowx--wide rowx--sl' + (stack ? " rowx--stack" : "") + '" data-row="' + id + '">' + txt +
        '<div data-row-sl></div><span class="rowx__val" data-val></span>' + info + "</div>";
    }
    var opts = r.kind === "complock" ? r.choice.length : r.variants.length > 1;
    return '<div class="rowx' + (opts ? " rowx--wide rowx--opt" : "") + '" data-row="' + id + '">' +
      '<button class="rowx__hit" type="button" role="switch" aria-checked="false">' + txt +
        '<span class="gain" data-gain hidden></span><span class="sw" aria-hidden="true"></span></button>' +
      (opts ? '<div data-levels></div>' : "") + info + "</div>";
  }
  function group(label, inner, cls) {
    return '<section class="grp"><h3 class="grp__t">' + h(label) + '</h3><div class="rows' + (cls ? " " + cls : "") + '">' + inner + "</div></section>";
  }

  // Rows whose control depends on the base: level strips and sliders.
  var rowSliders = {};
  function buildRowControls() {
    $$("[data-levels]", root).forEach(function (slot) {
      var r = row(slot.parentNode.getAttribute("data-row"));
      var opts = options(r);
      var div = document.createElement("div");
      div.innerHTML = U.seg(opts, { cls: "sg--sm" + (r.kind === "complock" ? " sg--choice" : ""), label: r.choiceLabel || r.title, value: stateOf(r), attrs: " data-levels" });
      slot.replaceWith(div.firstChild);
    });
    $$("[data-row-sl]", root).forEach(function (el) {
      var host = el.parentNode, id = host.getAttribute("data-row"), r = row(id), def = SLIDERS[id](r);
      var val = $("[data-val]", host);
      def.label = r.title;
      def.onInput = function (v) {
        val.textContent = def.fmt(v);
        var st = def.state(v);
        if (st === stateOf(r)) return;
        take(partOfRow(id));
        // While the knob moves only the numbers follow; the row's controls are not rebuilt.
        if (st === defOf(r)) delete S.pack.rows[id]; else S.pack.rows[id] = st;
        syncPack();
        changed(true);
      };
      def.onDone = function () { setRow(id, stateOf(r)); };
      rowSliders[id] = new U.Slider(el, def);
      val.textContent = def.fmt(rowSliders[id].value);
    });
  }
  // A slider row whose state changed from elsewhere (a reset, a link): its knob follows.
  function syncSliders() {
    Object.keys(rowSliders).forEach(function (id) {
      var s = rowSliders[id], el = s.el;
      if (el.classList.contains("is-drag")) return;
      var def = SLIDERS[id](row(id));
      s.def.state = def.state;
      s.def.fmt = def.fmt;
      s.set(def.value, false);
      $("[data-val]", el.parentNode).textContent = def.fmt(s.value);
    });
  }

  // ---------------------------------------------------------------- the steps' content

  var Q = [["drawDistance", "Distance"], ["models", "Models"], ["textures", "Textures"], ["colour", "Colour"]];
  var TIER = { light: "Light", balanced: "Balanced", maxfps: "Max FPS", potato: "Potato" };
  var mounts = {};

  function buildConfig() {
    var others = D.perf.configs.filter(function (c) { return !c.pack && c.id !== D.complock.config.id && !CARDS.some(function (k) { return k.id === c.id; }); });
    mounts.config.innerHTML =
      '<div class="presets" role="radiogroup" aria-label="Config" data-presets><span class="presets__knob" aria-hidden="true"></span>' +
      CARDS.map(function (card) {
        var cfg = PM.configs[card.id], e = SP.gain(PM, { base: cfg.id, rows: {} }), q = cfg.quality || {};
        return '<div class="preset" role="radio" tabindex="-1" aria-checked="false" data-v="' + h(cfg.id) + '" aria-label="' + h(card.label + ": " + cfg.name) + '">' +
          '<span class="preset__name">' + h(card.label) + "</span>" +
          '<span class="preset__by">' + h(cfg.id === D.complock.config.id ? D.complock.source.authors : cfg.name) + "</span>" +
          '<span class="preset__fps"><span class="preset__v">' + pctText(e.avg * 100) + '</span><span class="preset__u">' + (e.est ? "est." : "avg") + "</span></span>" +
          '<span class="keeps">' + Q.map(function (k) {
            var w = q[k[0]] || "kept";
            return '<span class="keeps__row"><span>' + k[1] + '</span><b data-q="' + h(w) + '">' + h(w.charAt(0).toUpperCase() + w.slice(1)) + "</b></span>";
          }).join("") + "</span>" +
          infoBtn("preset:" + cfg.id, cfg.name) + "</div>";
      }).join("") + "</div>" +
      '<section class="grp"><h3 class="grp__t">More configs</h3><div class="picks" role="radiogroup" aria-label="More configs" data-picks><span class="presets__knob" aria-hidden="true"></span>' +
      others.map(function (c) {
        var e = SP.gain(PM, { base: c.id, rows: {} });
        return '<button class="pick" type="button" role="radio" aria-checked="false" tabindex="-1" data-v="' + h(c.id) + '"><span class="pick__name">' + h(c.name) + '</span><span class="pick__by" data-probe-ok="clipped">' + h(TIER[c.group] || "") + "</span>" +
          '<span class="pick__v">' + pctText(e.avg * 100) + "<small>" + (e.est ? "est." : "avg") + "</small></span></button>";
      }).join("") + "</div></section>" +
      (D.perf.linkOnly.length ? '<section class="grp"><h3 class="grp__t">On GameBanana</h3><div class="picks picks--links">' +
        D.perf.linkOnly.map(function (c) {
          return '<a class="pick" href="' + h(c.link) + '" target="_blank" rel="noopener"><span class="pick__name">' + h(c.name) + '</span><span class="pick__by">' + h(c.author) + "</span>" + ARROW_OUT + "</a>";
        }).join("") + "</div></section>" : "");
  }

  function buildPerformance() {
    mounts.performance.innerHTML = PERF.map(function (g) { return group(g.label, g.rows.map(function (id) { return rowHtml(id); }).join("")); }).join("");
    $('[data-acts="performance"]', root).innerHTML = '<button class="blk" type="button" data-reset="performance" disabled>Reset</button>';
  }

  // Settings: the view (field of view and stretch, pack rows), then the module's groups.
  function buildSettings() {
    var cap = shot("view-wide");
    mounts.settings.innerHTML =
      '<section class="grp"><h3 class="grp__t">View</h3><div class="view">' +
        '<div class="cap" data-cap><div class="cap__img' + (cap ? "" : " hatch") + '">' + (cap ? '<img src="' + h(cap) + '" alt="The widest view, field of view 120 and stretch 2.50" loading="lazy">' : "<span>Capture slot: widest view</span>") + "</div>" +
        '<div class="cap__frame" data-cap-frame><b>Stock</b></div></div>' +
        '<div class="view__side"><div class="view__read" aria-live="polite"><span class="view__deg" data-view-deg></span><span class="view__over" data-view-over></span><span class="view__cv" data-view-cv></span></div>' +
        VIEW_ROWS.map(function (id) { return rowHtml(id, true); }).join("") + "</div></div>" +
        '<div class="rows rows--1" data-mod-mount="camera"></div></section>' +
      '<div class="pane__body" data-mod-mount="settings"></div>';
    $('[data-acts="settings"]', root).innerHTML = '<button class="blk" type="button" data-reset="settings" disabled>Reset</button>';
  }

  function buildHud() {
    mounts.hud.innerHTML = group("HUD mods", HUD_ROWS.map(function (id) { return rowHtml(id); }).join("")) + '<div class="pane__body" data-mod-mount="hud"></div>';
    $('[data-acts="hud"]', root).innerHTML = '<button class="blk" type="button" data-reset="hud" disabled>Reset</button>';
  }

  // The view box. The width you see on a 16:9 screen is 2 * atan(tan(fov / 2) * aspect / (4 / 3))
  // (configs-showcase.js onScreen): the field of view counts a 4:3 screen and r_aspectratio
  // stretches the width. The capture is the widest view (120, 2.50); it is scaled so the current
  // view fills the slot, and the dashed frame is what stock shows inside it.
  var RAD = Math.PI / 180, WIDE = { fov: 120, aspect: 2.5 }, STOCK = { fov: 90, aspect: 16 / 9 };
  function viewNow() {
    var cv = configValues();
    var dflt = function (k) { var f = fact(k); return f ? f.d : k === "citadel_camera_hero_fov" ? "90" : ""; };
    var st = SC ? SC.buildFov(S.set, function (k) { return k in cv ? cv[k] : null; }, dflt, function () { return [null, null]; })
      : { fov: Number(cv.citadel_camera_hero_fov) || 90, key: "citadel_camera_hero_fov", from: "gameinfo" };
    var a = Number(cv.r_aspectratio);
    return { fov: st.fov, key: st.key, from: st.from, aspect: a > 1.78 ? a : STOCK.aspect, aspectSet: a > 1.78 };
  }
  function onScreen(fov, aspect) { return 2 * Math.atan(Math.tan(fov * RAD / 2) * aspect / (4 / 3)) / RAD; }
  function drawView() {
    var cap = $("[data-cap]", root);
    if (!cap) return;
    var v = viewNow(), fov = v.fov, a = v.aspect;
    var deg = Math.round(onScreen(fov, a)), over = deg - Math.round(onScreen(STOCK.fov, STOCK.aspect));
    $("[data-view-deg]", root).textContent = deg + "°";
    $("[data-view-over]", root).textContent = over === 0 ? "Stock" : (over > 0 ? "+" : "−") + Math.abs(over) + "° " + (over > 0 ? "over" : "under") + " stock";
    $("[data-view-cv]", root).innerHTML = (fov !== STOCK.fov || v.key !== "citadel_camera_hero_fov" ? "<span>" + h(v.key) + " " + h(fov) + "</span>" : "") +
      (v.aspectSet ? "<span>r_aspectratio " + h(a.toFixed(2)) + "</span>" : "");
    var t = Math.tan(fov * RAD / 2), frame = $("[data-cap-frame]", root);
    cap.style.setProperty("--sx", Math.max(1, (Math.tan(WIDE.fov * RAD / 2) * WIDE.aspect) / (t * a)).toFixed(4));
    cap.style.setProperty("--sy", Math.max(1, Math.tan(WIDE.fov * RAD / 2) / t).toFixed(4));
    var fw = (Math.tan(STOCK.fov * RAD / 2) * STOCK.aspect) / (t * a), fh = Math.tan(STOCK.fov * RAD / 2) / t;
    frame.style.setProperty("--fw", Math.min(1, fw).toFixed(4));
    frame.style.setProperty("--fh", Math.min(1, fh).toFixed(4));
    frame.setAttribute("data-off", fw > 0.995 && fh > 0.995 ? "1" : "0");
  }

  // Files: what is in the zip, where each goes, the visitor's own files.
  function fileWell(kind, file, label, accept) {
    var st = kind === "gi" && file ? fileStatus(file) : null;
    var bad = kind === "video" && file && !P.looksLikeVideo(file.text);
    var state = file ? (st && !st.ok) || bad ? "bad" : "1" : "0";
    return '<div class="well file" data-file="' + kind + '" data-has="' + state + '"><span class="file__pip" aria-hidden="true"></span>' +
      '<span class="file__name">' + h(file ? file.name : label) + "</span>" +
      '<input class="file__input" type="file" id="file-' + kind + '" accept="' + accept + ',text/plain" data-file-input="' + kind + '" tabindex="-1" aria-hidden="true" data-probe-ok="target">' +
      (file ? '<button class="blk" type="button" data-file-remove="' + kind + '">Remove</button>' : '<button class="blk" type="button" data-file-pick="' + kind + '" aria-label="Choose ' + h(label) + '">Choose</button>') + "</div>" +
      (st && st.text ? '<p class="file__status' + (st.ok ? "" : " is-bad") + '" role="status">' + h(st.text) + "</p>" : "") +
      (bad ? '<p class="file__status is-bad" role="status">This is not Deadlock\'s video.txt.</p>' : "");
  }
  function renderFiles() {
    if (!mounts.files || !PM) return;
    var c = currentConfig();
    var sum = SP.summary(PM, packNow()), own = !!S.keep.performance;
    var auto = autoexecLineList();
    var launch = launchText();
    var out = '<div class="rows rows--1">' +
      '<button class="rowx rowx--file" type="button" data-info="file:gi"><code>gameinfo.gi</code><span class="rowx__to">Deadlock/game/citadel</span><span class="rowx__val"><span data-n="lines">0</span><small>lines</small></span></button>' +
      (c && !own && c.video.length ? '<button class="rowx rowx--file" type="button" data-info="file:video"><code>video.txt</code><span class="rowx__to">Steam/userdata/&lt;id&gt;/1422450/local/cfg</span><span class="rowx__val">' + videoSet(c).settings.length + "<small>settings</small></span></button>" : "") +
      '<button class="rowx rowx--file" type="button" data-info="file:auto" data-zero="' + (auto.length ? 0 : 1) + '"><code>autoexec.cfg</code><span class="rowx__to">Deadlock/game/citadel/cfg</span><span class="rowx__val"><span data-n="auto">0</span><small>lines</small></span></button>' +
      (launch ? '<button class="rowx rowx--file" type="button" data-info="file:launch"><span class="rowx__name">Launch options</span><span class="rowx__to">' + h(launch) + '</span><span class="rowx__val">' + plural(launch.split(" ").filter(function (w) { return /^[-+]/.test(w); }).length, "option").replace(" ", "<small> ") + "</small></span></button>" : "") +
      '<button class="rowx rowx--file" type="button" data-info="file:mods" data-mods-row data-zero="' + (sum.mods.length ? 0 : 1) + '"><span class="rowx__name">Mods</span><span class="rowx__to">Deadlock/game/citadel/addons</span><span class="rowx__val"><span data-n="mods">0</span><small data-mods-size></small></span></button>' +
      "</div>" +
      (own ? "" : fileWell("gi", gameinfoFile, "Your gameinfo.gi", ".gi")) +
      (c && !own && c.video.length ? fileWell("video", videoFile, "Your video.txt", ".txt") : "") +
      (hasAutoexec() ? fileWell("auto", autoexecFile, "Your autoexec.cfg", ".cfg") : "");
    var d = sigilDownload();
    out += '<div class="pane__more"><a class="blk" href="' + h(d.href) + '" data-download="config-handoff" data-os="' + h(d.os) + '" aria-label="Download Sigil for ' + h(d.name) + " (" + h(d.kind) + ')">Get Sigil</a>' +
      '<button class="blk" type="button" data-copy="share">Copy link</button></div>';
    mounts.files.innerHTML = out;
    nums.lines = $$('[data-n="lines"]', root).map(function (el) { return new U.Num(el, intText); });
    nums.auto = $$('[data-n="auto"]', root).map(function (el) { return new U.Num(el, intText); });
    nums.mods = $$('[data-n="mods"]', root).map(function (el) { return new U.Num(el, intText); });
  }

  function readFile(kind, file) {
    if (!file) return;
    if (file.size > 4 * 1024 * 1024) { say("That file is too large to be a Deadlock settings file."); return; }
    var reader = new FileReader();
    reader.onload = function () {
      var text = String(reader.result).replace(/^﻿/, "");
      var entry = { name: file.name, text: text };
      if (kind === "gi") gameinfoFile = entry;
      else if (kind === "video") videoFile = entry;
      else autoexecFile = entry;
      renderFiles();
      update();
      say(file.name + " read.");
    };
    reader.readAsText(file);
  }

  // ---------------------------------------------------------------- the result

  var nums = {};
  var MAX = 0;
  function buildResult() {
    var res = $("[data-res]", root);
    var dl = '<button class="dlk" type="button" data-dl><span class="dlk__bar" aria-hidden="true"></span><span class="dlk__t">Download</span></button>';
    res.innerHTML =
      '<div class="res__head">' +
        '<button class="res__peek" type="button" aria-expanded="false" aria-label="Show your pack" data-peek><span aria-hidden="true"></span></button>' +
        '<div class="fps" data-fps>' +
          '<div class="fps__top"><span class="fps__label" data-config-name></span><span class="tag" data-est>est.</span>' + infoBtn("fps", "the FPS gain") + "</div>" +
          '<div class="fps__nums"><div class="fps__n fps__n--avg"><span class="fps__v" data-n="avg">+0.0%</span><span class="fps__u">avg FPS</span></div>' +
          '<div class="fps__n fps__n--low"><span class="fps__v" data-n="low">+0.0%</span><span class="fps__u">1% low</span></div></div>' +
        "</div>" +
        '<div class="well well--dock">' + dl + "</div>" +
      "</div>" +
      '<div class="res__body">' +
        '<div class="meter" aria-hidden="true"><span class="meter__fill" data-meter></span></div>' +
        '<div class="get" role="group" aria-label="In the pack">' + PARTS.map(function (x) {
          var label = STEPS.filter(function (s) { return s.id === x; })[0].label;
          return '<button class="get__row part" type="button" role="switch" aria-checked="false" data-part="' + x + '"><span class="part__name">' + h(label) + '</span><span class="part__v" data-part-v></span><span class="sw" aria-hidden="true"></span></button>';
        }).join("") + "</div>" +
        '<div class="well well--rail">' + dl + "</div>" +
        '<ol class="get__how"><li><span>Extract the zip</span></li><li><span>Run <b>' + h(setupName()) + '</b><small data-adds></small></span></li></ol>' +
      "</div>";
    res.hidden = false;
    nums.avg = $$('[data-n="avg"]', res).map(function (el) { return new U.Num(el, pctText); });
    nums.low = $$('[data-n="low"]', res).map(function (el) { return new U.Num(el, pctText); });
  }
  function setNum(k, v) {
    (nums[k] || []).forEach(function (n) { n.set(v); });
  }
  var rail = null, scrim = null;
  function setDock(up) {
    if (!rail) return;
    rail.classList.toggle("is-up", up);
    // Open, the dock is a dialog over the page; shut, it is a bar.
    if (up) { rail.setAttribute("role", "dialog"); rail.setAttribute("aria-modal", "true"); }
    else { rail.removeAttribute("role"); rail.removeAttribute("aria-modal"); }
    var peek = $("[data-peek]", rail);
    if (peek) peek.setAttribute("aria-expanded", String(up));
    scrim.hidden = !up;
  }

  // ---------------------------------------------------------------- drawing the state

  function setCount(step) {
    var m = modules[step];
    return m && m.count ? m.count() : 0;
  }
  function stepCounts() {
    var out = {};
    Object.keys(STEP_ROWS).forEach(function (step) {
      out[step] = STEP_ROWS[step].filter(function (id) { var r = row(id); return r && stateOf(r) !== "0"; }).length;
    });
    ["crosshair", "binds", "settings", "hud"].forEach(function (step) { out[step] = S.keep[step] ? 0 : (out[step] || 0) + setCount(step); });
    return out;
  }
  function drawSteps() {
    var counts = stepCounts();
    STEPS.forEach(function (st) {
      var n = st.id === "config" ? 1 : counts[st.id] || 0;
      $('[data-step-count="' + st.id + '"]', root).textContent = st.id === "config" || st.id === "files" || !n ? "" : n;
      $('.steps__b[data-v="' + st.id + '"]', root).setAttribute("data-has", st.id === "files" ? "0" : n ? "1" : "0");
    });
  }

  // Something in the build changed: the rows, the result, the steps and the address follow.
  // `moving`: a slider is being dragged; its own row is not rebuilt.
  function update(moving) {
    if (!PM) return;
    var c = currentConfig();
    var now = packNow(), est = SP.gain(PM, now), sum = SP.summary(PM, now), counts = stepCounts();
    PARTS.forEach(function (x) {
      var el = $('[data-part="' + x + '"]', root), n = counts[x];
      el.setAttribute("aria-checked", String(!!n));
      $("[data-part-v]", el).textContent = n || "Yours";
      var pane = $('[data-pane="' + x + '"]', root);
      if (pane) pane.setAttribute("data-keep", S.keep[x] ? "1" : "0");
    });
    $$(".rowx[data-row]", root).forEach(function (el) {
      var r = row(el.getAttribute("data-row")), st = stateOf(r), on = st !== "0";
      el.setAttribute("data-on", on ? "1" : "0");
      var hit = $(".rowx__hit", el);
      if (hit) hit.setAttribute("aria-checked", String(on));
      var g = $("[data-gain]", el);
      if (g) { var v = gainOf(r, st); g.hidden = !v; g.textContent = v; }
      var seg = $("[data-levels]", el);
      if (seg) { U.check(seg, st); U.place(seg); }
    });
    if (!moving) syncSliders();
    var nLines = giLines(c).length, nAuto = autoexecLineList().length;
    setNum("lines", nLines);
    setNum("mods", sum.mods.length);
    setNum("auto", nAuto);
    [["lines", nLines], ["auto", nAuto]].forEach(function (x) {
      $$('[data-n="' + x[0] + '"] + small', root).forEach(function (el) { el.textContent = x[1] === 1 ? "line" : "lines"; });
    });
    $$("[data-adds]", root).forEach(function (el) { el.textContent = addsText(sum.mods.length, nLines + nAuto); });
    $$("[data-mods-size]", root).forEach(function (el) { el.textContent = fmtBytes(modBytes(packMods())); });
    $$("[data-mods-row]", root).forEach(function (el) { el.setAttribute("data-zero", sum.mods.length ? "0" : "1"); });
    $$("[data-auto-row]", root).forEach(function (el) { el.setAttribute("data-zero", autoexecLineList().length ? "0" : "1"); });
    $("[data-config-name]", root).textContent = S.keep.performance ? "Your config" : nameOf(baseCfg());
    $$("[data-dl]", root).forEach(function (b) { b.disabled = !(nLines + nAuto + sum.mods.length) && !launchText(); });
    if (!est.none) {
      setNum("avg", est.avg * 100);
      setNum("low", est.low * 100);
      $("[data-fps]", root).setAttribute("data-est", est.est ? "1" : "0");
      $("[data-meter]", root).style.setProperty("--p", (clamp(MAX ? est.avg / MAX : 0, 0, 1) * 100).toFixed(2) + "%");
    }
    var inStep = function (step) { return STEP_ROWS[step].some(function (id) { return has(S.pack.rows, id); }); };
    var reset = function (step, on) { var b = $('[data-reset="' + step + '"]', root); if (b) b.disabled = !on; };
    reset("performance", inStep("performance"));
    reset("settings", inStep("settings") || setCount("settings") > 0);
    reset("hud", inStep("hud") || setCount("hud") > 0);
    reset("crosshair", setCount("crosshair") > 0);
    reset("binds", setCount("binds") > 0);
    U.check($("[data-presets]", root), S.pack.base); U.place($("[data-presets]", root), ".presets__knob");
    U.check($("[data-picks]", root), S.pack.base); U.place($("[data-picks]", root), ".presets__knob");
    // The chosen card is the one Tab reaches.
    $$("[data-presets] > .preset, [data-picks] > .pick", root).forEach(function (el) { el.tabIndex = -1; });
    var chosen = $('[data-presets] > [data-v="' + S.pack.base + '"], [data-picks] > [data-v="' + S.pack.base + '"]', root) || $("[data-presets] > .preset", root);
    if (chosen) chosen.tabIndex = 0;
    drawSteps();
    drawView();
    renderNotice();
  }
  function changed(moving) {
    update(moving);
    if (!moving && S.tab === "files") renderFiles(), update(true);
    Object.keys(modules).forEach(function (id) { if (modules[id].changed) modules[id].changed(); });
    writeHash();
  }

  function resetStep(step) {
    delete S.keep[step];
    (STEP_ROWS[step] || []).forEach(function (id) { delete S.pack.rows[id]; delete last[id]; });
    if (modules[step] && modules[step].reset) modules[step].reset();
    syncPack();
    buildRowControls();
    changed();
  }

  // ---------------------------------------------------------------- the steps

  var reduceMotion = U.reduce;
  function goStep(id, o) {
    o = o || {};
    if (STEP_IDS.indexOf(id) === -1) id = "config";
    var from = S.tab;
    S.tab = id;
    var i = STEP_IDS.indexOf(id);
    U.check($("[data-steps]", root), id);
    U.place($("[data-steps]", root));
    $$(".steps__b", root).forEach(function (a) { a.tabIndex = a.getAttribute("data-v") === id ? 0 : -1; });
    $$(".pane", root).forEach(function (p) {
      var show = p.getAttribute("data-pane") === id;
      if (show && p.hidden) { p.hidden = false; p.classList.remove("is-in"); if (o.animate) { void p.offsetWidth; p.classList.add("is-in"); } }
      else if (!show) p.hidden = true;
    });
    root.setAttribute("data-step", id);
    var back = $("[data-back]", root), next = $("[data-next]", root);
    back.hidden = i === 0;
    // The last step has no Next: Download is where it always is, in the result.
    next.hidden = i === STEPS.length - 1;
    if (!next.hidden) $("[data-next-t]", root).textContent = "Next: " + STEPS[i + 1].label;
    closePop(true);
    if (id === "files") { renderFiles(); update(true); }
    if (modules[id] && modules[id].shown) modules[id].shown();
    U.placeAll(root);
    if (o.scroll) {
      var bar = $(".steps-bar", root).getBoundingClientRect();
      var title = $(".cb .display").getBoundingClientRect().bottom;
      if (bar.top < 70 || window.scrollY > 0) window.scrollTo({ top: Math.max(0, window.scrollY + title - 60), behavior: reduceMotion.matches ? "auto" : "smooth" });
    }
    if (o.focus) { var pane = $("#p-" + id, root); if (pane) pane.focus({ preventScroll: true }); }
    if (o.push && from !== id) {
      clearTimeout(writing);
      var link = shareLink();
      var hash = link.slice(link.indexOf("#"));
      var at = hash.indexOf("~");
      lastCode = at === -1 ? null : hash.slice(at + 1);
      history.pushState({ cb: 1 }, "", hash);
    } else writeHash();
  }

  // ---------------------------------------------------------------- the "i" popover

  var pop = $("[data-pop]");
  var popFor = null;
  function sourceLine(s, label) {
    return (s.link ? '<a href="' + h(s.link) + '" target="_blank" rel="noopener">' + h(label || s.name) + "</a>" : "<span>" + h(label || s.name) + "</span>") +
      "<span>" + h(s.author) + "</span><span>" + h(s.license) + "</span>";
  }
  function linesBlock(lines, open) {
    if (!lines.length) return { btn: "", pre: "" };
    return {
      btn: '<button class="blk" type="button" aria-expanded="' + !!open + '" data-lines>' + plural(lines.length, "line") + "</button>",
      pre: '<pre class="pop__lines"' + (open ? "" : " hidden") + ' tabindex="0">' + lines.map(function (l) { return h(typeof l === "string" ? l : l[0] + " " + l[1]); }).join("\n") + "</pre>"
    };
  }
  function capture(names) {
    var side = function (name, word, cls) {
      var src = shot(name);
      return '<div class="cmp__side' + cls + (src ? "" : " hatch") + '">' + (src ? '<img src="' + h(src) + '" alt="' + word + '" loading="lazy">' : "") + "<span>" + (src ? word : "Capture slot: " + word.toLowerCase()) + "</span></div>";
    };
    return '<div class="cmp" data-cmp>' + side(names[0], "Off", "") + side(names[1], "On", " cmp__side--on") +
      '<div class="cmp__bar" role="slider" tabindex="0" aria-label="Compare off and on" aria-valuemin="0" aria-valuemax="100" aria-valuenow="50"><i></i></div></div>';
  }
  function popHtml(what) {
    var at = what.indexOf(":"), kind = at === -1 ? what : what.slice(0, at), id = at === -1 ? "" : what.slice(at + 1);
    var c = currentConfig();
    if (kind === "fps") {
      var e = SP.gain(PM, packNow());
      return '<h3 class="pop__t">FPS gain</h3>' +
        '<p class="pop__p">' + (e.est
          ? "From CompLock's benchmarks, counted for the " + e.shared + " of its " + e.total + " settings this pack writes and for its measured rows that are on."
          : "Over the game with no mods, as CompLock measured it.") + "</p>" +
        '<div class="pop__meta"><a href="' + h(D.complock.bench.url) + '" target="_blank" rel="noopener">Benchmarks</a><span>' + h(D.complock.source.authors) + "</span></div>";
    }
    if (kind === "file") {
      if (id === "gi") {
        var res = packRes;
        var lb = linesBlock(giLines(c), true);
        var acts = gameinfoFile && fileStatus(gameinfoFile).ok
          ? '<button class="blk" type="button" data-get="gi">Patched file</button><button class="blk" type="button" data-get="gi-orig">Your original</button>' +
            (fileStatus(gameinfoFile).applied ? '<button class="blk" type="button" data-get="gi-stock">Without any config</button>' : "")
          : '<button class="blk" type="button" data-get="gi">Download</button>';
        return '<h3 class="pop__t">gameinfo.gi</h3>' + lb.pre +
          res.sources.map(function (s) { return '<div class="pop__meta">' + sourceLine(s) + "</div>"; }).join("") +
          '<div class="pop__meta">' + acts + "</div>";
      }
      if (id === "video") {
        var set = videoSet(c);
        return '<h3 class="pop__t">video.txt</h3>' +
          (c.video.length > 1 ? U.seg(c.video.map(function (v, i) { return [String(i), v.label]; }), { cls: "sg--sm", label: "Version", value: String(Math.min(S.perf.video, c.video.length - 1)), attrs: " data-video" }) : "") +
          linesBlock(set.settings, true).pre +
          '<div class="pop__meta">' + (videoFile && P.looksLikeVideo(videoFile.text) ? '<button class="blk" type="button" data-get="video">Patched file</button><button class="blk" type="button" data-get="video-orig">Your original</button>' : "<span>Set these in your video.txt, or choose it under Files.</span>") + "</div>";
      }
      if (id === "mods") {
        return '<h3 class="pop__t">Mods</h3><pre class="pop__lines" tabindex="0">' + packMods().map(function (m) { return h(modTitle(m)) + "  " + fmtBytes(m.pak.size); }).join("\n") + "</pre>" +
          '<div class="pop__meta"><a href="' + h(D.complock.source.site) + '" target="_blank" rel="noopener">CompLock</a><span>' + h(D.complock.source.authors) + "</span></div>";
      }
      if (id === "auto") {
        return '<h3 class="pop__t">autoexec.cfg</h3>' + linesBlock(autoexecLineList(), true).pre +
          '<div class="pop__meta"><button class="blk" type="button" data-get="auto">Download</button><button class="blk" type="button" data-get="auto-copy">Copy</button></div>';
      }
      if (id === "launch") {
        return '<h3 class="pop__t">Launch options</h3><pre class="pop__lines">' + h(launchText()) + "</pre>" +
          '<div class="pop__meta"><span>Steam, Deadlock, Properties, Launch Options</span><button class="blk" type="button" data-get="launch-copy">Copy</button></div>';
      }
    }
    if (kind === "preset") {
      var cfg = PM.configs[id], plb = linesBlock(SP.valuesOf(cfg));
      var when = SC && cfg.date ? SC.fmtDate(cfg.date) : "";
      var src = SP.compose(PM, { base: id, rows: {} }).base;
      return '<h3 class="pop__t">' + h(cfg.name) + "</h3>" +
        '<p class="pop__p">' + h(cfg.quality.line) + "</p>" +
        (cfg.basedOn ? '<p class="pop__p">Built on ' + h(cfg.basedOn.join(", ")) + ".</p>" : "") +
        '<div class="pop__meta">' + sourceLine({ name: src.name, author: src.author, license: src.source.license, link: src.link }, "Source") + (when ? "<span>" + h(when) + "</span>" : "") + plb.btn + "</div>" + plb.pre;
    }
    if (kind === "cvar") {
      var f = fact(id);
      var head = '<h3 class="pop__t"><code>' + h(id) + "</code></h3>";
      if (!f) return head;
      var facts = "Default " + (f.d === "" ? "empty" : f.d);
      if (f.min != null || f.max != null) facts += ", range " + (f.min == null ? "any" : f.min) + " to " + (f.max == null ? "any" : f.max);
      return head + (f.help ? '<p class="pop__p">' + h(f.help) + "</p>" : "") + '<div class="pop__meta"><span>' + h(facts) + "</span><span>Valve</span></div>";
    }
    var r = row(id);
    if (!r) return "";
    var st = stateOf(r), shown = st === "0" ? onState(r) : st, lines, srcHtml;
    if (r.kind === "complock") {
      var ch = r.choice.filter(function (x) { return x.id === shown; })[0];
      lines = r.lines.concat(ch ? ch.lines : []);
      srcHtml = '<a href="' + h(D.complock.source.site) + '" target="_blank" rel="noopener">CompLock</a><span>' + h(r.by || D.complock.source.authors) + "</span>";
    } else {
      var v = r.variants.filter(function (x) { return x.id === shown; })[0];
      var n = SP.exact(r, shown);
      lines = n !== null ? (packRes.rows.filter(function (u) { return u.row.id === r.id; })[0] || {}).lines || [] : v ? v.lines : SP.baseLines(PM, baseCfg(), r);
      var base = baseCfg();
      var s = v ? v.source : { name: base.name, author: base.author, license: base.source.license, link: base.link };
      srcHtml = s ? sourceLine(s) : "";
    }
    var l = linesBlock(lines);
    return '<h3 class="pop__t">' + h(r.title) + "</h3>" +
      '<p class="pop__p">' + h(r.text) + "</p>" +
      (r.note ? '<p class="pop__warn">' + h(r.note) + "</p>" : "") +
      (CAPTURE[id] ? capture(CAPTURE[id]) : "") +
      '<div class="pop__meta">' + srcHtml + l.btn + "</div>" + l.pre;
  }
  // Under the thing it describes, or over it where there is no room. It grows out of the button.
  function placePop(btn) {
    var anchor = btn.closest(".rowx, .preset, .get__row") || btn;
    var a = anchor.getBoundingClientRect(), b = btn.getBoundingClientRect();
    var w = pop.offsetWidth, ht = pop.offsetHeight, vw = document.documentElement.clientWidth, vh = window.innerHeight;
    var fixed = !!btn.closest(".res"), gap = 8, floor = fixed ? 8 : 68;
    var left = clamp(anchor.classList.contains("preset") || anchor.classList.contains("rowx--file") ? a.left : b.right - w, 12, Math.max(12, vw - w - 12));
    var below = a.bottom + gap, above = a.top - gap - ht;
    var room = vh - (docked.matches && !fixed ? 84 : 8);
    var up = below + ht > room && above >= floor;
    if (fixed && docked.matches) { up = true; above = Math.max(8, a.top - gap - ht); }
    pop.style.position = fixed ? "fixed" : "absolute";
    pop.style.left = Math.round(left + (fixed ? 0 : window.scrollX)) + "px";
    pop.style.top = Math.round((up ? above : below) + (fixed ? 0 : window.scrollY)) + "px";
    pop.style.transformOrigin = Math.round(clamp(b.left + b.width / 2 - left, 0, w)) + "px " + (up ? "100%" : "0%");
  }
  function openPop(btn, byKey) {
    if (popFor === btn) { closePop(); return; }
    closePop(true);
    var html = popHtml(btn.getAttribute("data-info"));
    if (!html) return;
    popFor = btn;
    pop.innerHTML = html;
    pop.classList.toggle("is-instant", !!byKey);   // opened from the keyboard: no wait
    U.placeAll(pop);
    placePop(btn);
    void pop.offsetWidth;
    pop.classList.add("is-open");
    btn.setAttribute("aria-expanded", "true");
    if (byKey) pop.focus({ preventScroll: true });
    if (pop.style.position !== "fixed" && pop.getBoundingClientRect().bottom > window.innerHeight - (docked.matches ? 84 : 8)) {
      pop.scrollIntoView({ block: "nearest", behavior: reduceMotion.matches ? "auto" : "smooth" });
    }
  }
  function closePop(silent) {
    if (!popFor) return;
    var btn = popFor;
    popFor = null;
    pop.classList.remove("is-open");
    btn.removeAttribute("aria-expanded");
    if (!silent && pop.contains(document.activeElement)) btn.focus({ preventScroll: true });
  }
  function popAction(what, btn) {
    var c = currentConfig();
    try {
      if (what === "gi") builtGameinfo(c).then(function (gi) { download("gameinfo.gi", gi.text); }).catch(function (err) { say(err.message); });
      else if (what === "gi-orig") download("gameinfo.gi.original", gameinfoFile.text);
      else if (what === "gi-stock") download("gameinfo.gi", P.removeText(gameinfoFile.text));
      else if (what === "video") download("video.txt", P.applyVideo(videoFile.text, videoSet(c).settings).text);
      else if (what === "video-orig") download("video.txt.original", videoFile.text);
      else if (what === "auto") download("autoexec.cfg", autoexecText());
      else if (what === "auto-copy") copy(autoexecText(), btn);
      else if (what === "launch-copy") copy(launchText(), btn);
    } catch (err) {
      say(err.message);
    }
  }

  // ---------------------------------------------------------------- a build from a shared link

  var noticeMount = null;
  var noticeOpen = false;
  // Every line the build writes, as the link set it. Someone else's text only reaches the page
  // escaped.
  function linkLines() {
    var lines = [];
    var c = currentConfig();
    if (c) lines.push("gameinfo.gi: " + c.name + (S.perf.engine ? "" : ", engine edits off"));
    Object.keys(S.perf.edits).sort().forEach(function (k) { lines.push("gameinfo.gi: " + k + ' "' + S.perf.edits[k] + '"'); });
    ourLines().forEach(function (l) { lines.push("autoexec.cfg: " + l); });
    if (xhChanged()) X.commands(S.xh).forEach(function (l) { lines.push("autoexec.cfg: " + l); });
    var launch = launchText();
    if (launch) lines.push("Launch options: " + launch);
    return lines;
  }
  function renderNotice() {
    if (!noticeMount) return;
    if (!linkReport && !suggestions.length) { noticeMount.innerHTML = ""; return; }
    var lines = linkLines();
    var dropped = linkReport ? linkReport.dropped : [];
    var bits = [plural(lines.length, "line")];
    if (dropped.length) bits.push(dropped.length + " left out");
    if (suggestions.length) bits.push(plural(suggestions.length, "suggested change"));
    var html = '<section class="notice" aria-label="Shared build"><div class="notice__head"><div><h2 class="notice__t">Shared build</h2><p class="notice__sum">' + h(bits.join(", ")) + "</p></div>" +
      '<div class="notice__acts"><button class="blk blk--sm" type="button" data-notice-review aria-expanded="' + noticeOpen + '">Review</button>' +
      '<button class="blk blk--sm" type="button" data-notice-close>Close</button></div></div>';
    if (suggestions.length) {
      html += "<ul>" + suggestions.map(function (sg, i) {
        return "<li><code>" + h(sg.key) + "</code><span>" + h(sg.configValue) + " to " + h(sg.value) + "</span>" +
          '<button class="blk blk--sm" type="button" data-suggest="' + i + '" aria-label="Apply ' + h(sg.value) + " for " + h(sg.key) + '">Apply</button></li>';
      }).join("") + "</ul>";
    }
    if (noticeOpen) {
      html += '<pre class="pop__lines" tabindex="0">' + h(lines.join("\n")) + "</pre>";
      if (dropped.length) html += '<pre class="pop__lines" tabindex="0" aria-label="Left out">' + h(dropped.slice(0, 40).map(function (t) { return "left out: " + (t.length > 120 ? t.slice(0, 120) + "..." : t); }).join("\n")) + "</pre>";
    }
    noticeMount.innerHTML = html + "</section>";
  }
  function applySuggestion(i) {
    var sg = suggestions[i];
    var c = currentConfig();
    if (!sg || !c) return;
    var on = Object.create(null);
    optionsFor(c).optIns.forEach(function (k) { on[k] = true; });
    var ok = G.suggestion(D.convars, D.commands, c, on, sg.key, sg.value);
    suggestions.splice(i, 1);
    if (!ok) { say(sg.key + " can no longer take that value."); changed(); return; }
    S.perf.edits[ok.key] = ok.value;
    typed[ok.key] = true;
    changed();
    say(ok.key + " set to " + ok.value + ".");
  }

  // ---------------------------------------------------------------- steps in their own files

  // Crosshair, Binds, Settings and HUD register here. A module: { render(mount), count(),
  // reset(), changed(), shown() }, all but render optional.
  var modules = {};
  var modulesReady = false;
  function mountModule(id) {
    var m = modules[id];
    if (!m) return;
    var mount = id === "crosshair" || id === "binds" ? mounts[id] : $('[data-mod-mount="' + id + '"]', root);
    if (mount) m.render(mount);
    if (m.renderCamera && $('[data-mod-mount="camera"]', root)) m.renderCamera($('[data-mod-mount="camera"]', root));
  }
  window.SigilBuilder = {
    register: function (id, mod) {
      modules[id] = mod;
      if (modulesReady) { mountModule(id); update(); }
    },
    S: S,
    D: D,
    fact: fact,
    h: h,
    $: $,
    $$: $$,
    say: say,
    copy: copy,
    download: download,
    plural: plural,
    changed: function () {
      if (S.keep[S.tab]) { take(S.tab); syncPack(); }
      changed();
    },
    configValues: configValues,
    configName: function () { return PM ? nameOf(baseCfg()) : ""; },
    launchText: launchText,
    autoexecLines: autoexecLineList,
    shot: shot,
    infoBtn: infoBtn,
    guard: G,
    acts: function (step) { return $('[data-acts="' + step + '"]', root); }
  };

  // ---------------------------------------------------------------- presses

  document.addEventListener("click", function (ev) {
    var t = ev.target, el;
    if (!t.closest) return;
    var byKey = ev.detail === 0;
    if ((el = t.closest("[data-info]")) && root.contains(el)) { ev.preventDefault(); ev.stopPropagation(); openPop(el, byKey); return; }
    if (pop.contains(t)) {
      if ((el = t.closest("[data-lines]"))) {
        var pre = $(".pop__lines", pop), open = pre.hidden;
        pre.hidden = !open;
        el.setAttribute("aria-expanded", String(open));
        if (open && pop.getBoundingClientRect().bottom > window.innerHeight - 8) pop.scrollIntoView({ block: "nearest", behavior: reduceMotion.matches ? "auto" : "smooth" });
      } else if ((el = t.closest("[data-get]"))) popAction(el.getAttribute("data-get"), el);
      else if ((el = t.closest("[data-video] > .sg__b"))) {
        S.perf.video = Number(el.getAttribute("data-v"));
        var btn = popFor;
        changed();
        if (btn) { popFor = null; openPop(btn, true); }
      }
      return;
    }
    if (!root.contains(t) && !t.closest("[data-scrim]")) { closePop(true); return; }
    closePop(true);

    if ((el = t.closest(".steps__b"))) { ev.preventDefault(); goStep(el.getAttribute("data-v"), { push: true, animate: !byKey }); return; }
    if (t.closest("[data-back]")) { goStep(STEP_IDS[Math.max(0, STEP_IDS.indexOf(S.tab) - 1)], { push: true, scroll: true, animate: true, focus: byKey }); return; }
    if (t.closest("[data-next]")) { goStep(STEP_IDS[Math.min(STEP_IDS.length - 1, STEP_IDS.indexOf(S.tab) + 1)], { push: true, scroll: true, animate: true, focus: byKey }); return; }
    if ((el = t.closest("[data-part]"))) {
      var part = el.getAttribute("data-part");
      if (partCount(part)) setPart(part, false);
      else {
        if (S.keep[part]) setPart(part, true);
        // Nothing picked in it yet: its step is where that happens.
        if (!partCount(part)) goStep(part, { scroll: true, push: true });
      }
      return;
    }
    if ((el = t.closest("[data-reset]"))) { resetStep(el.getAttribute("data-reset")); return; }
    if ((el = t.closest("[data-presets] > .preset, [data-picks] > .pick"))) { setBase(el.getAttribute("data-v")); return; }
    if ((el = t.closest("[data-levels] > .sg__b"))) { setRow(el.closest(".rowx").getAttribute("data-row"), el.getAttribute("data-v")); return; }
    if ((el = t.closest(".rowx[data-row] > .rowx__hit"))) {
      var r = row(el.parentNode.getAttribute("data-row"));
      setRow(r.id, stateOf(r) === "0" ? onState(r) : "0");
      return;
    }
    if ((el = t.closest("[data-file-pick]"))) { $("#file-" + el.getAttribute("data-file-pick"), root).click(); return; }
    if ((el = t.closest("[data-file-remove]"))) {
      var k = el.getAttribute("data-file-remove");
      if (k === "gi") gameinfoFile = null; else if (k === "video") videoFile = null; else autoexecFile = null;
      renderFiles();
      update();
      return;
    }
    if (t.closest("[data-reload]")) { location.reload(); return; }
    if ((el = t.closest("[data-copy='share']"))) { copy(shareLink(), el); return; }
    if (t.closest("[data-dl]")) { downloadZip(); return; }
    if ((el = t.closest("[data-suggest]"))) { applySuggestion(Number(el.getAttribute("data-suggest"))); return; }
    if (t.closest("[data-notice-review]")) { noticeOpen = !noticeOpen; renderNotice(); var rb = $("[data-notice-review]", root); if (rb) rb.focus({ preventScroll: true }); return; }
    if (t.closest("[data-notice-close]")) { linkReport = null; suggestions = []; renderNotice(); return; }
    if (t.closest("[data-peek]") || (docked.matches && t.closest("[data-fps]") && !t.closest(".i"))) { setDock(!rail.classList.contains("is-up")); return; }
    if (t.closest("[data-scrim]")) { setDock(false); return; }
  });
  root.addEventListener("change", function (ev) {
    var t = ev.target;
    if (t.matches("[data-file-input]")) readFile(t.getAttribute("data-file-input"), t.files && t.files[0]);
  });
  ["dragover", "dragenter"].forEach(function (type) {
    root.addEventListener(type, function (e) {
      var zone = e.target.closest && e.target.closest("[data-file]");
      if (!zone) return;
      e.preventDefault();
      zone.classList.add("is-over");
    });
  });
  root.addEventListener("dragleave", function (e) {
    var zone = e.target.closest && e.target.closest("[data-file]");
    if (zone) zone.classList.remove("is-over");
  });
  root.addEventListener("drop", function (e) {
    var zone = e.target.closest && e.target.closest("[data-file]");
    if (!zone) return;
    e.preventDefault();
    zone.classList.remove("is-over");
    readFile(zone.getAttribute("data-file"), e.dataTransfer.files && e.dataTransfer.files[0]);
  });

  // The before and after divider.
  function cmpSet(cmp, pct) {
    pct = clamp(pct, 0, 100);
    cmp.style.setProperty("--x", pct.toFixed(1) + "%");
    $(".cmp__bar", cmp).setAttribute("aria-valuenow", Math.round(pct));
  }
  document.addEventListener("pointerdown", function (ev) {
    var cmp = ev.target.closest && ev.target.closest("[data-cmp]");
    if (!cmp || ev.button) return;
    var move = function (e) { var r = cmp.getBoundingClientRect(); cmpSet(cmp, ((e.clientX - r.left) / r.width) * 100); };
    var stop = function () { document.removeEventListener("pointermove", move); document.removeEventListener("pointerup", stop); document.removeEventListener("pointercancel", stop); };
    document.addEventListener("pointermove", move); document.addEventListener("pointerup", stop); document.addEventListener("pointercancel", stop);
    move(ev);
    ev.preventDefault();
  });
  document.addEventListener("keydown", function (ev) {
    var bar = ev.target.closest && ev.target.closest(".cmp__bar");
    if (bar && (ev.key === "ArrowLeft" || ev.key === "ArrowRight")) {
      ev.preventDefault();
      cmpSet(bar.parentNode, Number(bar.getAttribute("aria-valuenow")) + (ev.key === "ArrowRight" ? 5 : -5));
      return;
    }
    if (ev.key === "Escape") {
      if (popFor) { closePop(); return; }
      if (rail && rail.classList.contains("is-up")) setDock(false);
      return;
    }
    var card = ev.target.closest && ev.target.closest(".preset");
    if (card && (ev.key === " " || ev.key === "Enter") && !ev.target.closest(".i")) { ev.preventDefault(); setBase(card.getAttribute("data-v")); }
  });
  // A popover that belongs to the result cannot follow the page, so scrolling puts it away.
  window.addEventListener("scroll", function () { if (popFor && popFor.closest(".res")) closePop(true); }, { passive: true });
  window.addEventListener("resize", function () {
    U.placeAll(root);
    if (popFor) closePop(true);
    if (!docked.matches) setDock(false);
  });
  if (document.fonts && document.fonts.ready) document.fonts.ready.then(function () { U.placeAll(root); });

  // ---------------------------------------------------------------- start

  function load(path) {
    return fetch(path, { credentials: "omit" }).then(function (r) {
      if (!r.ok) throw new Error(path + " " + r.status);
      return r.json();
    });
  }
  function failed() {
    root.classList.add("is-ready", "is-failed");
    mounts.config.innerHTML = '<div class="well file"><span class="file__name">The config data did not load.</span><button class="blk" type="button" data-reload>Reload</button></div>';
    say("The config data did not load. Reload the page to try again.");
  }

  function start() {
    readHash();
    history.replaceState({ cb: 1 }, "", location.href);
    root.classList.add("is-live");
    STEP_IDS.forEach(function (id) { mounts[id] = $('[data-mount="' + id + '"]', root); });
    noticeMount = $('[data-mount="notice"]', root);
    rail = $("[data-res]", root);
    scrim = $("[data-scrim]");
    $("[data-stepnav]", root).hidden = false;
    $$(".pane", root).forEach(function (p) { p.hidden = p.getAttribute("data-pane") !== S.tab; });
    Promise.all([
      load("/data/configs/perf.json"),
      load("/data/configs/pack.json"),
      load("/data/configs/complock.json"),
      X ? load("/data/configs/crosshairs.json").catch(function () { return { crosshairs: [] }; }) : Promise.resolve({ crosshairs: [] }),
      load("/data/configs/convars.json"),
      load("/data/configs/commands.json")
    ]).then(function (res) {
      D.perf = res[0];
      D.pack = res[1];
      D.complock = res[2];
      D.crosshairs = (res[3].crosshairs || []).slice(0, 24);
      D.convars = res[4].convars || {};
      D.commands = res[5].commands || {};
      if (!configById(D.complock.config.id)) D.perf.configs.push(D.complock.config);
      PM = SP.model(D.pack, D.complock, D.perf.configs);
      CARDS = D.pack.base.chips.map(function (c) { return { id: c[0], label: c[1] }; });
      MAX = SP.maxGain(PM);
      stockValues = D.perf.stockConvars || {};
      S.pack.base = PM.base.default;
      syncPack();
      if (pendingLink) applyLink();
      buildConfig();
      buildPerformance();
      buildSettings();
      buildHud();
      ["crosshair", "binds"].forEach(function (step) { $('[data-acts="' + step + '"]', root).innerHTML = '<button class="blk" type="button" data-reset="' + step + '" disabled>Reset</button>'; });
      buildResult();
      buildRowControls();
      modulesReady = true;
      Object.keys(modules).forEach(mountModule);
      renderFiles();
      goStep(S.tab);
      update();
      root.classList.add("is-ready");
    }).catch(function (err) {
      if (window.console) console.error(err);
      failed();
    });
    // Going back and forward through the steps (entries this page made) only changes the step.
    window.addEventListener("popstate", function (e) {
      if (!e.state || !e.state.cb) return;
      goStep(tabOf(location.hash) || "config");
    });
    // An address typed or pasted into this tab: a new build to load.
    window.addEventListener("hashchange", function () {
      if (history.state && history.state.cb) return;
      var tab = location.hash.replace(/^#/, "").split("~")[0];
      if (tab === "server") { location.replace("/server-hosting"); return; }
      history.replaceState({ cb: 1 }, "", location.href);
      if (readHash() && PM) {
        applyLink();
        buildRowControls();
        Object.keys(modules).forEach(mountModule);
        renderFiles();
      }
      goStep(S.tab);
      update();
    });
  }

  start();
})();
