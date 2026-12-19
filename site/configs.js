// sigilmods.app/deadlock-config: the config builder. Plain script, no framework. Reads the site's
// own data files (site/data/configs/*.json); files the visitor picks are read in the browser and
// never sent anywhere. The whole build lives in the address's hash, so a link shares it.
//
// Three modes. Pack (the default): one page of rows to switch, Your pack beside it with one
// download (configs-pack.js holds the model, configs-pack-view.js draws it). Advanced: a flow,
// one step on screen (Config, Tune, Crosshair, Binds, Settings, HUD, Files), Your build beside
// it, the files on the last step; a pack opens there as a config to fine-tune. Server: a mode of
// its own. Form controls are drawn by controls.js and the Controls block in configs.css.
(function () {
  "use strict";

  var root = document.querySelector(".cb");
  if (!root || !window.SigilPatch || !window.SigilGuard || !window.SigilControls) return;
  var P = window.SigilPatch;
  var G = window.SigilGuard;
  var X = window.SigilCrosshair;
  var C = window.SigilControls;
  var SC = window.SigilShowcase;
  var Z = window.SigilZip;
  var SP = window.SigilPack;

  var SITE = "https://sigilmods.app/deadlock-config";
  var GROUPS = [["light", "Light"], ["balanced", "Balanced"], ["maxfps", "Max FPS"], ["potato", "Potato"]];
  // The steps of the player flow, as the page lists them, and every address a link may name.
  var STEPS = Array.prototype.map.call(root.querySelectorAll(".cb-step"), function (a) { return a.getAttribute("data-step"); });
  var STEP_NAME = {};
  Array.prototype.forEach.call(root.querySelectorAll(".cb-step"), function (a) {
    STEP_NAME[a.getAttribute("data-step")] = a.querySelector(".cb-step__name").textContent;
  });
  var TABS = ["pack"].concat(STEPS, ["server"]);

  // ---------------------------------------------------------------- helpers

  function h(text) { return G.escapeHtml(text); }
  function $(sel, el) { return (el || document).querySelector(sel); }
  function $$(sel, el) { return Array.prototype.slice.call((el || document).querySelectorAll(sel)); }
  function has(o, k) { return Object.prototype.hasOwnProperty.call(o, k); }
  function plural(n, one, many) { return n + " " + (n === 1 ? one : many || one + "s"); }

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
    var blob = new Blob([text], { type: type || "application/octet-stream" });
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

  // Redraws part of the page and puts the focus back on the control that had it. Controls in a
  // redrawn part carry an id, so the same one can be found again.
  function redraw(fn) {
    var active = document.activeElement;
    var id = active && active !== document.body ? active.id : "";
    var caret = null;
    try { if (active && typeof active.selectionStart === "number") caret = active.selectionStart; } catch (_) { /* not a text field */ }
    fn();
    C.enhance(root);
    if (SC) SC.watch(root);
    if (!id) return;
    var again = document.getElementById(id);
    if (!again || again === document.activeElement) return;
    again.focus({ preventScroll: true });
    try { if (caret != null && again.setSelectionRange) again.setSelectionRange(caret, caret); } catch (_) { /* not a text field */ }
  }
  // After a `change`: the browser first finishes moving the focus (Tab, a click elsewhere), then
  // the part is redrawn around wherever the focus went.
  function soon(fn) { setTimeout(function () { redraw(fn); }, 0); }
  function domId(text) { return String(text).replace(/[^A-Za-z0-9_-]/g, "_"); }
  // Remembers a disclosure the visitor opened or closed. The click is the visitor's; a `toggle`
  // event also fires when a redraw writes an open one, and that must not count.
  function track(mount, attr, store) {
    mount.addEventListener("click", function (e) {
      var summary = e.target.closest("summary");
      var details = summary && summary.parentNode;
      if (!details || !details.hasAttribute(attr)) return;
      setTimeout(function () { store(details.getAttribute(attr), details.open); }, 0);
    });
  }

  // ---------------------------------------------------------------- data

  var D = { perf: null, convars: {}, commands: {}, crosshairs: [], showcase: null, pack: null, complock: null };
  // The Pack mode's model (SigilPack.model), once perf.json, pack.json and complock.json are in.
  var PM = null;

  // Media for a choice (configs-showcase.js), or "" when the manifest has none for it.
  function media(ids, o) {
    if (!SC || !D.showcase) return "";
    var entry = SC.lookup(D.showcase, ids);
    if (!entry) return "";
    return SC.mediaHtml(entry, Object.assign({ still: SC.reducedMotion() }, o || {}));
  }
  var stockValues = {};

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
  function sameNumber(a, b) {
    if (a == null || b == null) return false;
    var x = String(a).trim().replace(/^"|"$/g, "").toLowerCase(), y = String(b).trim().replace(/^"|"$/g, "").toLowerCase();
    if (x === y) return true;
    var bool = { "true": "1", "false": "0" };
    if (bool[x]) x = bool[x];
    if (bool[y]) y = bool[y];
    return x !== "" && y !== "" && !isNaN(Number(x)) && !isNaN(Number(y)) && Number(x) === Number(y);
  }

  // ---------------------------------------------------------------- state and the share link

  var S = {
    tab: "pack",
    // The pack: its base gameinfo.gi and the rows the visitor changed (SigilPack).
    pack: { base: null, rows: {} },
    perf: { id: null, edits: {}, off: [], on: [], engine: true, video: 0 },
    cmp: "",
    xh: X ? X.normalize(X.DEFAULTS) : null,
    binds: [],
    set: {},
    launch: {}
  };

  function configById(id) {
    if (!D.perf) return null;
    for (var i = 0; i < D.perf.configs.length; i++) if (D.perf.configs[i].id === id) return D.perf.configs[i];
    return null;
  }
  function linkOnlyById(id) {
    if (!D.perf) return null;
    for (var i = 0; i < D.perf.linkOnly.length; i++) if (D.perf.linkOnly[i].id === id) return D.perf.linkOnly[i];
    return null;
  }

  // ---------------------------------------------------------------- the pack

  var packRes = null;   // the last SigilPack.compose result

  // Puts the pack's config in place: composed again, its look worked out as for any config, and
  // listed with the configs so Advanced can open it. Returns the compose result.
  function syncPack() {
    if (!PM) return null;
    if (!S.pack.base || !PM.configs[S.pack.base]) S.pack.base = PM.base.default;
    var res = SP.compose(PM, S.pack);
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
    return res;
  }
  function packId() { var r = packRes || syncPack(); return r ? r.config.id : null; }
  // Whether the build's gameinfo.gi is the pack (Pack mode, or a pack opened in Advanced).
  function usingPack() { return !!PM && !!S.perf.id && S.perf.id === packId(); }
  function freshPerf(id) {
    S.perf = { id: id, edits: {}, off: [], on: [], engine: true, video: 0 };
    typed = Object.create(null);
    suggestions = [];
  }
  // Pack mode works on the pack: a config picked in Advanced gives way to it.
  function enterPack() {
    if (!PM) return;
    var id = syncPack().config.id;
    if (S.perf.id !== id) freshPerf(id);
  }

  // The visitor switched a row or picked a variant (configs-pack-view.js). Edits made in Advanced
  // on the row's settings give way to the row.
  function setPackRow(id, state) {
    var row = PM && SP.rowById(PM, id);
    if (!row) return;
    var was = usingPack() || S.tab === "pack";
    var before = packId();
    if (state === SP.defaultState(PM, PM.configs[S.pack.base], row)) delete S.pack.rows[id];
    else S.pack.rows[id] = String(state);
    Object.keys(S.perf.edits).forEach(function (k) {
      if (PM.owners[k] === id) { delete S.perf.edits[k]; delete typed[k]; }
    });
    var res = syncPack();
    if (was && S.perf.id !== res.config.id) {
      S.perf.id = res.config.id;
      // Switches belong to a config's own file; the pack has none of its own.
      if (res.config.id !== before) { S.perf.off = []; S.perf.on = []; }
    }
    changed();
  }

  // A new base gameinfo.gi: the community rows start again from it, CompLock's rows stay.
  function setPackBase(id) {
    if (!PM || !PM.configs[id] || S.pack.base === id) return;
    var keep = {};
    Object.keys(S.pack.rows).forEach(function (k) {
      var r = SP.rowById(PM, k);
      if (r && r.kind === "complock") keep[k] = S.pack.rows[k];
    });
    S.pack = { base: id, rows: keep };
    freshPerf(syncPack().config.id);
    changed();
  }

  function shareState() {
    var o = {};
    var p = S.perf;
    var custom = Object.keys(p.edits).length || p.off.length || p.on.length || !p.engine || p.video;
    if (usingPack()) {
      // The link names the pack's choices, never its lines: they come from the page's own data.
      var k = SP.encode(PM, S.pack);
      if (Object.keys(k).length || S.tab !== "pack") o.k = k;
      if (custom) {
        o.p = { i: p.id };
        if (Object.keys(p.edits).length) o.p.e = p.edits;
        if (p.off.length) o.p.f = p.off;
        if (p.on.length) o.p.n = p.on;
        if (!p.engine) o.p.g = 0;
        if (p.video) o.p.v = p.video;
      }
    } else if (p.id && (custom || !D.perf || p.id !== D.perf.defaultId)) {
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
  // it dropped so Your build can say so.
  var pendingLink = null;
  // gameinfo.gi edits the visitor typed on this page. Every other edit came from a link and is
  // checked by SigilGuard.checkEdit each time a file is made (gameinfoOptions).
  var typed = Object.create(null);
  // Values a link suggests for the config's own settings. Never written, copied or downloaded
  // until the visitor applies one; then it is one of their edits.
  var suggestions = [];
  var linkReport = null;   // { dropped: [text] } once a link was applied

  function readHash() {
    var hash = location.hash.replace(/^#/, "");
    var at = hash.indexOf("~");
    var tab = at === -1 ? hash : hash.slice(0, at);
    if (TABS.indexOf(tab) !== -1) S.tab = tab;
    if (at === -1) return false;
    var code = hash.slice(at + 1);
    if (code === lastCode) return false;
    lastCode = code;
    try {
      var o = JSON.parse(b64decode(code));
      if (!o || typeof o !== "object") throw new Error("not a build");
      pendingLink = o;
      // The config the link names can be shown before the lists arrive; it changes no file.
      if (o.p && typeof o.p.i === "string") S.perf.id = o.p.i;
      return true;
    } catch (_) {
      say("That build link could not be read. Starting from the defaults.");
      return false;
    }
  }
  var lastCode = null;
  var dataReady = false;

  function applyLink() {
    if (!pendingLink || !D.perf) return;
    var o = pendingLink;
    pendingLink = null;
    // The pack first: its config is what the link's gameinfo.gi edits are checked against.
    var packDropped = [];
    var withPack = !!(o.k && PM);
    if (withPack) {
      var dk = SP.decode(PM, o.k);
      S.pack = dk.pack;
      packDropped = dk.dropped;
      syncPack();
      if (!(o.p && typeof o.p.i === "string")) S.perf.id = packId();
    }
    var id = o.p && typeof o.p.i === "string" ? o.p.i : S.perf.id;
    var config = configById(id);
    var res = G.cleanLink(o, { convars: D.convars, commands: D.commands, tabs: TABS, config: config });
    var st = res.state;
    S.perf = { id: S.perf.id, edits: {}, off: [], on: [], engine: true, video: 0 };
    typed = Object.create(null);
    suggestions = [];
    if (st.p) {
      S.perf.id = configById(st.p.i) || linkOnlyById(st.p.i) ? st.p.i : D.perf.defaultId;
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
    var keys = Object.keys(o).filter(function (k) { return k !== "k"; });
    var dropped = packDropped.concat(res.dropped);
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

  // ---------------------------------------------------------------- the flow

  var playerStep = "performance"; // the step to come back to from Server mode

  function stepIndex(id) { return STEPS.indexOf(id); }
  function nextStep() {
    var i = stepIndex(S.tab);
    if (i === -1 || i >= STEPS.length - 1) return null;
    // A config that Sigil applies from GameBanana has nothing to tune here.
    if (STEPS[i] === "performance" && !currentConfig() && D.perf) return STEPS[i + 2] || null;
    return STEPS[i + 1];
  }
  function prevStep() {
    var i = stepIndex(S.tab);
    return i > 0 ? STEPS[i - 1] : null;
  }

  function hashNow() {
    var link = shareLink();
    return link.slice(link.indexOf("#"));
  }

  // o: { push: add a history entry, animate: a pointer started it, focus: move focus to the step }
  function showStep(id, o) {
    o = o || {};
    if (TABS.indexOf(id) === -1) id = "pack";
    var from = S.tab;
    S.tab = id;
    var server = id === "server";
    var pack = id === "pack";
    if (!server && !pack) playerStep = id;
    if (pack) enterPack();
    root.setAttribute("data-step", id);
    root.classList.toggle("is-server", server);
    root.classList.toggle("is-pack", pack);
    var buildTitle = $("#build-title", root);
    if (buildTitle) buildTitle.textContent = pack ? "Your pack" : "Your build";
    $$(".cb-step", root).forEach(function (a) {
      if (a.getAttribute("data-step") === id) a.setAttribute("aria-current", "step");
      else a.removeAttribute("aria-current");
    });
    $$(".cb-panel", root).forEach(function (p) { p.hidden = p.getAttribute("data-panel") !== id; });
    var rail = server ? "server" : id === "files" ? "files" : "build";
    $$("[data-rail]", root).forEach(function (el) { el.hidden = el.getAttribute("data-rail") !== rail; });
    closeSheet(false);
    renderMode();
    renderStepPick();
    renderNav();
    renderBar();
    if (pack) { renderPackView(); renderBuild(); }
    else if (id === "tune") renderTune();
    else if (id === "files") renderFiles();
    else if (id === "crosshair" && xhMount && X && D.perf) drawXh();
    // Their notes follow the config (the values its gameinfo.gi sets), which may have changed.
    else if ((id === "settings" || id === "hud") && modulesReady) mountModule(id);
    var panel = $("#p-" + id, root);
    if (o.animate && from !== id && panel) {
      // Comes in from the side it lies on; nothing waits for it, so it cannot hold up a click.
      var forward = TABS.indexOf(id) >= TABS.indexOf(from);
      panel.style.setProperty("--cb-from", (forward ? 8 : -8) + "px");
      panel.classList.add("is-entering");
      void panel.offsetWidth;
      panel.classList.remove("is-entering");
    }
    if (o.focus && panel) {
      var top = $(".cb-steps", root).getBoundingClientRect().top;
      if (top < 68 || top > window.innerHeight * 0.6) window.scrollTo({ top: window.scrollY + top - 76, behavior: "instant" });
      panel.focus({ preventScroll: true });
    }
    if (o.push && from !== id) {
      clearTimeout(writing);
      var hash = hashNow();
      var at = hash.indexOf("~");
      lastCode = at === -1 ? null : hash.slice(at + 1);
      history.pushState({ cb: 1 }, "", hash);
    } else writeHash();
  }

  function go(where, e) {
    var to = where === "next" ? nextStep() : where === "prev" ? prevStep() : where;
    if (!to) return;
    // A click made with the keyboard reports no pointer detail: that change is instant.
    showStep(to, { push: true, focus: true, animate: !e || e.detail !== 0 });
  }

  var modeMount = null, pickMount = null, navMount = null, barMount = null;

  function renderMode() {
    if (!modeMount) return;
    var value = S.tab === "server" ? "server" : S.tab === "pack" ? "pack" : "player";
    if (!modeMount.firstChild) {
      modeMount.innerHTML = C.html.seg([["pack", "Pack"], ["player", "Advanced"], ["server", "Server"]], { name: "cb-mode", value: value, label: "What to build", attrs: { "data-mode": true } });
    }
    $$("[data-mode]", modeMount).forEach(function (r) { r.checked = r.value === value; });
  }

  // On a narrow screen the stepper is one dropdown and a progress line.
  function renderStepPick() {
    if (!pickMount) return;
    var i = stepIndex(S.tab);
    if (i === -1) { pickMount.innerHTML = ""; return; }
    redraw(function () {
      pickMount.innerHTML = C.html.select(STEPS.map(function (s, n) { return [s, (n + 1) + ". " + STEP_NAME[s]]; }),
        { id: "cb-step-pick", value: S.tab, label: "Step " + (i + 1) + " of " + STEPS.length, attrs: { "data-step-pick": true } }) +
        '<span class="cb-progress" aria-hidden="true"><span style="width:' + (((i + 1) / STEPS.length) * 100).toFixed(2) + '%"></span></span>';
    });
  }

  function renderNav() {
    if (!navMount) return;
    var next = nextStep(), prev = prevStep();
    if (S.tab === "server" || S.tab === "pack") { navMount.innerHTML = ""; return; }
    var out = [];
    out.push(prev ? '<button type="button" class="cb-btn" id="nav-prev" data-go="prev">Back</button>' : "<span></span>");
    out.push('<span class="cb-nav__end">');
    if (next && next !== "files") out.push('<button type="button" class="linkbtn" id="nav-files" data-go="files">Skip to files</button>');
    if (next) out.push('<button type="button" class="btn btn--small" id="nav-next" data-go="next">' + (next === "files" ? "Get your files" : "Next: " + h(STEP_NAME[next])) + "</button>");
    out.push("</span>");
    redraw(function () { navMount.innerHTML = out.join(""); });
  }

  // ---------------------------------------------------------------- the bar and sheet (narrow screens)

  var sheetOpen = false;
  var scrim = null;

  function buildLine() {
    if (!D.perf) return "Loading";
    var parts = [];
    var c = currentConfig(), lo = c ? null : linkOnlyById(S.perf.id);
    if (c) parts.push(c.name); else if (lo) parts.push(lo.name);
    var a = autoexecParts();
    if (a.length) parts.push(a.join(", ").toLowerCase());
    return parts.join(", ");
  }

  function renderBar() {
    if (!barMount) return;
    var next = nextStep();
    if (S.tab === "pack") {
      if (!PV || !PM) { barMount.innerHTML = ""; return; }
      redraw(function () {
        barMount.innerHTML =
          '<button type="button" class="cb-bar__build" id="bar-build" data-sheet-open data-probe-ok="clipped" aria-haspopup="dialog" aria-expanded="' + sheetOpen + '">' +
          '<span class="cb-bar__label">Your pack</span><span class="cb-bar__sum">' + h(PV.barLine()) + "</span></button>" +
          '<button type="button" class="btn btn--small" id="bar-zip" data-zip>Download</button>';
      });
      return;
    }
    if (S.tab === "server" || S.tab === "files") { barMount.innerHTML = ""; return; }
    redraw(function () {
      barMount.innerHTML =
        '<button type="button" class="cb-bar__build" id="bar-build" data-sheet-open data-probe-ok="clipped" aria-haspopup="dialog" aria-expanded="' + sheetOpen + '">' +
        '<span class="cb-bar__label">Your build</span><span class="cb-bar__sum">' + h(buildLine()) + "</span></button>" +
        (next ? '<button type="button" class="btn btn--small" id="bar-next" data-go="next">' + (next === "files" ? "Get files" : "Next") + "</button>" : "");
    });
  }

  function sheetBox() { return $('[data-rail="build"]', root); }

  function openSheet() {
    var box = sheetBox();
    if (!box || sheetOpen) return;
    sheetOpen = true;
    if (!scrim) {
      scrim = document.createElement("div");
      scrim.className = "cb-scrim";
      scrim.addEventListener("click", function () { closeSheet(true); });
      root.appendChild(scrim);
    }
    box.setAttribute("role", "dialog");
    box.setAttribute("aria-modal", "true");
    void box.offsetWidth;
    root.classList.add("is-sheet");
    var opener = $("[data-sheet-open]", root);
    if (opener) opener.setAttribute("aria-expanded", "true");
    var first = $("[data-sheet-close]", box);
    if (first) first.focus({ preventScroll: true });
  }

  function closeSheet(focus) {
    if (!sheetOpen) return;
    sheetOpen = false;
    var box = sheetBox();
    root.classList.remove("is-sheet");
    if (box) { box.removeAttribute("role"); box.removeAttribute("aria-modal"); }
    var opener = $("[data-sheet-open]", root);
    if (opener) { opener.setAttribute("aria-expanded", "false"); if (focus) opener.focus({ preventScroll: true }); }
  }

  document.addEventListener("keydown", function (e) {
    if (!sheetOpen) return;
    if (e.key === "Escape") { e.preventDefault(); closeSheet(true); return; }
    if (e.key !== "Tab") return;
    // Focus stays inside the sheet while it is open.
    var items = $$("button, a[href], input, select, textarea", sheetBox()).filter(function (el) { return !el.disabled && el.offsetParent !== null; });
    if (!items.length) return;
    var first = items[0], last = items[items.length - 1];
    if (e.shiftKey && document.activeElement === first) { e.preventDefault(); last.focus(); }
    else if (!e.shiftKey && document.activeElement === last) { e.preventDefault(); first.focus(); }
  });

  // ---------------------------------------------------------------- the tooltip

  var tip = document.createElement("div");
  tip.className = "cb-tip";
  tip.id = "cb-tip";
  tip.setAttribute("role", "tooltip");
  tip.hidden = true;
  document.body.appendChild(tip);
  var tipFor = null;

  function tipText(key) {
    var f = fact(key);
    if (!f) return "<strong>" + h(key) + "</strong><span>Not in the game's current list of settings.</span>";
    var parts = ["<strong>" + h(key) + "</strong>"];
    parts.push("<span>" + (f.help ? h(f.help) : "Valve wrote no description for this setting.") + "</span>");
    var facts = "Default " + h(f.d === "" ? "empty" : f.d);
    if (f.min != null || f.max != null) facts += ". Range " + h(f.min == null ? "any" : f.min) + " to " + h(f.max == null ? "any" : f.max);
    parts.push("<span class=\"cb-tip__facts\">" + facts + ".</span>");
    if (!f.gi) parts.push("<span class=\"cb-tip__warn\">Valve's list says the game ignores this one in gameinfo.gi.</span>");
    else if (f.flags.indexOf("cheat") !== -1) parts.push("<span class=\"cb-tip__warn\">Cheat-protected: needs sv_cheats outside gameinfo.gi.</span>");
    parts.push("<span class=\"cb-tip__src\">Valve's description, from the game's data.</span>");
    return parts.join("");
  }

  function showTip(button) {
    var key = button.getAttribute("data-key");
    tipFor = button;
    tip.innerHTML = tipText(key);
    tip.hidden = false;
    var r = button.getBoundingClientRect();
    var w = Math.min(360, window.innerWidth - 24);
    tip.style.width = w + "px";
    var left = Math.max(12, Math.min(r.left, window.innerWidth - w - 12));
    var top = r.bottom + 6 + window.scrollY;
    tip.style.left = left + "px";
    tip.style.top = top + "px";
    button.setAttribute("aria-describedby", "cb-tip");
  }
  function hideTip() {
    if (tipFor) tipFor.removeAttribute("aria-describedby");
    tipFor = null;
    tip.hidden = true;
  }
  document.addEventListener("mouseover", function (e) {
    var b = e.target.closest && e.target.closest(".cb-key");
    if (b) showTip(b);
    else if (tipFor && !(e.target.closest && e.target.closest(".cb-tip"))) hideTip();
  });
  document.addEventListener("focusin", function (e) {
    var b = e.target.closest && e.target.closest(".cb-key");
    if (b) showTip(b); else hideTip();
  });
  document.addEventListener("keydown", function (e) { if (e.key === "Escape") hideTip(); });
  window.addEventListener("scroll", function () { if (tipFor && document.activeElement !== tipFor) hideTip(); }, { passive: true });

  // ---------------------------------------------------------------- performance: the model

  var AREAS = [
    ["shadows", "Shadows", /shadow|^csm_/i],
    ["network", "Network", /^net_|^rate$|interp|lagcomp|cmdrate|updaterate|^sv_|^cl_tick/i],
    ["camera", "Camera, HUD and visibility", /camera|fov|hud|glow|outline|crosshair|minimap|health|unit_status|player_model/i],
    ["lighting", "Lighting and fog", /light|ssao|ao_|bloom|tonemap|exposure|^fog|_fog|volumetric|hdr|ambient|indirect|sky|sun|gi_|probe|lpv|reflect|ssr|colorcorrection/i],
    ["particles", "Particles and effects", /particle|fx|effect|decal|rope|splash|impact|blood|ragdoll|phys|gib|wind|cloth|hair|water|tracer/i],
    ["textures", "Textures and materials", /texture|mip|^mat_|material|aniso/i],
    ["models", "Models and draw distance", /lod|farz|cull|fade|draw|model|detail|prop|grass|tree|foliage|screen_size|^sc_|distance/i]
  ];
  function areaOf(key) {
    for (var i = 0; i < AREAS.length; i++) if (AREAS[i][2].test(key)) return AREAS[i][0];
    return "other";
  }
  var AREA_LABEL = { other: "Everything else" };
  AREAS.forEach(function (a) { AREA_LABEL[a[0]] = a[1]; });

  function currentConfig() { return configById(S.perf.id); }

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

  // quality::Quality::from_values, for the group the build lands in after edits.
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
      var text = list.length === 1 ? list[0] : list.slice(0, -1).join(", ") + " and " + list[list.length - 1];
      parts.push(pair[1] + " " + text + ".");
    });
    q.line = parts.join(" ");
    return q;
  }

  function groupLabel(id) {
    for (var i = 0; i < GROUPS.length; i++) if (GROUPS[i][0] === id) return GROUPS[i][1];
    return id;
  }

  // The rows the table can show for a config: its convars, its switches and the visitor's edits.
  function rowsFor(config, options) {
    var rows = [], seen = {};
    var add = function (key, value, kind, extra) {
      if (seen[key]) return;
      seen[key] = true;
      rows.push(Object.assign({ key: key, value: value, kind: kind, area: areaOf(key) }, extra || {}));
    };
    config.convars.forEach(function (kv) { add(kv[0], kv[1], "convar"); });
    config.optIns.forEach(function (o) { add(o.key, o.value, "switch", { on: options.optIns.indexOf(o.key) !== -1, group: o.groupLabel }); });
    Object.keys(S.perf.edits).forEach(function (k) { add(k, null, "added"); });
    return rows;
  }

  // What the gameinfo.gi of this build holds: how many settings, how many are the visitor's, and
  // the level it lands in after their edits.
  function buildFacts(c) {
    var options = gameinfoOptions(c);
    var eff = effective(c, options);
    var values = {};
    eff.forEach(function (kv) { values[kv[0]] = kv[1]; });
    var q = quality(function (k) { return has(values, k) ? values[k] : null; });
    return { count: eff.length + (S.perf.engine ? c.sectionOps.length : 0), edits: Object.keys(S.perf.edits).length, q: q, eff: eff };
  }
  function defaultCount(c) {
    var on = c.optIns.filter(function (o) { return o.on; }).map(function (o) { return o.key; });
    return effective(c, { optIns: on, engine: true, edits: {} }).length + c.sectionOps.length;
  }
  function giLine(c) {
    var f = buildFacts(c);
    return c.name + ", " + plural(f.count, "setting") + (f.edits ? ", " + f.edits + " yours" : "");
  }

  // ---------------------------------------------------------------- step 1: config

  var perfMount = null;
  var moreOpen = null;      // "More configs", once the visitor opened or closed it
  var levelFilter = "all";
  var gameinfoFile = null;   // { name, text }
  var videoFile = null;      // { name, text }

  // One config per level is offered first. Sigil's catalog marks these as the safe picks: its
  // notes call Sqooky's "a safe first pick" and OptiLock FPS "OptiLock's recommended config";
  // Potato is the page's default config.
  var STARTERS = { light: "piggy", balanced: "optilock-fps", maxfps: "sqooky" };

  function starters() {
    return GROUPS.map(function (g) {
      var c = configById(g[0] === "potato" ? D.perf.defaultId : STARTERS[g[0]]);
      if (!c || c.group !== g[0]) c = D.perf.configs.filter(function (x) { return x.group === g[0]; })[0];
      return c;
    }).filter(Boolean);
  }

  function metaLine(c) {
    var parts = [];
    // A config without a stated version is known by its commit.
    if (/^[0-9a-f]{7,40}$/.test(c.version)) parts.push("commit " + c.version.slice(0, 7));
    else if (c.version) parts.push("v" + c.version.replace(/^v/, ""));
    var when = SC ? SC.fmtDate(c.date) : c.date;
    if (when) parts.push("updated " + when);
    return parts.join(", ");
  }

  // "Updated 1 Dec 2026": when the author last changed the config (its upstream commit).
  function freshHtml(c) {
    var when = SC ? SC.fmtDate(c.date) : "";
    return when ? '<span class="cb-cfg__fresh">Updated ' + h(when) + "</span>" : "";
  }

  function cardHtml(c, kind) {
    var on = S.perf.id === c.id;
    var level = groupLabel(c.group);
    var blurb = (D.perf.groups.filter(function (x) { return x.id === c.group; })[0] || {}).blurb || "";
    var body;
    if (kind === "level") {
      body = '<span class="cb-cfg__title">' + h(level) + "</span>" +
        '<span class="cb-cfg__line">' + h(blurb) + "</span>" +
        '<span class="cb-cfg__name">' + h(c.name) + ' <span class="cb-cfg__by">by ' + h(c.author) + "</span></span>" +
        '<span class="cb-cfg__meta"><span>' + h(plural(defaultCount(c), "setting")) + '</span><span class="cb-tag">' + h(c.source.license) + "</span>" + freshHtml(c) + "</span>";
    } else if (kind === "link") {
      body = '<span class="cb-cfg__title">' + h(c.name) + "</span>" +
        '<span class="cb-cfg__by">by ' + h(c.author) + "</span>" +
        '<span class="cb-cfg__line">' + h(c.note) + "</span>" +
        '<span class="cb-cfg__meta"><span>' + h(level) + '</span><span class="cb-tag">GameBanana</span></span>';
    } else {
      body = '<span class="cb-cfg__title">' + h(c.name) + (c.testing ? ' <span class="cb-tag">Testing</span>' : "") + "</span>" +
        '<span class="cb-cfg__by">by ' + h(c.author) + "</span>" +
        '<span class="cb-cfg__line">' + h(c.quality.line) + "</span>" +
        '<span class="cb-cfg__meta"><span>' + h(level) + "</span><span>" + h(plural(defaultCount(c), "setting")) + '</span><span class="cb-tag">' + h(c.source.license) + "</span>" + freshHtml(c) + "</span>";
    }
    var pic = media(["config:" + c.id], { tag: "span", cls: "cb-cfg__media" });
    return '<label class="ctl-card cb-cfg' + (pic ? " cb-cfg--media" : "") + '"><input type="radio" name="cb-config" id="cfg-' + h(domId(c.id)) + '" value="' + h(c.id) + '" data-pick' + (on ? " checked" : "") + ">" +
      '<span class="ctl-card__body">' + pic + body + '<span class="ctl-card__mark" aria-hidden="true"></span></span></label>';
  }

  // One line over the cards: the config its author changed last, linked to that file's history.
  function recentHtml() {
    if (!SC) return "";
    var c = SC.newest(D.perf.configs);
    if (!c) return "";
    var url = SC.historyUrl(c.link);
    var name = url ? '<a class="textlink" href="' + h(url) + '" rel="noopener">' + h(c.name) + "</a>" : h(c.name);
    return '<p class="cb-recent"><span class="cb-recent__k">Recently updated</span><span class="cb-recent__v">' + name +
      ' <span class="cb-recent__when">' + h(SC.fmtDate(c.date)) + "</span></span></p>";
  }

  function moreList() {
    var first = starters().map(function (c) { return c.id; });
    return D.perf.configs.filter(function (c) { return first.indexOf(c.id) === -1 && !c.pack; }).map(function (c) { return [c, "full"]; })
      .concat(D.perf.linkOnly.map(function (c) { return [c, "link"]; }));
  }

  function moreGridHtml() {
    var list = moreList().filter(function (x) { return levelFilter === "all" || x[0].group === levelFilter; });
    if (!list.length) return '<p class="cb-empty">No other config at this level.</p>';
    var order = GROUPS.map(function (g) { return g[0]; });
    list.sort(function (a, b) { return order.indexOf(a[0].group) - order.indexOf(b[0].group); });
    return list.map(function (x) { return cardHtml(x[0], x[1]); }).join("");
  }

  function detailHtml() {
    var c = currentConfig();
    var lo = c ? null : linkOnlyById(S.perf.id);
    if (lo) {
      return '<h3 class="cb-detail__name">' + h(lo.name) + "</h3>" +
        '<p class="cb-detail__note">' + h(lo.note) + " On GameBanana only: Sigil applies it.</p>" +
        '<p class="cb-detail__facts"><a class="linkbtn" href="' + h(lo.link) + '" rel="noopener">Open on GameBanana</a><a class="linkbtn" href="#get-sigil">Get Sigil</a></p>';
    }
    if (!c) return "";
    if (c.pack) {
      return '<h3 class="cb-detail__name">Your pack</h3>' +
        '<p class="cb-detail__note">' + h(c.note) + " " + h(c.quality.line) + "</p>" +
        '<p class="cb-detail__note">Values from ' + h(c.credit) + ". " + h(c.source.license) + ".</p>" +
        '<p class="cb-detail__facts"><button type="button" class="linkbtn" id="detail-pack" data-go="pack">Back to Pack</button></p>';
    }
    var facts = ['<span>' + h(metaLine(c)) + "</span>", '<a class="linkbtn" href="' + h(c.link) + '" rel="noopener">Source</a>'];
    if (c.source.license === "GPL-3.0") facts.push('<a class="linkbtn" href="https://www.gnu.org/licenses/gpl-3.0.html" rel="noopener">GPL-3.0</a>');
    else facts.push("<span>" + h(c.source.license) + "</span>");
    return '<h3 class="cb-detail__name">' + h(c.name) + "</h3>" +
      '<p class="cb-detail__note">' + h(c.note) + " " + h(c.quality.line) + "</p>" +
      (c.basedOn ? '<p class="cb-detail__note">Built on ' + h(c.basedOn.join(", ")) + ".</p>" : "") +
      '<p class="cb-detail__facts">' + facts.join("") + "</p>" +
      // Files step: fileStatus replaces a config Sigil wrote and refuses a Grimoire one.
      '<p class="cb-compat">One config per gameinfo.gi: this replaces one Sigil applied. Turn a Grimoire config off first.</p>';
  }

  function renderPerf() {
    if (!perfMount || !D.perf) return;
    var first = starters();
    var more = moreList();
    var inMore = more.some(function (x) { return x[0].id === S.perf.id; });
    var open = moreOpen == null ? inMore : moreOpen || inMore;
    var levels = [["all", "All"]].concat(GROUPS);
    redraw(function () {
      perfMount.innerHTML = recentHtml() +
        '<div class="cb-cfgs" role="radiogroup" aria-label="Config">' + first.map(function (c) { return cardHtml(c, "level"); }).join("") + "</div>" +
        '<details class="fold cb-fold cb-more-cfgs" data-more' + (open ? " open" : "") + '><summary><span class="cb-fold__label">More configs</span><span class="cb-fold__n">' + more.length + '</span><span class="qa__mark" aria-hidden="true"></span></summary>' +
        '<div class="cb-fold__body"><div class="cb-toolbar">' + C.html.seg(levels, { name: "cb-level", value: levelFilter, label: "Level", attrs: { "data-level": true } }) + "</div>" +
        '<div class="cb-cfgs" role="radiogroup" aria-label="More configs" data-more-grid>' + moreGridHtml() + "</div></div></details>" +
        '<div class="cb-detail" data-detail aria-live="polite">' + detailHtml() + "</div>";
    });
  }

  function pick(id) {
    if (S.perf.id === id) return;
    S.perf = { id: id, edits: S.perf.edits, off: [], on: [], engine: true, video: 0 };
    suggestions = [];
    editing = null;
    if (S.cmp === id) S.cmp = "";
    var detail = $("[data-detail]", perfMount);
    if (detail) detail.innerHTML = detailHtml();
    renderNav();
    changed();
    var c = configById(id) || linkOnlyById(id);
    if (c) say(c.name + " selected.");
  }

  function wirePerf() {
    track(perfMount, "data-more", function (_, open) { moreOpen = open; });
    perfMount.addEventListener("change", function (e) {
      var t = e.target;
      if (t.matches("[data-pick]")) pick(t.value);
      else if (t.matches("[data-level]")) {
        levelFilter = t.value;
        $("[data-more-grid]", perfMount).innerHTML = moreGridHtml();
      }
    });
  }

  // ---------------------------------------------------------------- step 2: tune

  var tuneMount = null;
  var openAreas = {};      // group -> open, once the visitor opened or closed it
  var editing = null;      // the setting whose row is open for editing

  // The settings shown first, with a name a player knows. Each is a convar these configs set.
  var KEYS = [
    ["r_farz", "Draw distance", "number"],
    ["sc_screen_size_lod_scale_override", "Model detail", "number"],
    ["r_texture_stream_max_resolution", "Texture cap", "number"],
    ["lb_enable_shadow_casting", "Shadows", "bool"],
    ["r_ssao", "Ambient occlusion", "bool"],
    ["r_particle_max_detail_level", "Particle detail", "number"],
    ["r_grass_quality", "Grass", "number"],
    ["cl_ragdoll_limit", "Ragdolls", "number"],
    ["mat_colorcorrection", "Colour correction", "bool"],
    ["fps_max", "Frame rate cap", "number"]
  ];

  function isTrue(v) { return /^(1|true)$/i.test(String(v == null ? "" : v).trim().replace(/^"|"$/g, "")); }

  function keysHtml(c) {
    var rows = rowsFor(c, optionsFor(c));
    var byKey = {};
    rows.forEach(function (r) { byKey[r.key] = r; });
    var out = ['<div class="cb-keyrow cb-keyrow--head" aria-hidden="true"><span>Setting</span><span>Stock</span><span>Config</span><span>Yours</span><span></span></div>'];
    KEYS.forEach(function (k) {
      var key = k[0], r = byKey[key];
      var configValue = r && r.kind !== "added" && !(r.kind === "switch" && !r.on) ? r.value : null;
      var mine = has(S.perf.edits, key) ? S.perf.edits[key] : null;
      var stock = stockOf(key);
      var value = mine != null ? mine : configValue;
      var id = "key-" + domId(key);
      var ctl;
      if (k[2] === "bool") {
        ctl = C.html.toggle("", { id: id, checked: isTrue(value != null ? value : stock), label: k[1], attrs: { "data-edit-bool": key } });
      } else {
        ctl = '<input type="text" inputmode="decimal" class="ctl-num" id="' + id + '" data-edit="' + h(key) + '" value="' + h(value == null ? "" : value) + '" aria-label="' + h(k[1]) + '" autocomplete="off" spellcheck="false">';
      }
      out.push('<div class="cb-keyrow' + (mine != null ? " is-mine" : "") + '">' +
        '<span class="cb-keyrow__name" data-ctl><span class="cb-keyrow__label">' + h(k[1]) + "</span>" +
        '<button type="button" class="cb-key" id="' + id + '-tip" data-key="' + h(key) + '" title="' + h(key) + '" data-probe-ok="target clipped"><span>' + h(key) + "</span></button></span>" +
        '<span class="cb-val" data-label="Stock">' + h(stock == null ? "" : stock) + "</span>" +
        '<span class="cb-val is-config" data-label="Config">' + h(configValue == null ? "" : configValue) + "</span>" +
        '<span class="cb-keyrow__ctl">' + ctl + "</span>" +
        '<span class="cb-keyrow__end">' + (mine != null ? '<button type="button" class="linkbtn" id="' + id + '-reset" data-undo="' + h(key) + '" aria-label="Reset ' + h(k[1]) + ' to the config">Reset</button>' : "") + "</span></div>");
    });
    return out.join("");
  }

  function optionsForOther(other) {
    return { optIns: other.optIns.filter(function (o) { return o.on; }).map(function (o) { return o.key; }), engine: true, edits: {} };
  }

  function editHtml(r, configValue) {
    var f = fact(r.key);
    var mine = has(S.perf.edits, r.key) ? S.perf.edits[r.key] : "";
    var id = "edit-" + domId(r.key);
    var lines = [];
    // The name links to its entry in the console command index.
    lines.push('<p class="cb-edit__key"><a href="/deadlock-console-commands?q=' + encodeURIComponent("^" + r.key + "$") + '" title="Look it up in the console command index">' + h(r.key) + "</a></p>");
    lines.push('<p class="cb-edit__help">' + h(f ? (f.help || "Valve wrote no description for this setting.") : "Not in Valve's public list of settings.") + "</p>");
    if (f) {
      var facts = "Default " + (f.d === "" ? "empty" : f.d);
      if (f.min != null || f.max != null) facts += ". Range " + (f.min == null ? "any" : f.min) + " to " + (f.max == null ? "any" : f.max);
      lines.push('<p class="cb-edit__facts">' + h(facts) + ".</p>");
      if (!f.gi) lines.push('<p class="cb-warn">Valve\'s list says the game ignores this one in gameinfo.gi.</p>');
      else if (f.flags.indexOf("cheat") !== -1) lines.push('<p class="cb-warn">Cheat-protected: needs sv_cheats outside gameinfo.gi.</p>');
    }
    lines.push('<div class="cb-edit__ctl"><label class="cb-label" for="' + id + '">Your value</label>' +
      '<input class="ctl-input cb-mono" id="' + id + '" data-edit="' + h(r.key) + '" value="' + h(mine) + '" placeholder="' + h(configValue || stockOf(r.key) || "") + '" autocomplete="off" spellcheck="false">' +
      (mine !== "" ? '<button type="button" class="linkbtn" id="' + id + '-reset" data-undo="' + h(r.key) + '">Reset</button>' : "") + "</div>");
    return '<div class="cb-edit">' + lines.join("") + "</div>";
  }

  function rowHtml(r, other, otherValues) {
    var stock = stockOf(r.key);
    var mine = has(S.perf.edits, r.key) ? S.perf.edits[r.key] : "";
    var configValue = r.kind === "added" || r.kind === "other" || r.kind === "valve" ? "" : r.value;
    var open = editing === r.key;
    var label = r.key + ". Stock " + (stock == null ? "unknown" : stock) + ". Config " + (configValue === "" ? "not set" : configValue) + (mine !== "" ? ". Yours " + mine : "") + ". Edit";
    return '<div class="cb-row' + (mine !== "" ? " is-mine" : "") + (open ? " is-open" : "") + '">' +
      '<button type="button" class="cb-row__btn" id="row-' + h(domId(r.key)) + '" data-row="' + h(r.key) + '" aria-expanded="' + open + '" aria-label="' + h(label) + '">' +
      '<span class="cb-row__key" title="' + h(r.key) + '">' + h(r.key) + "</span>" +
      '<span class="cb-val" data-label="Stock">' + h(stock == null ? "" : stock) + "</span>" +
      '<span class="cb-val is-config" data-label="Config">' + h(configValue) + "</span>" +
      (other ? '<span class="cb-val" data-label="' + h(other.name) + '">' + h(has(otherValues, r.key) ? otherValues[r.key] : "") + "</span>" : "") +
      '<span class="cb-val is-mine" data-label="Yours">' + h(mine) + "</span></button>" +
      (open ? editHtml(r, configValue) : "") + "</div>";
  }

  // A closed group holds no rows: they are written just before it opens (lazy holds how).
  var lazy = {};
  function groupHtml(id, label, count, body, open) {
    lazy[id] = body;
    return '<details class="fold cb-fold cb-area" data-area="' + h(id) + '"' + (open ? " open" : "") + '><summary id="area-' + h(id) + '"><span class="cb-fold__label">' + h(label) +
      '</span><span class="cb-fold__n">' + count + '</span><span class="qa__mark" aria-hidden="true"></span></summary><div class="cb-fold__body">' + (open ? body() : "") + "</div></details>";
  }

  function tableHtml(c) {
    var options = optionsFor(c);
    var other = S.cmp ? configById(S.cmp) : null;
    var otherValues = {};
    if (other) effective(other, optionsForOther(other)).forEach(function (kv) { otherValues[kv[0]] = kv[1]; });
    var rows = rowsFor(c, options);
    var known = {};
    rows.forEach(function (r) { known[r.key] = true; });
    if (other) Object.keys(otherValues).forEach(function (k) {
      if (!known[k]) { known[k] = true; rows.push({ key: k, value: null, kind: "other", area: areaOf(k) }); }
    });
    var filter = (S.filter || "").trim().toLowerCase();
    var show = S.show === "mine" ? "mine" : "config";
    var byArea = {};
    var switches = [];
    var shown = 0;
    rows.forEach(function (r) {
      var mine = has(S.perf.edits, r.key) ? S.perf.edits[r.key] : null;
      var value = mine != null ? mine : r.value;
      if (filter && r.key.toLowerCase().indexOf(filter) === -1) return;
      if (show === "mine" && mine == null) return;
      if (other && show !== "mine" && sameNumber(r.kind === "switch" && !r.on ? null : value, otherValues[r.key]) && !filter) return;
      shown++;
      if (r.kind === "switch") { switches.push(r); return; }
      (byArea[r.area] = byArea[r.area] || []).push(r);
    });
    // A search and "Yours" open every group they leave rows in; a comparison keeps them closed,
    // each with its count of differences.
    var narrowed = !!filter || show !== "config";
    var headHtml = function (cmp) {
      return '<div class="cb-row cb-row--head" aria-hidden="true"><span>Setting</span><span>Stock</span><span>Config</span>' +
        (cmp ? '<span title="' + h(cmp.name) + '">' + h(cmp.name) + "</span>" : "") + "<span>Yours</span></div>";
    };
    var head = headHtml(other);
    var out = [];
    var isOpen = function (id, list) {
      if (list.some(function (r) { return r.key === editing; })) return true;
      return narrowed ? true : !!openAreas[id];
    };
    if (switches.length) {
      // The author's optional lines: on or off as a whole line.
      out.push(groupHtml("optional", "Optional settings", switches.length, function () {
        return '<div class="cb-opts">' + switches.map(function (r) {
          return C.html.check(r.key + " " + r.value, { id: "opt-" + domId(r.key), checked: r.on, attrs: { "data-opt": r.key } },
            ' <span class="cb-tag">' + h(r.group) + "</span>");
        }).join("") + "</div>";
      }, isOpen("optional", switches)));
    }
    AREAS.map(function (a) { return a[0]; }).concat(["other"]).forEach(function (area) {
      var list = byArea[area];
      if (!list) return;
      out.push(groupHtml(area, AREA_LABEL[area], list.length, function () {
        return '<div class="cb-rows' + (other ? " cb-rows--cmp" : "") + '" data-probe-ok="clipped">' + head + list.map(function (r) { return rowHtml(r, other, otherValues); }).join("") + "</div>";
      }, isOpen(area, list)));
    });
    // A search also looks through every setting the game takes in gameinfo.gi, so one the config
    // does not set can be added.
    if (filter.length >= 2 && show !== "mine") {
      var extra = Object.keys(D.convars).filter(function (k) {
        var f = D.convars[k];
        return !known[k] && k.toLowerCase().indexOf(filter) !== -1 && f[5] && !/(^| )cheat( |$)/.test(f[4]);
      }).sort();
      if (extra.length) {
        var some = extra.slice(0, 12).map(function (k) { return { key: k, value: null, kind: "valve", area: "valve" }; });
        shown += some.length;
        out.push(groupHtml("valve", "Not in this config", extra.length, function () {
          return '<div class="cb-rows" data-probe-ok="clipped">' + headHtml(null) + some.map(function (r) { return rowHtml(r, null, {}); }).join("") + "</div>" +
            (extra.length > some.length ? '<p class="cb-note">' + (extra.length - some.length) + " more. Type more of the name.</p>" : "");
        }, true));
      }
    }
    if (!shown) {
      out.push('<p class="cb-empty">' + (show === "mine" && !filter ? "No changes yet." : "No setting matches.") + "</p>");
    }
    return out.join("");
  }

  function extrasHtml(c) {
    var out = [];
    if (c.sectionOps.length) {
      out.push(groupHtml("engine", "Engine sections", c.sectionOps.length, function () {
        return C.html.toggle("Write the author's engine section edits", { id: "tune-engine", checked: S.perf.engine, attrs: { "data-engine": true } }) +
          '<ul class="cb-lines">' + c.sectionOps.map(function (op) {
            return "<li><span>" + h(op.path.join(" > ") + " > " + op.key) + "</span><span>" + (op.remove ? "commented out" : h(op.value)) + "</span></li>";
          }).join("") + "</ul>";
      }, !!openAreas.engine));
    }
    if (c.video.length) {
      var set = c.video[Math.min(S.perf.video, c.video.length - 1)];
      out.push(groupHtml("video", "video.txt", set.settings.length, function () {
        return (c.video.length > 1 ? '<div class="cb-toolbar">' + C.html.seg(c.video.map(function (v, i) { return [i, v.label]; }), { name: "cb-video", value: S.perf.video, label: "Variant", attrs: { "data-video": true } }) + "</div>" : "") +
          '<ul class="cb-lines">' + set.settings.map(function (kv) { return "<li><span>" + h(kv[0]) + "</span><span>" + h(kv[1]) + "</span></li>"; }).join("") + "</ul>";
      }, !!openAreas.video));
    }
    if (c.held.length) {
      out.push(groupHtml("held", "Left out of the author's file", c.held.length, function () {
        return '<ul class="cb-lines cb-lines--why">' + c.held.map(function (x) { return "<li><span>" + h(x.key) + "</span><span>" + h(x.reason) + "</span></li>"; }).join("") + "</ul>";
      }, !!openAreas.held));
    }
    return out.join("");
  }

  function tuneSummary(c) {
    var f = buildFacts(c);
    return c.name + " writes " + plural(f.count, "setting") + (f.edits ? ", " + f.edits + " of them yours" : "") + ". Level: " + groupLabel(f.q.group) + ".";
  }

  function renderTune() {
    if (!tuneMount || !D.perf) return;
    var c = currentConfig();
    if (!c) {
      var lo = linkOnlyById(S.perf.id);
      redraw(function () {
        tuneMount.innerHTML = '<div class="cb-blank"><p class="cb-blank__title">Nothing to tune here</p><p class="cb-note">' +
          h(lo ? lo.name + " is on GameBanana only. Sigil applies it." : "Pick a config first.") +
          '</p><p><button type="button" class="cb-btn" id="tune-back" data-go="performance">Pick another config</button></p></div>';
      });
      return;
    }
    var cmp = [["", "No comparison"]];
    D.perf.configs.forEach(function (o) { if (o.id !== c.id) cmp.push([o.id, o.name]); });
    redraw(function () {
      tuneMount.innerHTML =
        '<p class="cb-summary" data-summary>' + h(tuneSummary(c)) + "</p>" +
        '<section class="cb-sec" aria-labelledby="tune-keys"><h3 class="cb-sec__title" id="tune-keys">Key settings</h3><div class="cb-keys" data-keys>' + keysHtml(c) + "</div></section>" +
        '<section class="cb-sec" aria-labelledby="tune-all"><h3 class="cb-sec__title" id="tune-all">All settings</h3>' +
        '<div class="cb-toolbar cb-toolbar--tune">' +
        '<span class="field"><input type="search" class="field__in" id="tune-find" data-filter placeholder="Search settings" aria-label="Search settings" value="' + h(S.filter || "") + '" autocomplete="off" spellcheck="false">' +
        '<button type="button" class="field__x" id="tune-find-clear" data-filter-clear aria-label="Clear the search"' + (S.filter ? "" : " hidden") + "></button></span>" +
        C.html.seg([["config", "All"], ["mine", "Yours"]], { name: "cb-show", value: S.show === "mine" ? "mine" : "config", label: "Show", attrs: { "data-show": true } }) +
        C.html.select(cmp, { id: "tune-cmp", value: S.cmp, label: "Compare with", attrs: { "data-cmp": true } }) +
        "</div>" +
        '<div data-table>' + tableHtml(c) + "</div><div data-extras>" + extrasHtml(c) + "</div></section>";
    });
  }

  function refreshTable() {
    var c = currentConfig();
    if (c && tuneMount && $("[data-table]", tuneMount)) {
      redraw(function () {
        $("[data-table]", tuneMount).innerHTML = tableHtml(c);
        $("[data-keys]", tuneMount).innerHTML = keysHtml(c);
        $("[data-summary]", tuneMount).textContent = tuneSummary(c);
      });
    }
    changed();
  }

  function setEdit(key, value, input) {
    var c = currentConfig();
    value = value.trim().replace(/^"|"$/g, "");
    var row = c && rowsFor(c, optionsFor(c)).filter(function (r) { return r.key === key; })[0];
    if (value === "" || (row && row.value != null && value === row.value && row.kind !== "added")) {
      delete S.perf.edits[key];
    } else if (!P.isValidEdit(key, value)) {
      if (input) input.setAttribute("aria-invalid", "true");
      say("That value cannot go into gameinfo.gi: no quotes, braces or line breaks.");
      return;
    } else {
      S.perf.edits[key] = value;
      typed[key] = true;
      var f = fact(key);
      var n = Number(value);
      if (f && !isNaN(n) && ((f.min != null && n < f.min) || (f.max != null && n > f.max))) {
        say(key + " is outside Valve's range " + f.min + " to " + f.max + ". It is kept; the game may clamp it.");
      }
    }
    refreshTable();
  }

  // A switch among the key settings writes the value the way the config spells it (0 and 1, or
  // true and false), so switching back leaves no edit behind.
  function setBool(key, on) {
    var c = currentConfig();
    var row = c && rowsFor(c, optionsFor(c)).filter(function (r) { return r.key === key; })[0];
    var words = !(row && row.value != null && /^[01]$/.test(String(row.value).trim()));
    var value = words ? (on ? "true" : "false") : (on ? "1" : "0");
    if (row && row.value != null && row.kind !== "added" && isTrue(row.value) === on) value = row.value;
    setEdit(key, value, null);
  }

  function wireTune() {
    track(tuneMount, "data-area", function (area, open) { openAreas[area] = open; });
    // A group's rows are written before it opens, so the opening shows them. A click on the
    // summary comes first; anything else that opens it (find in page, a script) is caught after.
    var fill = function (details) {
      var body = $(".cb-fold__body", details);
      var id = details.getAttribute("data-area");
      if (body && !body.firstChild && lazy[id]) { body.innerHTML = lazy[id](); C.enhance(body); }
    };
    tuneMount.addEventListener("click", function (e) {
      var summary = e.target.closest("summary");
      var details = summary && summary.parentNode;
      if (details && details.hasAttribute("data-area") && !details.open) fill(details);
    }, true);
    tuneMount.addEventListener("toggle", function (e) {
      var d = e.target;
      if (d.hasAttribute && d.hasAttribute("data-area") && d.open && !$(".cb-fold__body", d).firstChild) { openAreas[d.getAttribute("data-area")] = true; fill(d); }
    }, true);
    tuneMount.addEventListener("click", function (e) {
      var t = e.target;
      var undo = t.closest("[data-undo]");
      if (undo) {
        delete S.perf.edits[undo.getAttribute("data-undo")];
        refreshTable();
        say("Back to the config's value.");
        return;
      }
      if (t.closest("[data-filter-clear]")) {
        var find = $("[data-filter]", tuneMount);
        find.value = "";
        find.dispatchEvent(new Event("input", { bubbles: true }));
        find.focus();
        return;
      }
      var row = t.closest("[data-row]");
      if (row) {
        var key = row.getAttribute("data-row");
        editing = editing === key ? null : key;
        var c = currentConfig();
        redraw(function () { $("[data-table]", tuneMount).innerHTML = tableHtml(c); });
        if (editing) { var input = document.getElementById("edit-" + domId(key)); if (input) input.focus({ preventScroll: true }); }
      }
    });
    tuneMount.addEventListener("keydown", function (e) {
      if (e.key === "Escape" && editing && e.target.closest(".cb-row")) {
        var key = editing;
        editing = null;
        var c = currentConfig();
        $("[data-table]", tuneMount).innerHTML = tableHtml(c);
        var btn = document.getElementById("row-" + domId(key));
        if (btn) btn.focus({ preventScroll: true });
      }
    });
    tuneMount.addEventListener("input", function (e) {
      var t = e.target;
      if (t.matches("[data-filter]")) {
        S.filter = t.value;
        $("[data-filter-clear]", tuneMount).hidden = !t.value;
        var c = currentConfig();
        if (c) $("[data-table]", tuneMount).innerHTML = tableHtml(c);
      }
    });
    tuneMount.addEventListener("change", function (e) {
      var t = e.target;
      if (t.matches("[data-show]")) { S.show = t.value; soon(refreshTable); }
      else if (t.matches("[data-cmp]")) { S.cmp = t.value; soon(refreshTable); }
      else if (t.matches("[data-edit]")) { var key = t.getAttribute("data-edit"), value = t.value; soon(function () { setEdit(key, value, t); }); }
      else if (t.matches("[data-edit-bool]")) setBool(t.getAttribute("data-edit-bool"), t.checked);
      else if (t.matches("[data-opt]")) {
        var k = t.getAttribute("data-opt");
        var c = currentConfig();
        var def = c.optIns.filter(function (o) { return o.key === k; })[0];
        S.perf.off = S.perf.off.filter(function (x) { return x !== k; });
        S.perf.on = S.perf.on.filter(function (x) { return x !== k; });
        if (t.checked && !def.on) S.perf.on.push(k);
        if (!t.checked && def.on) S.perf.off.push(k);
        $("[data-summary]", tuneMount).textContent = tuneSummary(c);
        changed();
      } else if (t.matches("[data-engine]")) {
        S.perf.engine = t.checked;
        $("[data-summary]", tuneMount).textContent = tuneSummary(currentConfig());
        changed();
      } else if (t.matches("[data-video]")) {
        S.perf.video = Number(t.value) || 0;
        openAreas.video = true;
        soon(function () { $("[data-extras]", tuneMount).innerHTML = extrasHtml(currentConfig()); changed(); });
      }
    });
  }

  // ---------------------------------------------------------------- step 3: crosshair

  var xhMount = null;
  var XH_GROUPS = [
    ["Lines", [["pipGap", "Gap"], ["pipHeight", "Length"], ["pipWidth", "Thickness"], ["pipOpacity", "Opacity"], ["pipGapStatic", "Fixed gap (does not spread)"]]],
    ["Line outline", [["pipOutlineBorder", "Thickness"], ["pipOutlineGap", "Gap"], ["pipOutlineOpacity", "Opacity"]]],
    ["Dot", [["dotSize", "Size"], ["dotOpacity", "Opacity"], ["dotOutlineBorder", "Outline thickness"], ["dotOutlineGap", "Outline gap"], ["dotOutlineOpacity", "Outline opacity"]]],
    ["Heroes", [["disableHeroSpecificCrosshairs", "Use this crosshair on every hero"]]]
  ];
  var xhScale = 1;
  var xhBg = "dark";
  var xhZoom = 3;
  var xhOpen = {};   // disclosure -> open

  function fieldDef(name) {
    for (var i = 0; i < X.FIELDS.length; i++) if (X.FIELDS[i][0] === name) return X.FIELDS[i];
    return null;
  }

  function hex(r, g, b) {
    return "#" + [r, g, b].map(function (v) { var s = Math.round(v).toString(16); return s.length === 1 ? "0" + s : s; }).join("");
  }

  function xhControl(name, label) {
    var f = fieldDef(name);
    var v = S.xh[name];
    var id = "xh-" + name;
    if (f[2] === "bool") {
      return '<div class="cb-field cb-field--switch">' + C.html.toggle(label, { id: id, checked: !!v, attrs: { "data-xh": name } }) + "</div>";
    }
    var step = f[2] === "opacity" ? "0.05" : "1";
    return '<div class="cb-field cb-field--range"><label class="cb-label" for="' + id + '">' + h(label) + "</label>" +
      '<input type="range" class="ctl-range" id="' + id + '" data-xh="' + name + '" min="' + f[3] + '" max="' + f[4] + '" step="' + step + '" value="' + v + '">' +
      '<input type="number" class="ctl-num" id="' + id + '-n" data-xh="' + name + '" min="' + f[3] + '" max="' + f[4] + '" step="' + step + '" value="' + v + '" aria-label="' + h(label) + ' value"></div>';
  }

  function colourHtml(prop, label) {
    var value = hex(S.xh[prop + "R"], S.xh[prop + "G"], S.xh[prop + "B"]);
    return '<div class="cb-field cb-field--colour"><span class="cb-label" id="xh-' + prop + '-label">' + h(label) + '</span><span class="ctl-color">' +
      '<input type="color" id="xh-' + prop + '" data-xh-color="' + prop + '" value="' + value + '" aria-labelledby="xh-' + prop + '-label">' +
      '<input type="text" class="ctl-input ctl-color__hex cb-mono" id="xh-' + prop + '-hex" value="' + value + '" maxlength="7" autocomplete="off" spellcheck="false" aria-label="' + h(label) + ' colour, hex"></span></div>';
  }

  function renderXh() {
    if (!xhMount || !X) return;
    var presets = (D.xhPresets || []).map(function (p) {
      return '<button type="button" class="chip" id="xhp-' + h(domId(p.id)) + '" data-xhp="b:' + h(p.id) + '">' + h(p.name) + "</button>";
    }).join("");
    var community = D.crosshairs.map(function (p, i) {
      return '<button type="button" class="cb-mini" id="xhc-' + i + '" data-xhp="c:' + i + '"><canvas width="44" height="44" data-mini="' + i + '" aria-hidden="true"></canvas><span>' + h(p.name) + "</span></button>";
    }).join("");
    var groups = XH_GROUPS.map(function (g) {
      return '<fieldset class="cb-fs"><legend>' + h(g[0]) + "</legend>" + g[1].map(function (f) { return xhControl(f[0], f[1]); }).join("") +
        (g[0] === "Heroes" ? '<p class="cb-compat" data-xh-hero-note' + (S.xh.disableHeroSpecificCrosshairs ? " hidden" : "") + ">Heroes you gave a crosshair of their own in game keep it.</p>" : "") + "</fieldset>";
    }).join("");
    redraw(function () {
      xhMount.innerHTML = '<div class="cb-xh">' +
        '<div class="cb-xh__stage"><div class="cb-xh__preview" data-sticky-bar><canvas class="cb-xh__canvas" width="320" height="320" role="img" aria-label="Crosshair preview"></canvas></div>' +
        '<div class="cb-xh__view">' +
        '<div class="cb-field cb-field--seg"><span class="cb-label" id="xh-scale-l">Screen</span>' + C.html.seg([["1", "1080p"], ["1.3333333", "1440p"], ["2", "4K"]], { name: "xh-scale", value: xhScale === 1 ? "1" : xhScale === 2 ? "2" : "1.3333333", labelledby: "xh-scale-l", fill: true, attrs: { "data-xh-scale": true } }) + "</div>" +
        '<div class="cb-field cb-field--seg"><span class="cb-label" id="xh-zoom-l">Zoom</span>' + C.html.seg([["1", "1x"], ["2", "2x"], ["3", "3x"], ["4", "4x"]], { name: "xh-zoom", value: xhZoom, labelledby: "xh-zoom-l", fill: true, attrs: { "data-xh-zoom": true } }) + "</div>" +
        '<div class="cb-field cb-field--seg"><span class="cb-label" id="xh-bg-l">Backdrop</span>' + C.html.seg([["dark", "Dark"], ["mid", "Grey"], ["light", "Light"]], { name: "xh-bg", value: xhBg, labelledby: "xh-bg-l", fill: true, attrs: { "data-xh-bg": true } }) + "</div>" +
        "</div></div>" +
        '<div class="cb-xh__ctl">' +
        '<fieldset class="cb-fs"><legend>Start from</legend><div class="cb-chips">' + presets + "</div></fieldset>" +
        '<fieldset class="cb-fs"><legend>Colour</legend><div class="cb-colours">' + colourHtml("color", "Crosshair") + colourHtml("outlineColor", "Outline") + "</div></fieldset>" +
        groups + "</div></div>" +
        (community ? '<details class="fold cb-fold" data-xh-disc="community"' + (xhOpen.community ? " open" : "") + '><summary><span class="cb-fold__label">Community crosshairs</span><span class="cb-fold__n">' + D.crosshairs.length + '</span><span class="qa__mark" aria-hidden="true"></span></summary><div class="cb-fold__body"><div class="cb-minis">' + community + "</div></div></details>" : "") +
        '<details class="fold cb-fold" data-xh-disc="console"' + (xhOpen.console ? " open" : "") + '><summary><span class="cb-fold__label">Console line</span><span class="qa__mark" aria-hidden="true"></span></summary><div class="cb-fold__body">' +
        '<pre class="cb-pre"><code data-xh-console></code></pre>' +
        '<p class="cb-acts"><button type="button" class="cb-btn" id="xh-copy" data-xh-copy>Copy</button><span class="cb-note">For the game console.</span></p></div></details>';
    });
    drawXh();
    drawMinis();
  }

  function paint(ctx, size, c, scale, bg, zoom) {
    var lay = X.layout(c, scale);
    zoom = zoom || 1;
    ctx.clearRect(0, 0, size, size);
    ctx.fillStyle = bg === "light" ? "#d9d9d9" : bg === "mid" ? "#6b6b6b" : "#1c1c1c";
    ctx.fillRect(0, 0, size, size);
    var cx = Math.floor(size / 2), cy = Math.floor(size / 2);
    ctx.save();
    ctx.translate(cx, cy);
    ctx.scale(zoom, zoom);
    cx = 0; cy = 0;
    var rgb = function (r, g, b, a) { return "rgba(" + r + "," + g + "," + b + "," + a + ")"; };
    var outline = function (r, border, a) {
      if (border <= 0 || a <= 0) return;
      ctx.fillStyle = rgb(c.outlineColorR, c.outlineColorG, c.outlineColorB, a);
      ctx.fillRect(cx + r.x, cy + r.y, r.w, border);
      ctx.fillRect(cx + r.x, cy + r.y + r.h - border, r.w, border);
      ctx.fillRect(cx + r.x, cy + r.y + border, border, r.h - 2 * border);
      ctx.fillRect(cx + r.x + r.w - border, cy + r.y + border, border, r.h - 2 * border);
    };
    if (c.pipWidth > 0 && c.pipHeight > 0) {
      lay.pipOutlines.forEach(function (r) { outline(r, lay.pipOutlineBorder, c.pipOutlineOpacity); });
      ctx.fillStyle = rgb(c.colorR, c.colorG, c.colorB, c.pipOpacity);
      lay.pips.forEach(function (r) { ctx.fillRect(cx + r.x, cy + r.y, r.w, r.h); });
    }
    if (c.dotSize > 0) {
      outline(lay.dotOutline, lay.dotOutlineBorder, c.dotOutlineOpacity);
      ctx.fillStyle = rgb(c.colorR, c.colorG, c.colorB, c.dotOpacity);
      ctx.fillRect(cx + lay.dot.x, cy + lay.dot.y, lay.dot.w, lay.dot.h);
    }
    ctx.restore();
  }

  function drawXh() {
    var canvas = $(".cb-xh__canvas", xhMount);
    if (!canvas || !canvas.clientWidth) return;
    var ratio = window.devicePixelRatio || 1;
    var css = canvas.clientWidth;
    // One crosshair pixel per screen pixel: the canvas is drawn at device resolution.
    canvas.width = Math.round(css * ratio);
    canvas.height = Math.round(css * ratio);
    var g = canvas.getContext("2d");
    g.imageSmoothingEnabled = false;
    paint(g, canvas.width, S.xh, xhScale, xhBg, xhZoom);
    $("[data-xh-console]", xhMount).textContent = X.consoleLine(S.xh);
  }

  function drawMinis() {
    $$("[data-mini]", xhMount).forEach(function (canvas) {
      var c = D.crosshairs[Number(canvas.getAttribute("data-mini"))];
      if (c) paint(canvas.getContext("2d"), 44, X.clamp(X.normalize(c.config)), 1, "dark", 1);
    });
  }

  function setXh(name, value) {
    var next = Object.assign({}, S.xh);
    var f = fieldDef(name);
    next[name] = f[2] === "bool" ? !!value : Number(value);
    S.xh = X.clamp(next);
    $$('[data-xh="' + name + '"]', xhMount).forEach(function (el) {
      if (el.type === "checkbox") el.checked = S.xh[name];
      else if (el !== document.activeElement || el.type === "range") el.value = S.xh[name];
    });
    C.sync(xhMount);
    var note = $("[data-xh-hero-note]", xhMount);
    if (note) note.hidden = !!S.xh.disableHeroSpecificCrosshairs;
    drawXh();
    changed();
  }

  function wireXh() {
    track(xhMount, "data-xh-disc", function (d, open) { xhOpen[d] = open; });
    xhMount.addEventListener("input", function (e) {
      var t = e.target;
      if (t.hasAttribute("data-xh")) {
        if (t.type === "number" && t.value === "") return;
        setXh(t.getAttribute("data-xh"), t.type === "checkbox" ? t.checked : t.value);
      } else if (t.hasAttribute("data-xh-color")) {
        var p = t.getAttribute("data-xh-color");
        var v = t.value;
        var next = Object.assign({}, S.xh);
        next[p + "R"] = parseInt(v.slice(1, 3), 16);
        next[p + "G"] = parseInt(v.slice(3, 5), 16);
        next[p + "B"] = parseInt(v.slice(5, 7), 16);
        S.xh = X.clamp(next);
        drawXh();
        changed();
      }
    });
    xhMount.addEventListener("change", function (e) {
      var t = e.target;
      if (t.matches("[data-xh-scale]")) { xhScale = Number(t.value); drawXh(); }
      else if (t.matches("[data-xh-bg]")) { xhBg = t.value; drawXh(); }
      else if (t.matches("[data-xh-zoom]")) { xhZoom = Number(t.value) || 1; drawXh(); }
    });
    xhMount.addEventListener("click", function (e) {
      var p = e.target.closest("[data-xhp]");
      if (p) {
        var ref = p.getAttribute("data-xhp");
        var settings = null, name = "";
        if (ref.indexOf("b:") === 0) {
          var b = (D.xhPresets || []).filter(function (x) { return x.id === ref.slice(2); })[0];
          if (b) { settings = b.settings; name = b.name; }
        } else {
          var c = D.crosshairs[Number(ref.slice(2))];
          if (c) { settings = Object.assign({}, c.config, { disableHeroSpecificCrosshairs: S.xh.disableHeroSpecificCrosshairs }); name = c.name; }
        }
        if (settings) {
          S.xh = X.clamp(X.normalize(settings));
          renderXh();
          changed();
          say(name + " loaded.");
        }
        return;
      }
      var copyBtn = e.target.closest("[data-xh-copy]");
      if (copyBtn) copy(X.consoleLine(S.xh), copyBtn);
    });
  }

  // ---------------------------------------------------------------- autoexec.cfg

  var autoexecFile = null; // { name, text }
  var OUR_BEGIN = "// sigilmods.app begin";
  var OUR_END = "// sigilmods.app end";

  function xhChanged() {
    if (!X) return false;
    return X.FIELDS.some(function (f) { return S.xh[f[0]] !== X.DEFAULTS[f[0]]; });
  }

  // Settings and binds, checked again as they are written (SigilGuard.autoexecLines).
  function ourLines() {
    return G.autoexecLines(D.convars, D.commands, S.set, S.binds);
  }

  function creditLines() {
    var link = shareLink("performance");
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

  // What the autoexec.cfg holds, as short words for a status line.
  function autoexecParts() {
    var parts = [];
    if (xhChanged()) parts.push("Crosshair");
    // Counted from the lines the file will hold, after the checks.
    var written = ourLines();
    var binds = 0, settings = 0, set = {};
    written.forEach(function (l) {
      if (l.indexOf("bind ") === 0) { binds++; return; }
      settings++;
      var m = /^(\S+) (\S+)$/.exec(l);
      if (m) set[m[1]] = m[2];
    });
    var fovKey = isTrue(set.citadel_camera_overrides_enabled) && set.citadel_camera_override_fov ? "citadel_camera_override_fov" : "citadel_camera_hero_fov";
    var fov = set[fovKey];
    if (fov != null) {
      parts.push("FOV " + fov);
      settings--;
    }
    if (settings > 0) parts.push(plural(settings, "setting"));
    if (binds) parts.push(plural(binds, "bind"));
    return parts;
  }

  // ---------------------------------------------------------------- the whole build as one zip

  function bytes(text) { return new TextEncoder().encode(text).length; }
  function fmtBytes(n) { return n < 1024 ? n + " B" : (n / 1024).toFixed(1) + " KB"; }
  function videoSet(c) { return c.video[Math.min(S.perf.video, c.video.length - 1)]; }

  // The patched copies of the visitor's own files, when they gave one that reads.
  function patchedGameinfo(c) {
    if (!gameinfoFile || !fileStatus(gameinfoFile).ok) return null;
    try { return P.applyText(gameinfoFile.text, c, gameinfoOptions(c)).text; } catch (_) { return null; }
  }
  function patchedVideo(c) {
    if (!videoFile || !c.video.length || !P.looksLikeVideo(videoFile.text)) return null;
    try { return P.applyVideo(videoFile.text, videoSet(c).settings).text; } catch (_) { return null; }
  }

  var WHERE = {
    "gameinfo.gi": "steamapps/common/Deadlock/game/citadel/. gameinfo.gi.original is your file as it was. A game update or Steam's file check puts Valve's copy back: apply it again after an update.",
    "gameinfo-settings.txt": "the lines to paste into the ConVars section of steamapps/common/Deadlock/game/citadel/gameinfo.gi. Or choose your own gameinfo.gi on the page and get it back patched.",
    "video.txt": "Steam/userdata/<your id>/1422450/local/cfg/, or game/citadel/cfg/ when that one does not exist. video.txt.original is your file as it was.",
    "video-settings.txt": "the values to set in Steam/userdata/<your id>/1422450/local/cfg/video.txt.",
    "autoexec.cfg": "steamapps/common/Deadlock/game/citadel/cfg/. The game reads it when it starts.",
    "launch-options.txt": "paste the line into Steam, Deadlock, Properties, Launch Options.",
    "LICENSE-CompLock.txt": "CompLock's MIT licence. Its gameinfo.gi lines in this build are under it."
  };

  // The pack's sources and CompLock's mods, for README.txt.
  function packReadme() {
    var c = currentConfig();
    var out = [];
    if (!c || !PM) return out;
    var res = usingPack() ? packRes || syncPack() : null;
    var sources = res ? res.sources : [{ name: c.name, author: c.author, license: c.source.license, link: c.link }];
    out.push("", "Where the gameinfo.gi values come from");
    sources.forEach(function (s) { out.push("- " + s.name + " by " + s.author + " (" + s.license + "): " + s.link); });
    if (res && PV) {
      var mods = SP.summary(PM, S.pack).mods;
      if (mods.length) {
        out.push("", "CompLock's mods in your pack. Get them from CompLock's Pack Builder: " + D.complock.source.builder);
        mods.forEach(function (x) { out.push("- " + x.row.title + (x.label ? " (" + x.label + ")" : "")); });
        out.push("CompLock is by jcStani and HoppCX. Support them: " + D.complock.source.kofi);
      }
    }
    return out;
  }
  function usesComplock() {
    var c = currentConfig();
    if (!c || !D.complock) return false;
    if (c.id === D.complock.config.id) return true;
    var res = usingPack() ? packRes || syncPack() : null;
    return !!res && res.sources.some(function (x) { return x.id === D.complock.config.id; });
  }

  function readme(names) {
    var link = shareLink(usingPack() ? "pack" : "files");
    var out = ["Deadlock config built at " + SITE];
    if (link.length <= 1500) out.push("Edit this build: " + link);
    out.push("", "Where the files go");
    names.forEach(function (n) { if (WHERE[n]) out.push("- " + n + ": " + WHERE[n]); });
    out = out.concat(packReadme());
    out.push("", usingPack() && packRes && !packRes.pristine
      ? "Sigil turns this pack off again with one press, and applies the community configs for you: https://sigilmods.app"
      : "Sigil applies all of this for you and puts it back after game updates: https://sigilmods.app", "");
    return out.join("\n");
  }

  // Every file of the build: { files: [{ name, data }], patched: the visitor's gameinfo.gi is in it }.
  // Without their own gameinfo.gi or video.txt, the lines to add go in instead of a patched copy.
  function bundle() {
    var c = currentConfig();
    var files = [];
    var patched = null;
    if (c) {
      patched = patchedGameinfo(c);
      if (patched) files.push({ name: "gameinfo.gi", data: patched }, { name: "gameinfo.gi.original", data: gameinfoFile.text });
      else files.push({ name: "gameinfo-settings.txt", data: exportText(c) });
      if (c.video.length) {
        var v = patchedVideo(c);
        if (v) files.push({ name: "video.txt", data: v }, { name: "video.txt.original", data: videoFile.text });
        else files.push({ name: "video-settings.txt", data: videoSet(c).settings.map(function (kv) { return kv[0] + " " + kv[1]; }).join("\n") + "\n" });
      }
    }
    if (hasAutoexec()) files.push({ name: "autoexec.cfg", data: autoexecText() });
    var launch = launchText();
    if (launch) files.push({ name: "launch-options.txt", data: launch + "\n" });
    if (c && usesComplock() && D.complock.source.licenseText) files.push({ name: "LICENSE-CompLock.txt", data: D.complock.source.licenseText });
    if (files.length) files.push({ name: "README.txt", data: readme(files.map(function (f) { return f.name; })) });
    return { files: files, patched: !!patched, config: c };
  }

  function packLine(b) {
    return plural(b.files.length, "file") + ", " + fmtBytes(Z ? Z.size(b.files) : b.files.reduce(function (n, f) { return n + bytes(f.data); }, 0));
  }

  function downloadZip() {
    var b = bundle();
    if (!b.files.length || !Z) { say("Nothing to download yet."); return; }
    download("deadlock-config-" + (b.config ? b.config.id : "build") + ".zip", Z.zip(b.files), "application/zip");
    say("Zip with " + plural(b.files.length, "file") + " made.");
  }

  // ---------------------------------------------------------------- your build (the summary)

  var buildMount = null;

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
  function handoffHtml() {
    var d = sigilDownload();
    var link = function (text) {
      return '<a class="cb-handoff__link" href="' + h(d.href) + '" data-download="config-handoff" data-os="' + h(d.os) +
        '" aria-label="Download Sigil for ' + h(d.name) + ' (' + h(d.kind) + ')">' + text + "</a>";
    };
    // Sigil knows a pack by its markers and takes it out; it re-applies only its own catalog's configs.
    if (usingPack() && packRes && !packRes.pristine) {
      return '<p class="cb-note cb-handoff">' + link("Sigil") + " turns this pack off again with one press, and applies the community configs for you after every game update.</p>";
    }
    return '<p class="cb-note cb-handoff">Or ' + link("apply it with Sigil") +
      " instead: switch configs on and off to restore stock values, and put them back after a game update resets gameinfo.gi.</p>";
  }

  // A piece of the build: its name and size or count, what it holds, and the step that changes it.
  function sumRow(name, size, what, step, action, empty) {
    return '<li class="cb-sum__row' + (empty ? " is-empty" : "") + '"><span class="cb-sum__name">' + h(name) + "</span>" +
      '<span class="cb-sum__size">' + h(size) + "</span>" +
      '<span class="cb-sum__what">' + h(what) + "</span>" +
      '<button type="button" class="linkbtn" id="sum-' + h(domId(name)) + '" data-go="' + step + '" aria-label="' + h(action + " " + name) + '">' + h(action) + "</button></li>";
  }

  function renderBuild() {
    if (!buildMount) return;
    if (!D.perf) { buildMount.innerHTML = '<p class="cb-note">Loading the configs.</p>'; return; }
    if (S.tab === "pack" && PV && PM) {
      redraw(function () { PV.rail(buildMount); });
      renderNotice();
      return;
    }
    var c = currentConfig();
    var lo = c ? null : linkOnlyById(S.perf.id);
    var out = ['<ul class="cb-sum">'];
    if (c) {
      var f = buildFacts(c);
      out.push(sumRow("gameinfo.gi", plural(f.count, "setting"), c.name + (f.edits ? ", " + f.edits + " yours" : ""), "performance", "Change"));
    } else if (lo) out.push(sumRow("gameinfo.gi", "", lo.name + ", applied by Sigil", "performance", "Change"));
    else out.push(sumRow("gameinfo.gi", "", "No config picked", "performance", "Pick", true));
    if (c && c.video.length) {
      var set = videoSet(c);
      out.push(sumRow("video.txt", plural(set.settings.length, "setting"), c.video.length > 1 ? set.label : "From the config", "tune", "Change"));
    } else out.push(sumRow("video.txt", "", "Not part of this config", "performance", "Change", true));
    var parts = autoexecParts();
    if (parts.length) out.push(sumRow("autoexec.cfg", fmtBytes(bytes(autoexecText())), parts.join(", "), "crosshair", "Edit"));
    else out.push(sumRow("autoexec.cfg", "", "Nothing yet", "crosshair", "Add", true));
    var launch = launchText();
    if (launch) out.push(sumRow("Launch options", plural(launch.split(" ").filter(function (w) { return /^[-+]/.test(w); }).length, "option"), launch, "settings", "Edit"));
    else out.push(sumRow("Launch options", "", "None", "settings", "Add", true));
    out.push("</ul>");
    var b = bundle();
    if (b.files.length) {
      out.push('<div class="cb-pack"><p class="cb-pack__total"><span>Download</span><span class="cb-pack__size">' + h(packLine(b)) + "</span></p>" +
        '<button type="button" class="btn btn--small cb-pack__btn" id="sum-zip" data-zip>Download all (.zip)</button>' +
        handoffHtml() +
        (c && !b.patched ? '<p class="cb-note">gameinfo.gi comes as lines to paste. <button type="button" class="linkbtn" id="sum-patch" data-go="files">Patch your own file</button></p>' : "") + "</div>");
    }
    out.push('<p class="cb-sum__acts"><button type="button" class="cb-btn" id="sum-files" data-go="files">Get your files</button>' +
      '<button type="button" class="cb-btn" id="sum-share" data-copy="share">Copy share link</button></p>');
    out.push('<button type="button" class="cb-sheet-close" id="sum-close" data-sheet-close>Close</button>');
    redraw(function () { buildMount.innerHTML = out.join(""); });
    renderNotice();
  }

  // ---------------------------------------------------------------- a build from a shared link

  var noticeMount = null;
  var noticeOpen = false;

  // Every line the build writes, as the link set it. Built with textContent only.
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

  function el(tag, cls, text) {
    var node = document.createElement(tag);
    if (cls) node.className = cls;
    if (text != null) node.textContent = text;
    return node;
  }

  // "Loaded from a shared link": one line with the counts; every line it writes and every line
  // dropped sits behind Review, and each suggested change needs its own Apply. Someone else's
  // text only ever reaches the page through textContent.
  function renderNotice() {
    if (!noticeMount) return;
    if (!linkReport && !suggestions.length) { noticeMount.textContent = ""; return; }
    var active = document.activeElement && noticeMount.contains(document.activeElement) ? document.activeElement.id : "";
    var sec = el("section", "cb-notice");
    sec.setAttribute("aria-labelledby", "notice-title");
    var lines = linkLines();
    var dropped = linkReport ? linkReport.dropped : [];
    var head = el("div", "cb-notice__head");
    var title = el("h2", "cb-notice__title", "Loaded from a shared link");
    title.id = "notice-title";
    head.appendChild(title);
    var bits = [plural(lines.length, "line") + " to write"];
    if (dropped.length) bits.push(dropped.length + " left out");
    if (suggestions.length) bits.push(plural(suggestions.length, "suggested change"));
    head.appendChild(el("p", "cb-notice__sum", bits.join(", ") + ". Check them before you download."));
    sec.appendChild(head);

    if (suggestions.length) {
      var box = el("div", "cb-notice__suggest");
      box.appendChild(el("h3", "cb-notice__sub", "Suggested by the link. Not written until applied."));
      var list = el("ul", "cb-suggest");
      suggestions.forEach(function (sg, i) {
        var li = el("li");
        li.appendChild(el("code", "cb-suggest__key", sg.key));
        li.appendChild(el("span", "cb-suggest__change", sg.configValue + " to " + sg.value + (sg.unknown ? " (not in the game's list)" : "")));
        var apply = el("button", "cb-btn cb-btn--small", "Apply");
        apply.type = "button";
        apply.id = "suggest-" + i;
        apply.setAttribute("data-suggest-apply", String(i));
        apply.setAttribute("aria-label", "Apply " + sg.value + " for " + sg.key);
        li.appendChild(apply);
        list.appendChild(li);
      });
      box.appendChild(list);
      var ignore = el("button", "linkbtn", "Ignore all");
      ignore.type = "button";
      ignore.id = "suggest-ignore";
      ignore.setAttribute("data-suggest-ignore", "");
      box.appendChild(ignore);
      sec.appendChild(box);
    }

    var details = el("details", "fold cb-fold cb-notice__lines");
    details.setAttribute("data-notice-lines", "");
    if (noticeOpen) details.open = true;
    var summary = el("summary");
    summary.id = "notice-review";
    summary.appendChild(el("span", "cb-fold__label", "Review every line"));
    summary.appendChild(el("span", "cb-fold__n", String(lines.length + dropped.length)));
    var mark = el("span", "qa__mark");
    mark.setAttribute("aria-hidden", "true");
    summary.appendChild(mark);
    details.appendChild(summary);
    var body = el("div", "cb-fold__body");
    var pre = el("pre", "cb-pre cb-pre--lines");
    pre.tabIndex = 0;
    pre.setAttribute("aria-label", "Lines this build writes");
    pre.appendChild(el("code", "", lines.join("\n")));
    body.appendChild(pre);
    if (dropped.length) {
      body.appendChild(el("p", "cb-warn", "Left out. A link may only set the config's own values and player settings."));
      var ul = el("ul", "cb-dropped");
      dropped.slice(0, 40).forEach(function (t) { ul.appendChild(el("li", "", t.length > 120 ? t.slice(0, 120) + "..." : t)); });
      if (dropped.length > 40) ul.appendChild(el("li", "", (dropped.length - 40) + " more left out."));
      body.appendChild(ul);
    }
    details.appendChild(body);
    sec.appendChild(details);
    noticeMount.textContent = "";
    noticeMount.appendChild(sec);
    if (active) { var again = document.getElementById(active); if (again) again.focus({ preventScroll: true }); }
  }

  function applySuggestion(i) {
    var sg = suggestions[i];
    var c = currentConfig();
    if (!sg || !c) return;
    var on = Object.create(null);
    optionsFor(c).optIns.forEach(function (k) { on[k] = true; });
    // Checked again against the config and switches as they are now.
    var ok = G.suggestion(D.convars, D.commands, c, on, sg.key, sg.value);
    suggestions.splice(i, 1);
    if (!ok) { say(sg.key + " can no longer take that value."); refreshTable(); return; }
    S.perf.edits[ok.key] = ok.value;
    typed[ok.key] = true;
    refreshTable();
    say(ok.key + " set to " + ok.value + ".");
  }

  function wireNotice() {
    track(noticeMount, "data-notice-lines", function (_, open) { noticeOpen = open; });
    noticeMount.addEventListener("click", function (e) {
      var t = e.target.closest("button");
      if (!t) return;
      if (t.hasAttribute("data-suggest-apply")) applySuggestion(Number(t.getAttribute("data-suggest-apply")));
      else if (t.hasAttribute("data-suggest-ignore")) { suggestions = []; renderNotice(); say("Suggestions ignored."); }
    });
  }

  // ---------------------------------------------------------------- step 7: files

  var filesMount = null;
  var filesOpen = {};   // "Show lines" per file

  function fileStatus(f) {
    var state = P.applied(f.text);
    if (state.kind === "foreign") return { ok: false, text: "Grimoire has a performance config in this file. Turn it off there first." };
    if (!P.looksLikeGameinfo(f.text)) return { ok: false, text: "This is not Deadlock's gameinfo.gi. Pick game/citadel/gameinfo.gi." };
    if (state.kind === "config") {
      var c = configById(state.id);
      return { ok: true, text: "Holds " + (c ? c.name : state.id) + " v" + state.version.replace(/^v/, "") + ". It is replaced.", applied: true };
    }
    return { ok: true, text: "Read. No config in it yet." };
  }

  function exportText(c) {
    var options = gameinfoOptions(c);
    var eff = effective(c, options);
    var lines = ["// Sigil performance settings",
      "// " + (c.pack ? c.name + ", values from " + c.credit : c.name + " by " + c.author + (c.version ? ", version " + c.version : "")),
      "// " + c.source.license + ", from " + c.link,
      "// " + eff.length + " settings. Paste into a ConVars section.", ""];
    eff.forEach(function (kv) { lines.push(kv[0] + ' "' + kv[1] + '"'); });
    lines.push("");
    return lines.join("\n");
  }

  function launchText() { return G.launchLine(S.launch); }

  function dropHtml(kind, file, label, accept) {
    var id = "file-" + kind;
    return '<div class="ctl-file" data-ctl data-drop="' + kind + '"><input type="file" id="' + id + '" class="ctl-file__input" data-file="' + kind + '" accept="' + accept + ',text/plain">' +
      '<label for="' + id + '" class="ctl-file__label">' + (file
        ? '<span class="ctl-file__name">' + h(file.name) + '</span><span class="ctl-file__hint">' + Math.max(1, Math.round(file.text.length / 1024)) + ' KB</span><span class="ctl-file__act">Replace</span>'
        : '<span class="ctl-file__act">' + h(label) + '</span><span class="ctl-file__hint">or drop it here</span>') + "</label></div>";
  }

  function linesHtml(kind, count) {
    return '<details class="fold cb-fold cb-file__lines" data-lines-for="' + kind + '"' + (filesOpen[kind] ? " open" : "") + '><summary id="lines-' + kind + '"><span class="cb-fold__label">Show lines</span><span class="cb-fold__n">' + count +
      '</span><span class="qa__mark" aria-hidden="true"></span></summary><div class="cb-fold__body"><pre class="cb-pre cb-pre--lines" tabindex="0" aria-label="Lines in this file"><code data-lines="' + kind + '"></code></pre></div></details>';
  }

  function fileHead(id, name, what) {
    return '<header class="cb-file__head"><h3 class="cb-file__name" id="' + id + '">' + h(name) + '</h3><p class="cb-file__what">' + h(what) + "</p></header>";
  }

  function renderFiles() {
    if (!filesMount) return;
    if (!D.perf) return;
    var c = currentConfig();
    var lo = c ? null : linkOnlyById(S.perf.id);
    var out = [];
    var lines = {};
    var primary = true;   // the first download on the page is the filled button
    var btn = function (attr, id, label) {
      var cls = primary ? "btn btn--small" : "cb-btn";
      primary = false;
      return '<button type="button" class="' + cls + '" id="' + id + '" ' + attr + ">" + h(label) + "</button>";
    };
    var missing = [];

    // Everything in one zip, made here. The files below can still be taken one by one.
    var b = bundle();
    if (b.files.length && Z) {
      out.push('<section class="cb-file cb-file--all" aria-labelledby="f-all">' +
        fileHead("f-all", "Everything in one zip", b.files.map(function (f) { return f.name; }).join(", ")) +
        '<p class="cb-acts">' + btn("data-zip", "dl-zip", "Download all (.zip)") + '<span class="cb-note">' + h(packLine(b)) + ". Made in your browser.</span></p>" +
        handoffHtml() +
        (c && !b.patched ? '<p class="cb-file__status">Choose your gameinfo.gi below to get it patched in the zip. Without it, the zip holds the lines to paste.</p>' : "") +
        "</section>");
    }

    // gameinfo.gi
    out.push('<section class="cb-file" aria-labelledby="f-gi">');
    if (c) {
      var facts = buildFacts(c);
      out.push(fileHead("f-gi", "gameinfo.gi", giLine(c)));
      out.push('<p class="cb-file__where">In <code>steamapps/common/Deadlock/game/citadel/</code>. A game update restores Valve\'s copy.</p>');
      out.push(dropHtml("gi", gameinfoFile, "Choose your gameinfo.gi", ".gi"));
      if (gameinfoFile) {
        var st = fileStatus(gameinfoFile);
        out.push('<p class="cb-file__status' + (st.ok ? "" : " is-bad") + '" role="status">' + h(st.text) + "</p>");
        if (st.ok) {
          try {
            var patched = P.applyText(gameinfoFile.text, c, gameinfoOptions(c));
            out.push('<p class="cb-acts">' + btn('data-dl="gi"', "dl-gi", "Download patched gameinfo.gi") +
              '<button type="button" class="linkbtn" id="dl-gi-orig" data-dl="gi-orig">Download your original</button>' +
              (st.applied ? '<button type="button" class="linkbtn" id="dl-gi-stock" data-dl="gi-stock">Download it without any config</button>' : "") + "</p>");
            if (patched.skipped.length) out.push('<p class="cb-file__status">' + h(plural(patched.skipped.length, "engine edit") + " found no section in your file and were left out: " + patched.skipped.join(", ")) + "</p>");
          } catch (err) {
            out.push('<p class="cb-file__status is-bad" role="status">' + h(err.message) + "</p>");
          }
        }
      } else {
        out.push('<p class="cb-acts"><button type="button" class="linkbtn" id="dl-txt" data-dl="txt">Or download the settings as text</button></p>');
      }
      lines.gi = facts.eff.map(function (kv) { return kv[0] + ' "' + kv[1] + '"'; })
        .concat(S.perf.engine ? c.sectionOps.map(function (op) { return op.path.join(" > ") + " > " + op.key + (op.remove ? " (commented out)" : ' "' + op.value + '"'); }) : []);
      out.push(linesHtml("gi", lines.gi.length));
    } else if (lo) {
      out.push(fileHead("f-gi", "gameinfo.gi", lo.name + ", applied by Sigil"));
      out.push('<p class="cb-file__where">On GameBanana only. Sigil applies it.</p>' +
        '<p class="cb-acts"><a class="cb-btn" href="' + h(lo.link) + '" rel="noopener">Open on GameBanana</a></p>');
    } else {
      out.push(fileHead("f-gi", "gameinfo.gi", "No config picked"));
    }
    out.push("</section>");

    // video.txt
    if (c && c.video.length) {
      var set = c.video[Math.min(S.perf.video, c.video.length - 1)];
      out.push('<section class="cb-file" aria-labelledby="f-video">' + fileHead("f-video", "video.txt", plural(set.settings.length, "video setting") + (c.video.length > 1 ? ", " + set.label.toLowerCase() : "")) +
        '<p class="cb-file__where">In <code>Steam/userdata/&lt;your id&gt;/1422450/local/cfg/</code>. The game rewrites it when you change a graphics setting.</p>');
      out.push(dropHtml("video", videoFile, "Choose your video.txt", ".txt"));
      if (videoFile) {
        if (!P.looksLikeVideo(videoFile.text)) out.push('<p class="cb-file__status is-bad" role="status">This is not Deadlock\'s video.txt.</p>');
        else {
          try {
            var v = P.applyVideo(videoFile.text, set.settings);
            out.push('<p class="cb-file__status" role="status">' + h(plural(v.written, "value") + " change.") + "</p>" +
              '<p class="cb-acts">' + btn('data-dl="video"', "dl-video", "Download patched video.txt") +
              '<button type="button" class="linkbtn" id="dl-video-orig" data-dl="video-orig">Download your original</button></p>');
          } catch (err) {
            out.push('<p class="cb-file__status is-bad" role="status">' + h(err.message) + "</p>");
          }
        }
      }
      lines.video = set.settings.map(function (kv) { return kv[0] + " " + kv[1]; });
      out.push(linesHtml("video", lines.video.length) + "</section>");
    }

    // autoexec.cfg
    if (hasAutoexec()) {
      lines.auto = ourLines().concat(xhChanged() ? X.commands(S.xh) : []);
      out.push('<section class="cb-file" aria-labelledby="f-auto">' + fileHead("f-auto", "autoexec.cfg", autoexecParts().join(", ")) +
        '<p class="cb-file__where">In <code>steamapps/common/Deadlock/game/citadel/cfg/</code>.</p>' +
        dropHtml("auto", autoexecFile, "Add to your own autoexec.cfg", ".cfg") +
        '<p class="cb-acts">' + btn('data-dl="auto"', "dl-auto", "Download autoexec.cfg") +
        '<button type="button" class="linkbtn" id="copy-auto" data-copy="auto">Copy</button></p>' +
        linesHtml("auto", lines.auto.length) + "</section>");
    } else missing.push(["autoexec.cfg", "crosshair"]);

    // launch options
    var launch = launchText();
    if (launch) {
      out.push('<section class="cb-file" aria-labelledby="f-launch">' + fileHead("f-launch", "Launch options", "Steam, Deadlock, Properties, Launch Options") +
        '<pre class="cb-pre"><code data-lines="launch"></code></pre>' +
        '<p class="cb-acts"><button type="button" class="cb-btn" id="copy-launch" data-copy="launch">Copy</button></p></section>');
      lines.launch = [launch];
    } else missing.push(["launch options", "settings"]);

    if (missing.length) {
      out.push('<p class="cb-note cb-file__missing">Not in this build: ' + missing.map(function (m) {
        return '<button type="button" class="linkbtn" id="miss-' + m[1] + '" data-go="' + m[1] + '">' + h(m[0]) + "</button>";
      }).join(", ") + ".</p>");
    }
    out.push('<section class="cb-file cb-file--share" aria-labelledby="f-share">' + fileHead("f-share", "Share this build", "One link holds it all.") +
      '<p class="cb-acts"><button type="button" class="cb-btn" id="files-share" data-copy="share">Copy share link</button></p></section>');

    redraw(function () {
      filesMount.innerHTML = out.join("");
      // The lines hold values a link may have set: they go in as text.
      Object.keys(lines).forEach(function (k) {
        var code = $('[data-lines="' + k + '"]', filesMount);
        if (code) code.textContent = lines[k].join("\n");
      });
    });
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
      if (S.tab === "pack") renderBuild();
      say(file.name + " read.");
    };
    reader.readAsText(file);
  }

  function wireFiles() {
    track(filesMount, "data-lines-for", function (k, open) { filesOpen[k] = open; });
    filesMount.addEventListener("change", function (e) {
      var t = e.target;
      if (t.matches("[data-file]")) readFile(t.getAttribute("data-file"), t.files && t.files[0]);
    });
    ["dragover", "dragenter"].forEach(function (type) {
      filesMount.addEventListener(type, function (e) {
        var zone = e.target.closest && e.target.closest("[data-drop]");
        if (!zone) return;
        e.preventDefault();
        zone.classList.add("is-over");
      });
    });
    filesMount.addEventListener("dragleave", function (e) {
      var zone = e.target.closest && e.target.closest("[data-drop]");
      if (zone) zone.classList.remove("is-over");
    });
    filesMount.addEventListener("drop", function (e) {
      var zone = e.target.closest && e.target.closest("[data-drop]");
      if (!zone) return;
      e.preventDefault();
      readFile(zone.getAttribute("data-drop"), e.dataTransfer.files && e.dataTransfer.files[0]);
    });
    filesMount.addEventListener("click", function (e) {
      var t = e.target.closest("button");
      if (!t) return;
      var c = currentConfig();
      var dl = t.getAttribute("data-dl");
      try {
        if (dl === "gi") download("gameinfo.gi", P.applyText(gameinfoFile.text, c, gameinfoOptions(c)).text);
        else if (dl === "gi-orig") download("gameinfo.gi.original", gameinfoFile.text);
        else if (dl === "gi-stock") download("gameinfo.gi", P.removeText(gameinfoFile.text));
        else if (dl === "txt") download(c.id + "-settings.txt", exportText(c));
        else if (dl === "video") download("video.txt", P.applyVideo(videoFile.text, c.video[Math.min(S.perf.video, c.video.length - 1)].settings).text);
        else if (dl === "video-orig") download("video.txt.original", videoFile.text);
        else if (dl === "auto") download("autoexec.cfg", autoexecText());
      } catch (err) {
        say(err.message);
      }
      var cp = t.getAttribute("data-copy");
      if (cp === "auto") copy(autoexecText(), t);
      else if (cp === "launch") copy(launchText(), t);
    });
  }

  // ---------------------------------------------------------------- steps in their own files

  // Binds, Settings and FOV, HUD and Server live in their own scripts and register here. Each gets
  // its mount once the data (and Valve's convar list) is in.
  var modules = {};
  var modulesReady = false;
  function mountModule(id) {
    var mount = $('[data-mount="' + id + '"]', root);
    if (mount && modules[id]) modules[id].render(mount);
  }
  // Something in the build changed: the summary, the bar and the address follow.
  function changed() {
    if (S.tab === "pack") renderPackView();
    renderBuild();
    renderBar();
    if (S.tab === "files") renderFiles();
    writeHash();
  }

  // Pack mode's rows (configs-pack-view.js), once the data is in.
  var PV = null;
  var packMount = null;
  function renderPackView() {
    PV = PV || window.SigilPackView || null;
    if (!PV || !packMount || !PM) return;
    redraw(function () { PV.render(packMount); });
  }
  window.SigilBuilder = {
    autoexecText: function () { return autoexecText(); },
    suggestions: function () { return suggestions.slice(); },
    launchText: function () { return launchText(); },
    register: function (id, mod) {
      if (id === "pack") {
        PV = mod;
        if (PM && S.tab === "pack") { renderPackView(); renderBuild(); renderBar(); }
        return;
      }
      modules[id] = mod;
      if (modulesReady) mountModule(id);
    },
    // Pack mode (configs-pack-view.js).
    pack: {
      model: function () { return PM; },
      state: function () { return S.pack; },
      result: function () { return packRes || syncPack(); },
      setRow: setPackRow,
      setBase: setPackBase,
      using: function () { return usingPack(); },
      complock: function () { return D.complock; }
    },
    bundle: function () { return bundle(); },
    packLine: function (b) { return packLine(b); },
    downloadZip: function () { downloadZip(); },
    handoffHtml: function () { return handoffHtml(); },
    dropHtml: function (kind, label, accept) { return dropHtml(kind, kind === "gi" ? gameinfoFile : null, label, accept); },
    gameinfoFile: function () { return gameinfoFile; },
    fileStatus: function (f) { return fileStatus(f); },
    readFile: function (kind, file) { readFile(kind, file); },
    shareLink: function () { return shareLink(); },
    go: function (where) { go(where); },
    fmtBytes: fmtBytes,
    bytes: bytes,
    tipText: function (key) { return tipText(key); },
    autoexecParts: function () { return autoexecParts(); },
    S: S,
    D: D,
    C: C,
    fact: fact,
    h: h,
    $: $,
    $$: $$,
    say: say,
    copy: copy,
    download: download,
    plural: plural,
    changed: changed,
    redraw: redraw,
    soon: soon,
    domId: domId,
    creditLines: function () { return creditLines(); },
    // What the build's gameinfo.gi writes (the config, its switches and the visitor's edits):
    // key -> value, empty without a config.
    configValues: function () {
      var out = Object.create(null);
      var c = currentConfig();
      if (c) buildFacts(c).eff.forEach(function (kv) { out[kv[0]] = kv[1]; });
      return out;
    },
    configName: function () { var c = currentConfig(); return c ? c.name : ""; },
    media: media,
    showcase: function () { return D.showcase; },
    guard: G
  };

  // ---------------------------------------------------------------- start

  function load(path) {
    return fetch(path, { credentials: "omit" }).then(function (r) {
      if (!r.ok) throw new Error(path + " " + r.status);
      return r.json();
    });
  }

  function failed() {
    root.classList.add("is-ready");
    root.classList.add("is-failed");
    var html = '<div class="cb-blank" role="alert"><p class="cb-blank__title">The config data did not load</p>' +
      '<p class="cb-note">Check your connection and load the page again.</p>' +
      '<p><button type="button" class="cb-btn" data-reload>Reload</button></p></div>';
    $$(".cb-panel .cb-mount", root).forEach(function (m) { m.innerHTML = html; });
    if (buildMount) buildMount.innerHTML = '<p class="cb-note">Nothing to build yet.</p>';
    say("The config data did not load. Reload the page to try again.");
  }

  function wireRoot() {
    root.addEventListener("click", function (e) {
      var t = e.target.closest("[data-go], [data-copy='share'], [data-zip], [data-sheet-open], [data-sheet-close], [data-reload], .cb-step");
      if (!t || !root.contains(t)) return;
      if (t.hasAttribute("data-zip")) { downloadZip(); return; }
      if (t.classList.contains("cb-step")) { e.preventDefault(); showStep(t.getAttribute("data-step"), { push: true, animate: e.detail !== 0 }); return; }
      if (t.hasAttribute("data-reload")) { location.reload(); return; }
      if (t.hasAttribute("data-sheet-open")) { if (sheetOpen) closeSheet(true); else openSheet(); return; }
      if (t.hasAttribute("data-sheet-close")) { closeSheet(true); return; }
      if (t.getAttribute("data-copy") === "share") { copy(shareLink(), t); return; }
      if (t.hasAttribute("data-go")) { e.preventDefault(); go(t.getAttribute("data-go"), e); }
    });
    root.addEventListener("change", function (e) {
      var t = e.target;
      if (t.matches("[data-mode]")) showStep(t.value === "server" ? "server" : t.value === "pack" ? "pack" : playerStep, { push: true });
      else if (t.matches("[data-step-pick]")) showStep(t.value, { push: true });
    });
    // Arrow keys walk the stepper.
    $(".cb-steps", root).addEventListener("keydown", function (e) {
      var a = e.target.closest(".cb-step");
      if (!a || (e.key !== "ArrowRight" && e.key !== "ArrowLeft" && e.key !== "Home" && e.key !== "End")) return;
      var all = $$(".cb-step", root);
      var i = all.indexOf(a);
      var to = e.key === "ArrowRight" ? all[i + 1] : e.key === "ArrowLeft" ? all[i - 1] : e.key === "Home" ? all[0] : all[all.length - 1];
      if (to) { e.preventDefault(); to.focus(); }
    });
  }

  function skeleton() {
    var card = '<div class="cb-skel"><span></span><span></span><span></span></div>';
    return '<div class="cb-cfgs" aria-hidden="true">' + card + card + card + card + '</div><p class="vh">Loading the configs.</p>';
  }

  function start() {
    readHash();
    history.replaceState({ cb: 1 }, "", location.href);
    root.classList.add("is-live");
    perfMount = $('[data-mount="performance"]', root);
    packMount = $('[data-mount="pack"]', root);
    tuneMount = $('[data-mount="tune"]', root);
    xhMount = $('[data-mount="crosshair"]', root);
    filesMount = $('[data-mount="files"]', root);
    buildMount = $('[data-mount="build"]', root);
    noticeMount = $('[data-mount="notice"]', root);
    modeMount = $('[data-mount="mode"]', root);
    pickMount = $('[data-mount="steps"]', root);
    navMount = $('[data-mount="nav"]', root);
    barMount = $('[data-mount="bar"]', root);
    perfMount.innerHTML = skeleton();
    if (packMount) packMount.innerHTML = '<div class="pk-skel" aria-hidden="true"><span></span><span></span><span></span><span></span></div><p class="vh">Loading the pack.</p>';
    filesMount.innerHTML = "";
    C.watch(root);
    wireRoot();
    renderBuild();
    showStep(S.tab);
    Promise.all([
      load("/data/configs/perf.json"),
      X ? load("/data/configs/crosshairs.json").catch(function () { return { crosshairs: [] }; }) : Promise.resolve({ crosshairs: [] }),
      // Media is optional: without the manifest every card is drawn without it.
      SC ? load("/data/showcase.json").catch(function () { return null; }) : Promise.resolve(null),
      // Pack mode: without its data the page opens in Advanced.
      SP ? load("/data/configs/pack.json").catch(function () { return null; }) : Promise.resolve(null),
      SP ? load("/data/configs/complock.json").catch(function () { return null; }) : Promise.resolve(null)
    ]).then(function (res) {
      D.perf = res[0];
      D.pack = res[3];
      D.complock = res[4];
      if (D.complock && D.complock.config && !configById(D.complock.config.id)) D.perf.configs.push(D.complock.config);
      if (SP && D.pack) PM = SP.model(D.pack, D.complock, D.perf.configs);
      if (!PM && S.tab === "pack") S.tab = "performance";
      D.showcase = SC && res[2] ? SC.parse(res[2]) : null;
      if (D.showcase && D.showcase.dropped.length && window.console) console.warn("showcase.json: left out " + D.showcase.dropped.join("; "));
      stockValues = D.perf.stockConvars || {};
      D.crosshairs = (res[1].crosshairs || []).slice(0, 24);
      D.xhPresets = X ? X.presets() : [];
      if (!S.perf.id || (!configById(S.perf.id) && !linkOnlyById(S.perf.id))) S.perf.id = PM && S.tab === "pack" ? packId() : D.perf.defaultId;
      wirePerf();
      wireTune();
      wireFiles();
      wireNotice();
      renderPerf();
      if (xhMount && X) { wireXh(); renderXh(); }
      if (S.tab === "pack") showStep("pack");
      renderBuild();
      return Promise.all([load("/data/configs/convars.json"), load("/data/configs/commands.json")]);
    }).then(function (lists) {
      D.convars = lists[0].convars || {};
      D.commands = lists[1].commands || {};
      dataReady = true;
      if (pendingLink) {
        applyLink();
        renderPerf();
        if (xhMount && X) renderXh();
      }
      modulesReady = true;
      Object.keys(modules).forEach(mountModule);
      renderBuild();
      showStep(S.tab);
      root.classList.add("is-ready");
    }).catch(function (err) {
      if (window.console) console.error(err);
      failed();
    });
    // An address typed or pasted into this tab: a new build to load. Going back and forward
    // through the steps (entries this page made) only changes the step.
    window.addEventListener("popstate", function (e) {
      if (!e.state || !e.state.cb) return;
      var hash = location.hash.replace(/^#/, "");
      var at = hash.indexOf("~");
      var tab = at === -1 ? hash : hash.slice(0, at);
      showStep(TABS.indexOf(tab) !== -1 ? tab : "pack");
    });
    window.addEventListener("hashchange", function () {
      if (history.state && history.state.cb) return;
      history.replaceState({ cb: 1 }, "", location.href);
      if (readHash() && dataReady) {
        applyLink();
        renderPerf();
        if (xhMount && X) renderXh();
        if (modulesReady) Object.keys(modules).forEach(mountModule);
        renderBuild();
      }
      showStep(S.tab);
    });
    window.addEventListener("resize", function () {
      if (xhMount && S.tab === "crosshair" && D.perf) drawXh();
      // The sheet belongs to the narrow layout only.
      if (sheetOpen && window.innerWidth >= 1000) closeSheet(false);
    });
  }

  start();
})();
