// sigilmods.app/deadlock-config: the config builder. Plain script, no framework. Reads the site's
// own data files (site/data/configs/*.json); files the visitor picks are read in the browser and
// never sent anywhere. The whole build lives in the address's hash, so a link shares it.
(function () {
  "use strict";

  var root = document.querySelector(".cb");
  if (!root || !window.SigilPatch || !window.SigilGuard) return;
  var P = window.SigilPatch;
  var G = window.SigilGuard;
  var X = window.SigilCrosshair;

  var SITE = "https://sigilmods.app/deadlock-config";
  var GROUPS = [["light", "Light"], ["balanced", "Balanced"], ["maxfps", "Max FPS"], ["potato", "Potato"]];
  var TABS = Array.prototype.map.call(root.querySelectorAll(".cb-tab"), function (a) { return a.id.slice(2); });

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

  function download(name, text) {
    var blob = new Blob([text], { type: "application/octet-stream" });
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
  live.className = "cb-sr";
  live.setAttribute("aria-live", "polite");
  root.appendChild(live);
  function say(text) { live.textContent = ""; setTimeout(function () { live.textContent = text; }, 30); }

  // ---------------------------------------------------------------- data

  var D = { perf: null, convars: {}, commands: {}, crosshairs: [] };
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
    tab: "performance",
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

  function shareState() {
    var o = {};
    var p = S.perf;
    var custom = Object.keys(p.edits).length || p.off.length || p.on.length || !p.engine || p.video;
    if (p.id && (custom || !D.perf || p.id !== D.perf.defaultId)) {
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
    linkReport = { dropped: res.dropped };
  }

  var writing = 0;
  function writeHash() {
    clearTimeout(writing);
    writing = setTimeout(function () {
      var link = shareLink();
      var hash = link.slice(link.indexOf("#"));
      var at = hash.indexOf("~");
      lastCode = at === -1 ? null : hash.slice(at + 1);
      if (location.hash !== hash) history.replaceState(null, "", hash);
    }, 150);
  }

  // ---------------------------------------------------------------- tabs

  function showTab(tab, focus) {
    S.tab = tab;
    $$(".cb-tab", root).forEach(function (a) {
      var on = a.id === "t-" + tab;
      a.setAttribute("aria-selected", on ? "true" : "false");
      a.tabIndex = on ? 0 : -1;
    });
    $$(".cb-panel", root).forEach(function (p) { p.hidden = p.id !== "p-" + tab; });
    if (focus) $("#t-" + tab).focus();
    writeHash();
  }

  function wireTabs() {
    var tabs = $$(".cb-tab", root);
    tabs.forEach(function (a, i) {
      a.addEventListener("click", function (e) { e.preventDefault(); showTab(a.id.slice(2)); });
      a.addEventListener("keydown", function (e) {
        var to = null;
        if (e.key === "ArrowRight") to = tabs[(i + 1) % tabs.length];
        else if (e.key === "ArrowLeft") to = tabs[(i - 1 + tabs.length) % tabs.length];
        else if (e.key === "Home") to = tabs[0];
        else if (e.key === "End") to = tabs[tabs.length - 1];
        if (to) { e.preventDefault(); showTab(to.id.slice(2), true); }
      });
    });
  }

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

  // ---------------------------------------------------------------- performance: rendering

  var perfMount = null;
  var openAreas = {};      // area -> open, once the visitor opened or closed it
  var gameinfoFile = null;   // { name, text }
  var videoFile = null;      // { name, text }

  function metaLine(c) {
    var parts = [];
    // A config without a stated version is known by its commit.
    if (/^[0-9a-f]{7,40}$/.test(c.version)) parts.push("commit " + c.version.slice(0, 7));
    else if (c.version) parts.push("v" + c.version.replace(/^v/, ""));
    if (c.date) parts.push(c.date);
    parts.push(c.source.license);
    return parts.join(" · ");
  }

  function pickerHtml() {
    var cfgs = D.perf.configs.slice();
    var out = ['<div class="cb-pick" role="radiogroup" aria-label="Start from">'];
    var row = function (c, linkOnly) {
      var on = S.perf.id === c.id;
      return '<button type="button" class="cb-pick__row' + (on ? " is-on" : "") + '" role="radio" aria-checked="' + on + '" data-pick="' + h(c.id) + '">' +
        '<span class="cb-pick__name">' + h(c.name) + (c.featured ? ' <span class="cb-chip">This site\'s config</span>' : "") +
        (c.testing ? ' <span class="cb-chip">Testing</span>' : "") + "</span>" +
        '<span class="cb-pick__meta">' + h(c.author) + (linkOnly ? " · GameBanana" : " · " + h(metaLine(c))) + "</span></button>";
    };
    var featured = cfgs.filter(function (c) { return c.featured; });
    featured.forEach(function (c) {
      out.push('<div class="cb-pick__group"><p class="cb-pick__head">Featured</p>' + row(c) + "</div>");
    });
    GROUPS.forEach(function (g) {
      var list = cfgs.filter(function (c) { return c.group === g[0] && !c.featured; });
      var links = D.perf.linkOnly.filter(function (c) { return c.group === g[0]; });
      if (!list.length && !links.length) return;
      var blurb = (D.perf.groups.filter(function (x) { return x.id === g[0]; })[0] || {}).blurb || "";
      out.push('<div class="cb-pick__group"><p class="cb-pick__head">' + h(g[1]) + ' <span>' + h(blurb) + "</span></p>");
      list.forEach(function (c) { out.push(row(c)); });
      links.forEach(function (c) { out.push(row(c, true)); });
      out.push("</div>");
    });
    out.push("</div>");
    return out.join("");
  }

  function linkOnlyHtml(c) {
    return '<div class="cb-card">' +
      '<h3 class="cb-card__title">' + h(c.name) + ' <span class="cb-card__by">by ' + h(c.author) + "</span></h3>" +
      '<p class="cb-card__note">' + h(c.note) + "</p>" +
      '<p class="cb-card__note">Hosted on GameBanana without a licence that allows copying it, so its settings are not shown here. Sigil downloads it from GameBanana on your PC, shows you the file and applies it.</p>' +
      '<p class="cb-card__acts"><a class="btn btn--small" href="' + h(c.link) + '" rel="noopener">Open on GameBanana</a>' +
      '<a class="textlink" href="#get-sigil">Apply it with Sigil</a></p></div>';
  }

  function headerHtml(c, q) {
    var credit = c.basedOn ? '<p class="cb-card__note">Built on ' + h(c.basedOn.join(", ")) + ".</p>" : "";
    return '<div class="cb-card">' +
      '<h3 class="cb-card__title">' + h(c.name) + ' <span class="cb-card__by">by ' + h(c.author) + "</span></h3>" +
      '<p class="cb-card__note">' + h(c.note) + "</p>" + credit +
      '<p class="cb-card__facts"><span>' + h(metaLine(c)) + '</span><a class="textlink" href="' + h(c.link) + '" rel="noopener">Source</a>' +
      (c.source.license === "GPL-3.0" ? '<a class="textlink" href="https://www.gnu.org/licenses/gpl-3.0.html" rel="noopener">GPL-3.0</a>' : "") + "</p>" +
      '<p class="cb-summary" data-summary></p></div>';
  }

  function summaryText(c) {
    var options = gameinfoOptions(c);
    var eff = effective(c, options);
    var values = {};
    eff.forEach(function (kv) { values[kv[0]] = kv[1]; });
    var q = quality(function (k) { return has(values, k) ? values[k] : null; });
    var edits = Object.keys(S.perf.edits).length;
    var engine = S.perf.engine ? c.sectionOps.length : 0;
    return "Writes " + plural(eff.length + engine, "setting") + (edits ? ", " + plural(edits, "of yours", "of yours") : "") +
      ". Group: " + groupLabel(q.group) + ". " + q.line;
  }

  function controlsHtml(c) {
    var cmp = ['<option value="">Compare with</option>'];
    D.perf.configs.forEach(function (o) { if (o.id !== c.id) cmp.push('<option value="' + h(o.id) + '"' + (S.cmp === o.id ? " selected" : "") + ">" + h(o.name) + "</option>"); });
    return '<div class="cb-tools">' +
      '<label class="cb-field"><span>Find</span><input type="search" class="cb-input" data-filter placeholder="shadow, farz, particle" value="' + h(S.filter || "") + '" autocomplete="off" spellcheck="false"></label>' +
      '<label class="cb-field"><span>Show</span><select class="cb-input" data-show>' +
      '<option value="config">All it writes</option><option value="changed">Differs from stock</option><option value="mine">Your changes</option></select></label>' +
      '<label class="cb-field"><span>Compare</span><select class="cb-input" data-cmp>' + cmp.join("") + "</select></label>" +
      "</div>";
  }

  function tableHtml(c) {
    var options = optionsFor(c);
    var other = S.cmp ? configById(S.cmp) : null;
    var otherValues = {};
    if (other) effective(other, optionsForOther(other)).forEach(function (kv) { otherValues[kv[0]] = kv[1]; });
    var rows = rowsFor(c, options);
    if (other) Object.keys(otherValues).forEach(function (k) {
      if (!rows.some(function (r) { return r.key === k; })) rows.push({ key: k, value: null, kind: "other", area: areaOf(k) });
    });
    var filter = (S.filter || "").trim().toLowerCase();
    var show = S.show || "config";
    var byArea = {};
    var shown = 0;
    rows.forEach(function (r) {
      var mine = has(S.perf.edits, r.key) ? S.perf.edits[r.key] : null;
      var writes = r.kind === "switch" ? r.on : r.kind !== "other";
      var value = mine != null ? mine : r.value;
      if (filter && r.key.toLowerCase().indexOf(filter) === -1) return;
      if (show === "mine" && mine == null) return;
      if (show === "changed" && (!writes || sameNumber(value, stockOf(r.key)))) return;
      if (other && show !== "mine" && sameNumber(r.kind === "switch" && !r.on ? null : value, otherValues[r.key]) && !filter) return;
      (byArea[r.area] = byArea[r.area] || []).push(r);
      shown++;
    });
    var order = AREAS.map(function (a) { return a[0]; }).concat(["other"]);
    var out = [];
    var head = '<div class="cb-row cb-row--head" role="row"><span role="columnheader">Setting</span><span role="columnheader">Stock</span>' +
      '<span role="columnheader">' + h(c.name) + "</span>" + (other ? '<span role="columnheader">' + h(other.name) + "</span>" : "") +
      '<span role="columnheader">Yours</span></div>';
    var first = true;
    order.forEach(function (area) {
      var list = byArea[area];
      if (!list) return;
      // On a phone only the first area starts open: hundreds of stacked rows are a long scroll.
      var open = has(openAreas, area) ? openAreas[area]
        : first || filter || show !== "config" || !window.matchMedia || window.matchMedia("(min-width: 641px)").matches;
      out.push('<details class="cb-area" data-area="' + area + '"' + (open ? " open" : "") + '><summary><span>' + h(AREA_LABEL[area]) + '</span><span class="cb-area__n">' + list.length + "</span></summary>");
      out.push('<div class="cb-rows' + (other ? " cb-rows--cmp" : "") + (first ? "" : " cb-rows--nohead") + '" role="table" aria-label="' + h(AREA_LABEL[area]) + '">' + head);
      first = false;
      list.forEach(function (r) {
        var f = fact(r.key);
        var stock = stockOf(r.key);
        var mine = has(S.perf.edits, r.key) ? S.perf.edits[r.key] : "";
        var configValue = r.kind === "added" || r.kind === "other" ? "" : r.value;
        var flag = "";
        if (r.kind === "switch") flag = '<label class="cb-switch"><input type="checkbox" data-opt="' + h(r.key) + '"' + (r.on ? " checked" : "") + "> " + h(r.group) + "</label>";
        else if (f && !f.gi) flag = '<span class="cb-flag" title="Valve\'s list says the game ignores this one in gameinfo.gi">ignored by the game</span>';
        else if (!f) flag = '<span class="cb-flag">not in the game\'s list</span>';
        var differs = !sameNumber(mine || configValue, stock);
        out.push('<div class="cb-row' + (mine !== "" ? " is-mine" : "") + '" role="row">' +
          '<span role="cell" class="cb-row__key"><button type="button" class="cb-key" data-key="' + h(r.key) + '">' + h(r.key) + "</button>" + flag + "</span>" +
          '<span role="cell" class="cb-val" data-label="Stock">' + h(stock == null ? "" : stock) + "</span>" +
          '<span role="cell" class="cb-val' + (differs && configValue !== "" ? " is-diff" : "") + '" data-label="' + h(c.name) + '">' + h(configValue) + "</span>" +
          (other ? '<span role="cell" class="cb-val" data-label="' + h(other.name) + '">' + h(has(otherValues, r.key) ? otherValues[r.key] : "") + "</span>" : "") +
          '<span role="cell" class="cb-row__mine"><input class="cb-input cb-input--val" data-edit="' + h(r.key) + '" value="' + h(mine) + '" placeholder="' + h(configValue || stock || "") + '" aria-label="Your value for ' + h(r.key) + '" autocomplete="off" spellcheck="false">' +
          (mine !== "" ? '<button type="button" class="cb-undo" data-undo="' + h(r.key) + '" aria-label="Undo your value for ' + h(r.key) + '">Undo</button>' : "") +
          "</span></div>");
      });
      out.push("</div></details>");
    });
    if (!shown) out.push('<p class="note cb-empty">No settings match.</p>');
    return out.join("");
  }

  function optionsForOther(other) {
    return { optIns: other.optIns.filter(function (o) { return o.on; }).map(function (o) { return o.key; }), engine: true, edits: {} };
  }

  function extrasHtml(c) {
    var out = [];
    out.push('<div class="cb-add"><label class="cb-field"><span>Add a setting</span><input class="cb-input" data-add list="cb-all" placeholder="r_farz" autocomplete="off" spellcheck="false"></label>' +
      '<label class="cb-field"><span>Value</span><input class="cb-input cb-input--val" data-add-value autocomplete="off" spellcheck="false"></label>' +
      '<button type="button" class="btn btn--small cb-btn2" data-add-go>Add</button><datalist id="cb-all"></datalist></div>');
    if (c.sectionOps.length) {
      out.push('<details class="cb-area"><summary><span>Engine sections</span><span class="cb-area__n">' + c.sectionOps.length + "</span></summary>" +
        '<label class="cb-switch cb-switch--block"><input type="checkbox" data-engine' + (S.perf.engine ? " checked" : "") + "> Write the author's engine section edits</label><ul class=\"cb-list\">" +
        c.sectionOps.map(function (op) {
          return "<li><code>" + h(op.path.join(" > ") + " > " + op.key) + "</code> " + (op.remove ? "commented out" : h(op.value)) + "</li>";
        }).join("") + "</ul></details>");
    }
    if (c.video.length) {
      var set = c.video[Math.min(S.perf.video, c.video.length - 1)];
      out.push('<details class="cb-area"><summary><span>Video settings (video.txt)</span><span class="cb-area__n">' + set.settings.length + "</span></summary>" +
        (c.video.length > 1 ? '<label class="cb-field"><span>Variant</span><select class="cb-input" data-video>' +
          c.video.map(function (v, i) { return '<option value="' + i + '"' + (i === S.perf.video ? " selected" : "") + ">" + h(v.label) + "</option>"; }).join("") + "</select></label>" : "") +
        '<ul class="cb-list">' + set.settings.map(function (kv) { return "<li><code>" + h(kv[0]) + "</code> " + h(kv[1]) + "</li>"; }).join("") + "</ul></details>");
    }
    var held = c.held.concat(c.ignored.map(function (k) { return { key: k, reason: "Valve's list says the game ignores this one in gameinfo.gi; Sigil leaves it out too." }; }));
    var heldOnly = c.held;
    if (heldOnly.length) {
      out.push('<details class="cb-area"><summary><span>Not written</span><span class="cb-area__n">' + heldOnly.length + "</span></summary><ul class=\"cb-list\">" +
        heldOnly.map(function (x) { return "<li><code>" + h(x.key) + "</code> " + h(x.reason) + "</li>"; }).join("") + "</ul></details>");
    }
    void held;
    return out.join("");
  }

  function renderPerf() {
    if (!perfMount || !D.perf) return;
    var c = currentConfig();
    var lo = c ? null : linkOnlyById(S.perf.id);
    var html = ['<div class="cb-perf">', '<div class="cb-perf__pick">', pickerHtml(), "</div>", '<div class="cb-perf__main">'];
    if (lo) html.push(linkOnlyHtml(lo));
    else if (c) {
      html.push(headerHtml(c), controlsHtml(c), '<div data-table>' + tableHtml(c) + "</div>", extrasHtml(c));
    }
    html.push("</div></div>");
    perfMount.innerHTML = html.join("");
    if (c) {
      var show = $("[data-show]", perfMount);
      if (show) show.value = S.show || "config";
      $("[data-summary]", perfMount).textContent = summaryText(c);
      fillDatalist();
    }
    renderBuild();
  }

  function refreshTable() {
    var c = currentConfig();
    if (!c) return;
    var table = $("[data-table]", perfMount);
    var focus = document.activeElement && document.activeElement.getAttribute && document.activeElement.getAttribute("data-edit");
    table.innerHTML = tableHtml(c);
    $("[data-summary]", perfMount).textContent = summaryText(c);
    if (focus) {
      var again = $('[data-edit="' + CSS.escape(focus) + '"]', table);
      if (again) { again.focus(); var v = again.value; again.setSelectionRange(v.length, v.length); }
    }
    renderBuild();
    writeHash();
  }

  function fillDatalist() {
    var list = $("#cb-all");
    if (!list || list.childElementCount) return;
    var keys = Object.keys(D.convars).filter(function (k) { var f = D.convars[k]; return f[5] && !/(^| )cheat( |$)/.test(f[4]); }).sort();
    list.innerHTML = keys.map(function (k) { return '<option value="' + h(k) + '">'; }).join("");
  }

  function pick(id) {
    if (S.perf.id === id) return;
    S.perf = { id: id, edits: S.perf.edits, off: [], on: [], engine: true, video: 0 };
    suggestions = [];
    if (S.cmp === id) S.cmp = "";
    renderPerf();
    writeHash();
    var c = configById(id) || linkOnlyById(id);
    if (c) say(c.name + " selected.");
  }

  function wirePerf() {
    perfMount.addEventListener("toggle", function (e) {
      var area = e.target.getAttribute && e.target.getAttribute("data-area");
      if (area) openAreas[area] = e.target.open;
    }, true);
    perfMount.addEventListener("click", function (e) {
      var t = e.target;
      var row = t.closest("[data-pick]");
      if (row) { pick(row.getAttribute("data-pick")); return; }
      var undo = t.closest("[data-undo]");
      if (undo) {
        delete S.perf.edits[undo.getAttribute("data-undo")];
        refreshTable();
        say("Undone.");
        return;
      }
      if (t.closest("[data-add-go]")) addSetting();
    });
    perfMount.addEventListener("keydown", function (e) {
      var row = e.target.closest && e.target.closest("[data-pick]");
      if (row && (e.key === "ArrowDown" || e.key === "ArrowUp")) {
        var rows = $$("[data-pick]", perfMount);
        var i = rows.indexOf(row) + (e.key === "ArrowDown" ? 1 : -1);
        if (rows[i]) { e.preventDefault(); rows[i].focus(); }
      }
      if (e.target.matches("[data-add], [data-add-value]") && e.key === "Enter") { e.preventDefault(); addSetting(); }
    });
    perfMount.addEventListener("input", function (e) {
      var t = e.target;
      if (t.matches("[data-filter]")) { S.filter = t.value; refreshTable(); }
    });
    perfMount.addEventListener("change", function (e) {
      var t = e.target;
      if (t.matches("[data-show]")) { S.show = t.value; refreshTable(); }
      else if (t.matches("[data-cmp]")) { S.cmp = t.value; refreshTable(); }
      else if (t.matches("[data-edit]")) setEdit(t.getAttribute("data-edit"), t.value, t);
      else if (t.matches("[data-opt]")) {
        var key = t.getAttribute("data-opt");
        var c = currentConfig();
        var def = c.optIns.filter(function (o) { return o.key === key; })[0];
        S.perf.off = S.perf.off.filter(function (k) { return k !== key; });
        S.perf.on = S.perf.on.filter(function (k) { return k !== key; });
        if (t.checked && !def.on) S.perf.on.push(key);
        if (!t.checked && def.on) S.perf.off.push(key);
        refreshTable();
      } else if (t.matches("[data-engine]")) { S.perf.engine = t.checked; refreshTable(); }
      else if (t.matches("[data-video]")) { S.perf.video = Number(t.value) || 0; renderPerf(); writeHash(); }
    });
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

  function addSetting() {
    var k = $("[data-add]", perfMount), v = $("[data-add-value]", perfMount);
    var key = k.value.trim(), value = v.value.trim();
    if (!key) { k.focus(); return; }
    if (!value) { var f = fact(key); value = f ? f.d : ""; }
    if (!P.isValidEdit(key, value)) { say("Use a setting name and a value without quotes or braces."); return; }
    S.perf.edits[key] = value;
    typed[key] = true;
    k.value = ""; v.value = "";
    S.show = "config";
    refreshTable();
    say(key + " added.");
  }

  // ---------------------------------------------------------------- crosshair

  var xhMount = null;
  var XH_GROUPS = [
    ["Lines", [["pipGap", "Gap"], ["pipHeight", "Length"], ["pipWidth", "Thickness"], ["pipOpacity", "Opacity"], ["pipGapStatic", "Fixed gap (does not spread)"]]],
    ["Line outline", [["pipOutlineBorder", "Thickness"], ["pipOutlineGap", "Gap"], ["pipOutlineOpacity", "Opacity"]]],
    ["Dot", [["dotSize", "Size"], ["dotOpacity", "Opacity"], ["dotOutlineBorder", "Outline thickness"], ["dotOutlineGap", "Outline gap"], ["dotOutlineOpacity", "Outline opacity"]]],
    ["Hero crosshairs", [["disableHeroSpecificCrosshairs", "Use this crosshair on every hero"]]]
  ];
  var xhScale = 1;
  var xhBg = "dark";
  var xhZoom = 3;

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
      return '<label class="cb-switch cb-switch--block"><input type="checkbox" id="' + id + '" data-xh="' + name + '"' + (v ? " checked" : "") + "> " + h(label) + "</label>";
    }
    var step = f[2] === "opacity" ? "0.05" : "1";
    return '<div class="cb-slider"><label for="' + id + '">' + h(label) + '</label>' +
      '<input type="range" id="' + id + '" data-xh="' + name + '" min="' + f[3] + '" max="' + f[4] + '" step="' + step + '" value="' + v + '">' +
      '<input type="number" class="cb-input cb-input--num" data-xh="' + name + '" min="' + f[3] + '" max="' + f[4] + '" step="' + step + '" value="' + v + '" aria-label="' + h(label) + ' value"></div>';
  }

  function renderXh() {
    if (!xhMount || !X) return;
    var presets = (D.xhPresets || []).map(function (p) { return '<button type="button" class="cb-preset" data-xhp="b:' + h(p.id) + '">' + h(p.name) + "</button>"; }).join("");
    var community = D.crosshairs.map(function (p, i) {
      return '<button type="button" class="cb-preset" data-xhp="c:' + i + '"><canvas width="44" height="44" data-mini="' + i + '" aria-hidden="true"></canvas><span>' + h(p.name) + "</span></button>";
    }).join("");
    var groups = XH_GROUPS.map(function (g) {
      return '<fieldset class="cb-fs"><legend>' + h(g[0]) + "</legend>" + g[1].map(function (f) { return xhControl(f[0], f[1]); }).join("") + "</fieldset>";
    }).join("");
    xhMount.innerHTML = '<div class="cb-xh">' +
      '<div class="cb-xh__stage"><canvas class="cb-xh__canvas" width="320" height="320" role="img" aria-label="Crosshair preview"></canvas>' +
      '<div class="cb-xh__opts"><label class="cb-field"><span>Screen</span><select class="cb-input" data-xh-scale><option value="1">1080p</option><option value="1.3333333">1440p</option><option value="2">4K</option></select></label>' +
      '<label class="cb-field"><span>Zoom</span><select class="cb-input" data-xh-zoom><option value="1">Actual size</option><option value="2">2x</option><option value="3">3x</option><option value="4">4x</option></select></label>' +
      '<label class="cb-field"><span>Background</span><select class="cb-input" data-xh-bg><option value="dark">Dark</option><option value="mid">Grey</option><option value="light">Light</option></select></label></div>' +
      '<div><h3 class="cb-sub">Presets</h3><div class="cb-presets">' + presets + "</div></div>" +
      '<div><h3 class="cb-sub">Console line</h3><pre class="cb-pre"><code data-xh-console></code></pre>' +
      '<p class="cb-acts"><button type="button" class="btn btn--small cb-btn2" data-xh-copy>Copy console line</button></p>' +
      '<p class="cb-file__fine">Paste it into the game console to try it now. The autoexec.cfg in Your build keeps it, in the same block Sigil\'s Crosshair page reads.</p></div>' +
      "</div>" +
      '<div class="cb-xh__ctl">' +
      '<fieldset class="cb-fs"><legend>Colour</legend><div class="cb-colours">' +
      '<label class="cb-colour"><span>Crosshair</span><input type="color" data-xh-color="color" value="' + hex(S.xh.colorR, S.xh.colorG, S.xh.colorB) + '"></label>' +
      '<label class="cb-colour"><span>Outline</span><input type="color" data-xh-color="outlineColor" value="' + hex(S.xh.outlineColorR, S.xh.outlineColorG, S.xh.outlineColorB) + '"></label></div></fieldset>' +
      groups + "</div>" +
      (community ? '<div class="cb-xh__presets"><h3 class="cb-sub">Community crosshairs</h3><p class="cb-file__fine">Published by Sigil players, most used first.</p><div class="cb-presets cb-presets--grid">' + community + "</div></div>" : "") +
      "</div>";
    var scaleSel = $("[data-xh-scale]", xhMount);
    scaleSel.value = String(xhScale === 1 ? 1 : xhScale === 2 ? 2 : 1.3333333);
    $("[data-xh-bg]", xhMount).value = xhBg;
    $("[data-xh-zoom]", xhMount).value = String(xhZoom);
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
    if (!canvas) return;
    var ratio = window.devicePixelRatio || 1;
    var css = canvas.clientWidth || 320;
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
    drawXh();
    renderBuild();
    writeHash();
  }

  function wireXh() {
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
        renderBuild();
        writeHash();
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
          renderBuild();
          writeHash();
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

  // ---------------------------------------------------------------- the build panel

  var buildMount = null;

  function fileStatus(f) {
    var state = P.applied(f.text);
    if (state.kind === "foreign") return { ok: false, text: "Grimoire has a performance config in this file. Turn it off there first." };
    if (!P.looksLikeGameinfo(f.text)) return { ok: false, text: "This is not Deadlock's gameinfo.gi. Pick game/citadel/gameinfo.gi." };
    if (state.kind === "config") {
      var c = configById(state.id);
      return { ok: true, text: "Holds " + (c ? c.name : state.id) + " v" + state.version.replace(/^v/, "") + " from Sigil. It is replaced, and the original below is your file as it was.", applied: true };
    }
    return { ok: true, text: "Read: " + f.name + ", " + Math.round(f.text.length / 1024) + " KB, no performance config in it." };
  }

  function exportText(c) {
    var options = gameinfoOptions(c);
    var eff = effective(c, options);
    var lines = ["// Sigil performance settings",
      "// " + c.name + " by " + c.author + (c.version ? ", version " + c.version : ""),
      "// " + c.source.license + ", from " + c.link,
      "// " + eff.length + " settings. Paste into a ConVars section.", ""];
    eff.forEach(function (kv) { lines.push(kv[0] + ' "' + kv[1] + '"'); });
    lines.push("");
    return lines.join("\n");
  }

  function launchText() { return G.launchLine(S.launch); }

  function renderBuild() {
    if (!buildMount || !D.perf) return;
    var c = currentConfig();
    var lo = c ? null : linkOnlyById(S.perf.id);
    var out = [];
    // gameinfo.gi
    out.push('<section class="cb-file" aria-labelledby="f-gi"><h3 id="f-gi" class="cb-file__name">gameinfo.gi</h3>');
    if (c) {
      out.push('<p class="cb-file__what">' + h(summaryText(c)) + "</p>");
      out.push('<p class="cb-file__where"><code>steamapps/common/Deadlock/game/citadel/gameinfo.gi</code></p>');
      out.push(dropHtml("gi", gameinfoFile, "Choose your gameinfo.gi", ".gi"));
      if (gameinfoFile) {
        var st = fileStatus(gameinfoFile);
        out.push('<p class="cb-file__status' + (st.ok ? "" : " is-bad") + '">' + h(st.text) + "</p>");
        if (st.ok) {
          try {
            var patched = P.applyText(gameinfoFile.text, c, gameinfoOptions(c));
            out.push('<p class="cb-acts"><button type="button" class="btn btn--small" data-dl="gi">Download patched gameinfo.gi</button>' +
              '<button type="button" class="cb-link" data-dl="gi-orig">Download your original</button></p>');
            if (patched.skipped.length) out.push('<p class="cb-file__status">' + h(plural(patched.skipped.length, "engine edit") + " found no section in your file and were left out: " + patched.skipped.join(", ")) + "</p>");
          } catch (err) {
            out.push('<p class="cb-file__status is-bad">' + h(err.message) + "</p>");
          }
          if (st.applied) out.push('<p class="cb-acts"><button type="button" class="cb-link" data-dl="gi-stock">Download it without any config</button></p>');
        }
      } else {
        out.push('<p class="cb-acts"><button type="button" class="cb-link" data-dl="txt">Download the settings as text</button></p>');
      }
      out.push('<p class="cb-file__fine">A game update or Steam\'s file check puts Valve\'s copy back. Sigil re-applies it by itself.</p>');
    } else if (lo) {
      out.push('<p class="cb-file__what">' + h(lo.name) + " is applied from GameBanana by Sigil.</p>");
    } else {
      out.push('<p class="cb-file__what">Pick a config on Performance.</p>');
    }
    out.push("</section>");
    // video.txt
    if (c && c.video.length) {
      var set = c.video[Math.min(S.perf.video, c.video.length - 1)];
      out.push('<section class="cb-file" aria-labelledby="f-video"><h3 id="f-video" class="cb-file__name">video.txt</h3>' +
        '<p class="cb-file__what">' + h(plural(set.settings.length, "video setting") + (c.video.length > 1 ? " (" + set.label + ")" : "")) + "</p>" +
        '<p class="cb-file__where"><code>Steam/userdata/&lt;your id&gt;/1422450/local/cfg/video.txt</code></p>');
      out.push(dropHtml("video", videoFile, "Choose your video.txt", ".txt"));
      if (videoFile) {
        if (!P.looksLikeVideo(videoFile.text)) out.push('<p class="cb-file__status is-bad">This is not Deadlock\'s video.txt.</p>');
        else {
          try {
            var v = P.applyVideo(videoFile.text, set.settings);
            out.push('<p class="cb-file__status">' + h(plural(v.written, "value") + " change. Your device lines stay as they are.") + "</p>" +
              '<p class="cb-acts"><button type="button" class="btn btn--small" data-dl="video">Download patched video.txt</button>' +
              '<button type="button" class="cb-link" data-dl="video-orig">Download your original</button></p>');
          } catch (err) {
            out.push('<p class="cb-file__status is-bad">' + h(err.message) + "</p>");
          }
        }
      }
      out.push('<p class="cb-file__fine">The game rewrites this file when you change a graphics setting in game.</p></section>');
    }
    // autoexec.cfg
    if (hasAutoexec()) {
      var parts = [];
      if (xhChanged()) parts.push("crosshair");
      // Counted from the lines the file will hold, after the checks.
      var written = ourLines();
      var bindCount = written.filter(function (l) { return l.indexOf("bind ") === 0; }).length;
      var setCount = written.length - bindCount;
      if (setCount) parts.push(plural(setCount, "setting"));
      if (bindCount) parts.push(plural(bindCount, "bind"));
      out.push('<section class="cb-file" aria-labelledby="f-auto"><h3 id="f-auto" class="cb-file__name">autoexec.cfg</h3>' +
        '<p class="cb-file__what">' + h((function (t) { return t.charAt(0).toUpperCase() + t.slice(1); })(parts.join(", "))) + "</p>" +
        '<p class="cb-file__where"><code>steamapps/common/Deadlock/game/citadel/cfg/autoexec.cfg</code></p>' +
        dropHtml("auto", autoexecFile, "Merge into your autoexec.cfg (optional)", ".cfg") +
        '<p class="cb-acts"><button type="button" class="btn btn--small" data-dl="auto">Download autoexec.cfg</button>' +
        '<button type="button" class="cb-link" data-copy="auto">Copy</button></p>' +
        '<p class="cb-file__fine">The game reads it when it starts.</p></section>');
    }
    // launch options
    var launch = launchText();
    if (launch) {
      out.push('<section class="cb-file" aria-labelledby="f-launch"><h3 id="f-launch" class="cb-file__name">Launch options</h3>' +
        '<pre class="cb-pre"><code>' + h(launch) + '</code></pre><p class="cb-file__where">Steam, Deadlock, Properties, Launch Options</p>' +
        '<p class="cb-acts"><button type="button" class="cb-link" data-copy="launch">Copy</button></p></section>');
    }
    // files from tabs in their own scripts (the server files)
    extras.forEach(function (fn) { var html = fn(); if (html) out.push(html); });
    // share and Sigil
    out.push('<section class="cb-file cb-file--share"><p class="cb-acts"><button type="button" class="btn btn--small cb-btn2" data-copy="share">Copy share link</button></p></section>');
    out.push('<section class="cb-sigil" aria-labelledby="f-sigil"><h3 id="f-sigil" class="cb-file__name">Or apply it with Sigil</h3>' +
      '<p class="cb-file__fine">Sigil applies the same config, keeps your edits, puts it back after game updates and turns it off with one press.</p>' +
      '<p class="cb-acts"><a class="textlink" href="#get-sigil">Get Sigil</a></p></section>');
    buildMount.innerHTML = out.join("");
    if (suggestions.length) buildMount.insertBefore(suggestionSection(), buildMount.firstChild);
    if (linkReport) buildMount.insertBefore(linkSection(), buildMount.firstChild);
  }

  // "Changes suggested by this link": each a key, the config's value and the link's, with Apply.
  // Built with textContent only.
  function suggestionSection() {
    var sec = document.createElement("section");
    sec.className = "cb-file cb-link-report";
    var title = document.createElement("h3");
    title.className = "cb-file__name cb-link-report__title";
    title.textContent = "Changes suggested by this link";
    sec.appendChild(title);
    var note = document.createElement("p");
    note.className = "cb-file__fine";
    note.textContent = "Not in any file until you apply them.";
    sec.appendChild(note);
    var list = document.createElement("ul");
    list.className = "cb-suggest";
    suggestions.forEach(function (sg, i) {
      var li = document.createElement("li");
      var key = document.createElement("code");
      key.textContent = sg.key;
      var change = document.createElement("span");
      change.className = "cb-suggest__change";
      change.textContent = sg.configValue + " to " + sg.value + (sg.unknown ? " (not in the game's list)" : "");
      var apply = document.createElement("button");
      apply.type = "button";
      apply.className = "cb-link";
      apply.setAttribute("data-suggest-apply", String(i));
      apply.textContent = "Apply";
      apply.setAttribute("aria-label", "Apply " + sg.value + " for " + sg.key);
      li.appendChild(key);
      li.appendChild(change);
      li.appendChild(apply);
      list.appendChild(li);
    });
    sec.appendChild(list);
    var ignore = document.createElement("button");
    ignore.type = "button";
    ignore.className = "cb-link";
    ignore.setAttribute("data-suggest-ignore", "");
    ignore.textContent = "Ignore all";
    sec.appendChild(ignore);
    return sec;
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

  // A build that came from someone's link: every line it adds to a file, and what was dropped,
  // before anything is downloaded. Built with textContent only.
  function linkSection() {
    var sec = document.createElement("section");
    sec.className = "cb-file cb-link-report";
    var title = document.createElement("h3");
    title.className = "cb-file__name cb-link-report__title";
    title.textContent = "Loaded from a shared link";
    sec.appendChild(title);
    var lines = [];
    var c = currentConfig();
    if (c) lines.push("gameinfo.gi: " + c.name + (S.perf.engine ? "" : ", engine edits off"));
    Object.keys(S.perf.edits).sort().forEach(function (k) { lines.push("gameinfo.gi: " + k + ' "' + S.perf.edits[k] + '"'); });
    ourLines().forEach(function (l) { lines.push("autoexec.cfg: " + l); });
    if (xhChanged()) X.commands(S.xh).forEach(function (l) { lines.push("autoexec.cfg: " + l); });
    var launch = launchText();
    if (launch) lines.push("Launch options: " + launch);
    var p = document.createElement("p");
    p.className = "cb-file__fine";
    p.textContent = "Check what it writes before you download:";
    sec.appendChild(p);
    var pre = document.createElement("pre");
    pre.className = "cb-pre cb-link-report__lines";
    var code = document.createElement("code");
    code.textContent = lines.join("\n");
    pre.appendChild(code);
    sec.appendChild(pre);
    if (linkReport.dropped.length) {
      var d = document.createElement("p");
      d.className = "cb-file__status is-bad";
      d.textContent = "Left out: a shared link may only set the config's own values and settings a player sets in game. Type any of these in yourself if you want them:";
      sec.appendChild(d);
      var ul = document.createElement("ul");
      ul.className = "cb-list";
      linkReport.dropped.slice(0, 40).forEach(function (t) {
        var li = document.createElement("li");
        li.textContent = t.length > 120 ? t.slice(0, 120) + "..." : t;
        ul.appendChild(li);
      });
      sec.appendChild(ul);
    }
    return sec;
  }

  function dropHtml(kind, file, label, accept) {
    var id = "file-" + kind;
    return '<div class="cb-drop" data-drop="' + kind + '"><input type="file" id="' + id + '" class="cb-drop__input" data-file="' + kind + '" accept="' + accept + ',text/plain">' +
      '<label for="' + id + '" class="cb-drop__label">' + (file ? h(file.name) + ' <span>Choose another</span>' : h(label) + " <span>or drop it here</span>") + "</label></div>";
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
      renderBuild();
      say(file.name + " read.");
    };
    reader.readAsText(file);
  }

  function wireBuild() {
    buildMount.addEventListener("change", function (e) {
      var t = e.target;
      if (t.matches("[data-file]")) readFile(t.getAttribute("data-file"), t.files && t.files[0]);
    });
    ["dragover", "dragenter"].forEach(function (type) {
      buildMount.addEventListener(type, function (e) {
        var zone = e.target.closest && e.target.closest("[data-drop]");
        if (!zone) return;
        e.preventDefault();
        zone.classList.add("is-over");
      });
    });
    buildMount.addEventListener("dragleave", function (e) {
      var zone = e.target.closest && e.target.closest("[data-drop]");
      if (zone) zone.classList.remove("is-over");
    });
    buildMount.addEventListener("drop", function (e) {
      var zone = e.target.closest && e.target.closest("[data-drop]");
      if (!zone) return;
      e.preventDefault();
      readFile(zone.getAttribute("data-drop"), e.dataTransfer.files && e.dataTransfer.files[0]);
    });
    buildMount.addEventListener("click", function (e) {
      var t = e.target.closest("button");
      if (!t) return;
      if (t.hasAttribute("data-suggest-apply")) { applySuggestion(Number(t.getAttribute("data-suggest-apply"))); return; }
      if (t.hasAttribute("data-suggest-ignore")) { suggestions = []; renderBuild(); say("Suggestions ignored."); return; }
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
      else if (cp === "share") copy(shareLink(), t);
    });
  }

  // ---------------------------------------------------------------- tabs in their own files

  // Binds, Settings and FOV, HUD and Server live in their own scripts and register here. Each gets
  // its mount once the data (and Valve's convar list) is in.
  var modules = {};
  var extras = [];
  var modulesReady = false;
  function mountModule(id) {
    var mount = $('[data-mount="' + id + '"]', root);
    if (mount && modules[id]) modules[id].render(mount);
  }
  function changed() { renderBuild(); writeHash(); }
  window.SigilBuilder = {
    // A tab adds a file to Your build: `fn` returns escaped HTML for one .cb-file section, or "".
    addFile: function (fn) { extras.push(fn); renderBuild(); },
    refreshBuild: function () { renderBuild(); },
    autoexecText: function () { return autoexecText(); },
    suggestions: function () { return suggestions.slice(); },
    launchText: function () { return launchText(); },
    register: function (id, mod) {
      modules[id] = mod;
      if (modulesReady) mountModule(id);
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
    changed: changed,
    creditLines: function () { return creditLines(); },
    guard: G
  };

  // ---------------------------------------------------------------- start

  function load(path) {
    return fetch(path, { credentials: "omit" }).then(function (r) {
      if (!r.ok) throw new Error(path + " " + r.status);
      return r.json();
    });
  }

  function start() {
    readHash();
    wireTabs();
    root.classList.add("is-live");
    perfMount = $('[data-mount="performance"]', root);
    xhMount = $('[data-mount="crosshair"]', root);
    buildMount = $('[data-mount="build"]', root);
    showTab(S.tab);
    Promise.all([
      load("/data/configs/perf.json"),
      X ? load("/data/configs/crosshairs.json").catch(function () { return { crosshairs: [] }; }) : Promise.resolve({ crosshairs: [] })
    ]).then(function (res) {
      D.perf = res[0];
      stockValues = D.perf.stockConvars || {};
      D.crosshairs = (res[1].crosshairs || []).slice(0, 24);
      D.xhPresets = X ? X.presets() : [];
      if (!S.perf.id || (!configById(S.perf.id) && !linkOnlyById(S.perf.id))) S.perf.id = D.perf.defaultId;
      perfMount.innerHTML = "";
      wirePerf();
      renderPerf();
      if (xhMount && X) { wireXh(); renderXh(); }
      wireBuild();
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
        writeHash();
      } else if (currentConfig()) refreshTable();
      modulesReady = true;
      Object.keys(modules).forEach(mountModule);
      renderBuild();
    }).catch(function () {
      say("The config data did not load. Reload the page to try again.");
    });
    window.addEventListener("hashchange", function () {
      if (readHash() && dataReady) {
        applyLink();
        renderPerf();
        if (xhMount && X) renderXh();
        if (modulesReady) Object.keys(modules).forEach(mountModule);
        renderBuild();
      }
      showTab(S.tab);
    });
    window.addEventListener("resize", function () { if (xhMount && !xhMount.closest("[hidden]")) drawXh(); });
  }

  start();
})();
