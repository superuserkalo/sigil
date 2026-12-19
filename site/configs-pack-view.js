// Pack mode of sigilmods.app/deadlock-config: the rows and Your pack. The model is configs-pack.js
// (SigilPack); the state, the files and the zip live in configs.js and reach this file through
// SigilBuilder. Each row is a switch with the app's look, a name, one line, a catch where there
// is one, versions as chips and, for CompLock's rows, CompLock's own measured numbers.
(function () {
  "use strict";

  var B = window.SigilBuilder;
  var SP = window.SigilPack;
  if (!B || !SP) return;
  var h = B.h;
  var SC = window.SigilShowcase;

  var open = {};          // row id -> its details are open
  var remembered = {};    // row id -> the last version picked, for switching back on
  var estOpen = false;    // "How it is estimated"

  var ICON_OUT = '<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true" focusable="false"><path d="M6 3h7v7M13 3 4 12" fill="none" stroke="currentColor" stroke-width="1.5"/></svg>';
  var ICON_LOCK = '<svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true" focusable="false"><path d="M4.5 7V5.5a3.5 3.5 0 0 1 7 0V7M3.5 7h9v6.5h-9z" fill="none" stroke="currentColor" stroke-width="1.4"/></svg>';

  function model() { return B.pack.model(); }
  function base() { var m = model(); return m.configs[B.pack.state().base]; }
  function rid(id) { return B.domId(id); }

  function fmtDate(iso) { return SC && iso ? SC.fmtDate(iso) : ""; }

  // ---------------------------------------------------------------- pieces

  // CompLock's numbers as it publishes them: "+9.7%" average and 1% low. "—" and "±0%" stay as
  // written. Nothing for a row without a measurement.
  function numsHtml(b, cls) {
    if (!b || !(b.avg || b.low)) return "";
    var one = function (v, k) {
      if (!v) return "";
      return '<span class="pk-num"><span class="pk-num__v">' + h(v) + '</span><span class="pk-num__k">' + k + "</span></span>";
    };
    return '<div class="pk-nums' + (cls ? " " + cls : "") + '" title="Measured by CompLock">' + one(b.avg, "avg") + one(b.low, "1% low") + "</div>";
  }

  function switchHtml(row, on) {
    var id = rid(row.id);
    return '<label class="ctl-switch pk-switch"><input type="checkbox" role="switch" id="pk-sw-' + id + '" data-pk-row="' + h(row.id) + '"' +
      (on ? " checked" : "") + ' aria-labelledby="pk-t-' + id + '"><span class="ctl-switch__track" aria-hidden="true"></span></label>';
  }

  // The versions a row offers: [{ id, label, sub, bench }].
  function choicesOf(row) {
    var m = model(), b = base();
    if (row.kind === "complock") {
      return row.choice.map(function (c) { return { id: c.id, label: c.label, sub: c.text, bench: c.bench }; });
    }
    var out = [];
    var dflt = SP.defaultState(m, b, row);
    if (dflt === "base") {
      var own = SP.baseLines(m, b, row);
      out.push({ id: "base", label: "As " + b.name, sub: own.length === 1 ? own[0][0] + " " + own[0][1] : own.length + " of its lines" });
    }
    row.variants.forEach(function (v) {
      var label = v.label, sub = v.source ? v.source.name : "Your value";
      // A row with one version is named by the config it comes from.
      if (!label) { label = v.source ? v.source.name : "On"; sub = v.source ? "by " + v.source.author : ""; }
      if (row.fov && SC) sub = Math.round(SC.onScreen(Number(v.id))) + "° on 16:9";
      out.push({ id: v.id, label: label, sub: sub });
    });
    return out;
  }

  function chipsHtml(row, state, choices) {
    var name = "pk-v-" + rid(row.id);
    var wide = choices.some(function (c) { return (c.sub || "").length > 40; });
    return '<div class="pk-chips' + (wide ? " pk-chips--wide" : "") + '" role="radiogroup" aria-label="' + h(row.title + (row.choiceLabel ? ": " + row.choiceLabel : "")) + '">' +
      choices.map(function (c) {
        var on = c.id === state;
        return '<label class="pk-chip' + (on ? " is-on" : "") + '"><input type="radio" name="' + name + '" id="' + name + "-" + rid(c.id) + '" value="' + h(c.id) + '" data-pk-variant="' + h(row.id) + '"' + (on ? " checked" : "") + ">" +
          '<span class="pk-chip__label">' + h(c.label) + "</span>" +
          (c.sub ? '<span class="pk-chip__sub">' + h(c.sub) + "</span>" : "") +
          (c.bench && (c.bench.avg || c.bench.low) ? '<span class="pk-chip__num">' + h([c.bench.avg ? c.bench.avg + " avg" : "", c.bench.low ? c.bench.low + " 1% low" : ""].filter(Boolean).join(" · ")) + "</span>" : "") +
          "</label>";
      }).join("") + "</div>";
  }

  function linesPre(lines) {
    return '<pre class="cb-pre cb-pre--lines pk-lines" tabindex="0" aria-label="Lines in gameinfo.gi"><code>' +
      lines.map(function (kv) { return h(kv[0] + ' "' + kv[1] + '"'); }).join("\n") + "</code></pre>";
  }

  // The field of view a row's state gives, against the stock view, from the same maths as Advanced.
  function fovHtml(state) {
    if (!SC) return "";
    var stock = 90;
    var fov = Number(state === "base" ? (SP.baseLines(model(), base(), SP.rowById(model(), "fov"))[0] || [])[1] : state);
    if (!(fov > 0 && fov < 180)) return "";
    var wide = Math.round(SC.onScreen(fov)), stockWide = Math.round(SC.onScreen(stock));
    var gain = Math.round(SC.widthGain(stock, fov) * 100);
    return '<div class="pk-fov">' + SC.coneSvg(SC.onScreen(stock), SC.onScreen(fov)) +
      '<p class="pk-fov__facts"><span class="pk-fov__num">' + wide + '&deg;</span> on a 16:9 screen, ' + gain + "% wider than stock (" + stockWide + "&deg;) at any distance.</p></div>";
  }

  // ---------------------------------------------------------------- a row

  function rowHtml(u) {
    var row = u.row, state = u.state, on = state !== "0";
    var id = rid(row.id);
    var m = model(), b = base();
    var choices = choicesOf(row);
    var lines = u.lines || (row.kind === "complock" ? [] : SP.baseLines(m, b, row));
    if (row.kind === "complock" && on && !u.lines) {
      var pick = row.choice.filter(function (c) { return c.id === state; })[0];
      lines = row.lines.concat(pick ? pick.lines : []);
    }
    var bench = row.kind === "complock" ? row.bench : null;
    if (row.kind === "complock" && on) {
      var c = row.choice.filter(function (x) { return x.id === state; })[0];
      if (c && c.bench && row.cid !== "hud") bench = c.bench;
    }

    // Where the values come from.
    var meta = [];
    if (row.kind === "complock") {
      meta.push("By " + h(row.by || "CompLock") + ", MIT");
      if (row.updated) meta.push("Updated " + h(fmtDate(row.updated)));
    } else if (!on) {
      meta.push("Off: the game's own values");
    } else if (state === "base") {
      meta.push("From " + h(b.name) + ", " + h(b.source.license));
    } else {
      var v = row.variants.filter(function (x) { return x.id === state; })[0];
      meta.push(v && v.source ? 'From <a class="textlink" href="' + h(v.source.link) + '" rel="noopener">' + h(v.source.name) + "</a> by " + h(v.source.author) + ", " + h(v.source.license) : "Your value");
    }
    var hasDetails = (lines && lines.length) || row.how;
    var details = "";
    if (hasDetails) {
      meta.push('<button type="button" class="pk-more" id="pk-d-' + id + '" data-pk-details="' + h(row.id) + '" aria-expanded="' + !!open[row.id] + '" aria-controls="pk-dd-' + id + '">' +
        (lines && lines.length ? (lines.length === 1 ? "1 line" : lines.length + " lines") : "How it works") + "</button>");
      if (open[row.id]) {
        details = '<div class="pk-details" id="pk-dd-' + id + '">' +
          (row.how ? '<p class="pk-details__how">' + h(row.how) + "</p>" : "") +
          (lines && lines.length ? linesPre(lines) : "") + "</div>";
      }
    }

    var media = B.media(["pack:" + row.id + ":" + state, "pack:" + row.id], { tag: "div", cls: "pk-row__media" });
    var showChips = on && choices.length > 1;
    var tag = row.kind === "complock" ? '<span class="pk-tag">CompLock</span>' : "";
    var get = row.kind === "complock" && row.mod
      ? '<a class="pk-get" href="' + h(B.pack.complock().source.builder) + '" target="_blank" rel="noopener" aria-label="Get ' + h(row.title) + ' on deadlockconfig.com" title="Get it on deadlockconfig.com">' + ICON_OUT + "</a>"
      : "";

    return '<article class="pk-row' + (on ? " is-on" : "") + '" data-row="' + h(row.id) + '" data-sc-host>' +
      '<div class="pk-row__sw">' + switchHtml(row, on) + "</div>" +
      '<div class="pk-row__body">' +
      '<h4 class="pk-row__title" id="pk-t-' + id + '">' + h(row.title) + tag + "</h4>" +
      '<p class="pk-row__text">' + h(row.text) + "</p>" +
      (row.note ? '<p class="pk-row__note">' + h(row.note) + "</p>" : "") +
      "</div>" +
      '<div class="pk-row__side">' + numsHtml(bench, on ? "" : "is-off") + get + "</div>" +
      '<div class="pk-row__more">' +
      (showChips ? chipsHtml(row, state, choices) : "") +
      (row.fov && on ? fovHtml(state) : "") +
      (on ? media : "") +
      '<p class="pk-row__meta">' + meta.map(function (x) { return "<span>" + x + "</span>"; }).join("") + "</p>" +
      details +
      "</div>" +
      "</article>";
  }

  // The base gameinfo.gi: always in the pack. Its versions are the configs it can start from.
  function baseHtml(res) {
    var m = model(), b = base();
    var cl = B.pack.complock();
    var chips = m.base.chips.filter(function (c) { return m.configs[c[0]]; });
    var inChips = chips.some(function (c) { return c[0] === b.id; });
    var name = "pk-base";
    var chipHtml = '<div class="pk-chips pk-chips--base" role="radiogroup" aria-label="gameinfo.gi to start from">' +
      chips.map(function (c) {
        var cfg = m.configs[c[0]];
        var on = cfg.id === b.id;
        return '<label class="pk-chip' + (on ? " is-on" : "") + '"><input type="radio" name="' + name + '" id="pk-base-' + rid(cfg.id) + '" value="' + h(cfg.id) + '" data-pk-base' + (on ? " checked" : "") + ">" +
          '<span class="pk-chip__label">' + h(c[1]) + '</span><span class="pk-chip__sub">' + h(cfg.id === "complock" ? "HoppCX and jcStani" : cfg.name) + "</span></label>";
      }).join("") + "</div>";
    var others = Object.keys(m.configs).map(function (k) { return m.configs[k]; })
      .filter(function (c) { return !chips.some(function (x) { return x[0] === c.id; }) && !c.pack; });
    var select = B.C.html.select([["", inChips ? "Another config" : b.name + " by " + b.author]].concat(others.map(function (c) { return [c.id, c.name + " by " + c.author]; })),
      { id: "pk-base-more", value: inChips ? "" : b.id, label: "Another config to start from", attrs: { "data-pk-base-more": true } });
    var lines = SP.valuesOf(b);
    var date = fmtDate(b.date);
    var meta = [
      h(b.name) + " by " + h(b.author) + ", " + h(b.source.license),
      '<a class="textlink" href="' + h(b.link) + '" rel="noopener">Source</a>'
    ];
    if (date) meta.push("Updated " + h(date));
    if (b.video && b.video.length) meta.push("With a video.txt");
    meta.push('<button type="button" class="pk-more" id="pk-d-base" data-pk-details="base" aria-expanded="' + !!open.base + '" aria-controls="pk-dd-base">' + lines.length + " lines</button>");
    var bench = cl && b.id === cl.config.id ? cl.bench.gameinfo : null;
    return '<article class="pk-row pk-row--base is-on" data-row="base">' +
      '<div class="pk-row__sw"><span class="pk-lock" title="Always in the pack">' + ICON_LOCK + "</span></div>" +
      '<div class="pk-row__body">' +
      '<h4 class="pk-row__title" id="pk-t-base">gameinfo.gi</h4>' +
      '<p class="pk-row__text">The engine settings the rows below start from. Your own file is patched in your browser, every line marked, so Sigil can take it out again.</p>' +
      "</div>" +
      '<div class="pk-row__side">' + numsHtml(bench) + "</div>" +
      '<div class="pk-row__more">' +
      '<div class="pk-base">' + chipHtml + '<div class="pk-base__more"><span>Or start from</span>' + select + "</div></div>" +
      '<p class="pk-row__meta">' + meta.map(function (x) { return "<span>" + x + "</span>"; }).join("") + "</p>" +
      (open.base ? '<div class="pk-details" id="pk-dd-base">' + (b.note ? '<p class="pk-details__how">' + h(b.note) + " " + h(b.quality.line) + "</p>" : "") + linesPre(lines) + "</div>" : "") +
      "</div>" +
      "</article>";
  }

  function creditHtml() {
    var cl = B.pack.complock();
    if (!cl) return "";
    return '<p class="pk-credit"><span class="pk-tag">CompLock</span>' +
      '<span>Rows marked CompLock are by jcStani and HoppCX, with their numbers, measured on one PC. ' +
      '<a class="textlink" href="' + h(cl.source.site) + '" rel="noopener">deadlockconfig.com</a>' +
      '<span class="pk-dot" aria-hidden="true"></span><a class="textlink" href="' + h(cl.source.kofi) + '" rel="noopener">Support them on Ko-fi</a></span></p>';
  }

  function render(mount) {
    var m = model();
    if (!m) return;
    var res = B.pack.result();
    var byGroup = {};
    res.rows.forEach(function (u) { (byGroup[u.row.group] = byGroup[u.row.group] || []).push(u); });
    var out = [creditHtml()];
    out.push('<section class="pk-group" aria-labelledby="pk-g-always"><header class="pk-group__head"><h3 class="pk-group__title" id="pk-g-always">Always in the pack</h3></header>' +
      '<div class="pk-rows">' + baseHtml(res) + "</div></section>");
    m.groups.forEach(function (g) {
      var rows = byGroup[g.id];
      if (!rows || !rows.length) return;
      out.push('<section class="pk-group" aria-labelledby="pk-g-' + g.id + '"><header class="pk-group__head"><h3 class="pk-group__title" id="pk-g-' + g.id + '">' + h(g.title) + "</h3>" +
        '<p class="pk-group__line">' + h(g.line) + "</p></header>" +
        '<div class="pk-rows">' + rows.map(rowHtml).join("") + "</div></section>");
    });
    out.push('<div class="pk-adv"><p><strong>More in Advanced</strong><span>Crosshair, binds, mouse, audio, HUD settings, launch options, and every line of this gameinfo.gi.</span></p>' +
      '<button type="button" class="cb-btn" id="pk-adv" data-go="tune">Fine-tune in Advanced</button></div>');
    mount.innerHTML = out.join("");
    if (!mount._pk) wire(mount);
  }

  // ---------------------------------------------------------------- Your pack

  function estimateHtml() {
    var m = model();
    var cl = B.pack.complock();
    if (!cl) return "";
    var e = SP.estimate(m, B.pack.state());
    var link = '<a class="textlink" href="' + h(cl.bench.url) + '" rel="noopener">CompLock\'s measurements</a>';
    if (e.none) {
      var why = e.none === "base" ? "CompLock measured its rows on its own gameinfo.gi. Start from CompLock for an estimate."
        : e.none === "hud" ? "CompLock measured every row with HUD++ on." : "";
      return why ? '<div class="pk-est pk-est--none"><p class="pk-est__k">Estimated FPS gain</p><p class="pk-est__why">' + h(why) + "</p></div>" : "";
    }
    var left = e.left.length ? '<p class="pk-est__left">Not counted, no measurement: ' + h(e.left.map(function (r) { return r.title; }).join(", ")) + ".</p>" : "";
    return '<div class="pk-est"><p class="pk-est__k">Estimated FPS gain</p>' +
      '<div class="pk-est__nums"><p><span class="pk-est__v">' + h(SP.signed(e.avg)) + '</span><span class="pk-est__l">avg</span></p>' +
      '<p><span class="pk-est__v">' + h(SP.signed(e.low)) + '</span><span class="pk-est__l">1% low</span></p></div>' +
      '<p class="pk-est__src">Over the game without mods, from ' + link + ". An estimate: your PC will differ.</p>" + left +
      '<details class="pk-how" data-pk-how' + (estOpen ? " open" : "") + '><summary id="pk-how">How it is estimated</summary>' +
      "<p>CompLock measured each row on one PC, against the game without it. The estimate multiplies the rows that are on, and scales the extras down the more of them there are, because they overlap. It is CompLock's own method, from its Pack Builder.</p></details>" +
      "</div>";
  }

  function rail(mount) {
    var m = model();
    var s = SP.summary(m, B.pack.state());
    var res = B.pack.result();
    var b = B.bundle();
    var changedRows = res.rows.filter(function (u) { return u.lines; }).length;
    var out = [estimateHtml(), '<ul class="cb-sum pk-sum">'];
    var giWhat = res.base.name + (changedRows ? ", " + changedRows + (changedRows === 1 ? " row" : " rows") + " on top" : "");
    out.push('<li class="cb-sum__row"><span class="cb-sum__name">gameinfo.gi</span><span class="cb-sum__size">' + s.settings + " settings</span>" +
      '<span class="cb-sum__what">' + h(giWhat) + "</span></li>");
    var c = res.config;
    if (c.video && c.video.length) {
      out.push('<li class="cb-sum__row"><span class="cb-sum__name">video.txt</span><span class="cb-sum__size">' + c.video[0].settings.length + " settings</span>" +
        '<span class="cb-sum__what">From ' + h(res.base.name) + "</span></li>");
    }
    var auto = B.autoexecParts();
    if (auto.length) {
      out.push('<li class="cb-sum__row"><span class="cb-sum__name">autoexec.cfg</span><span class="cb-sum__size"></span><span class="cb-sum__what">' + h(auto.join(", ")) + " (from Advanced)</span></li>");
    }
    if (s.mods.length) {
      out.push('<li class="cb-sum__row pk-sum__mods"><span class="cb-sum__name">CompLock mods</span><span class="cb-sum__size">' + s.mods.length + "</span>" +
        '<span class="cb-sum__what">' + h(s.mods.map(function (x) { return x.row.title; }).join(", ")) + "</span></li>");
    }
    out.push("</ul>");

    var gi = B.gameinfoFile();
    var st = gi ? B.fileStatus(gi) : null;
    out.push('<div class="pk-gi">' + B.dropHtml("gi", "Choose your gameinfo.gi", ".gi") +
      '<p class="pk-gi__status' + (st && !st.ok ? " is-bad" : "") + '"' + (st ? ' role="status"' : "") + ">" +
      h(st ? st.text + (st.ok ? " It comes back patched in the zip." : "") : "From game/citadel. It comes back patched; without it, the zip holds the lines to paste.") + "</p></div>");
    out.push('<div class="cb-pack"><p class="cb-pack__total"><span>Download</span><span class="cb-pack__size">' + h(B.packLine(b)) + "</span></p>" +
      '<button type="button" class="btn cb-pack__btn" id="pk-zip" data-zip>Download pack (.zip)</button>');
    if (s.mods.length) {
      out.push('<a class="cb-btn pk-mods" href="' + h(B.pack.complock().source.builder) + '" target="_blank" rel="noopener">Get the ' + s.mods.length + " CompLock mods" + ICON_OUT + "</a>");
    }
    out.push(B.handoffHtml() + "</div>");
    out.push('<p class="cb-sum__acts"><button type="button" class="cb-btn" id="sum-share" data-copy="share">Copy share link</button>' +
      '<button type="button" class="cb-btn" id="sum-adv" data-go="tune">Fine-tune</button></p>');
    out.push('<button type="button" class="cb-sheet-close" id="sum-close" data-sheet-close>Close</button>');
    mount.innerHTML = out.join("");
    if (!mount._pkRail) wireRail(mount);
  }

  function barLine() {
    var m = model();
    if (!m) return "";
    var s = SP.summary(m, B.pack.state());
    var e = SP.estimate(m, B.pack.state());
    var parts = e.none ? [] : [SP.signed(e.avg) + " est."];
    return parts.concat([s.base.name, s.settings + " settings"]).join(", ");
  }

  // ---------------------------------------------------------------- input

  function onState(row) {
    var m = model(), b = base();
    if (remembered[row.id]) return remembered[row.id];
    var d = SP.defaultState(m, b, row);
    if (d !== "0") return d;
    if (row.kind === "complock") {
      var c = row.choice.filter(function (x) { return x.isDefault; })[0] || row.choice[0];
      return c ? c.id : "1";
    }
    return row.variants[0].id;
  }

  function wire(mount) {
    mount._pk = true;
    mount.addEventListener("change", function (e) {
      var t = e.target;
      var m = model();
      if (t.matches("[data-pk-row]")) {
        var row = SP.rowById(m, t.getAttribute("data-pk-row"));
        if (!row) return;
        var cur = SP.stateOf(m, B.pack.state(), row);
        if (!t.checked && cur !== "0") remembered[row.id] = cur;
        B.pack.setRow(row.id, t.checked ? onState(row) : "0");
        B.say(row.title + (t.checked ? " on." : " off."));
      } else if (t.matches("[data-pk-variant]")) {
        var id = t.getAttribute("data-pk-variant");
        remembered[id] = t.value;
        B.pack.setRow(id, t.value);
      } else if (t.matches("[data-pk-base]")) {
        B.pack.setBase(t.value);
        B.say("Starting from " + base().name + ".");
      } else if (t.matches("[data-pk-base-more]") && t.value) {
        B.pack.setBase(t.value);
        B.say("Starting from " + base().name + ".");
      }
    });
    mount.addEventListener("click", function (e) {
      var t = e.target.closest("[data-pk-details]");
      if (!t) return;
      var id = t.getAttribute("data-pk-details");
      open[id] = !open[id];
      B.redraw(function () { render(mount); });
    });
  }

  function wireRail(mount) {
    mount._pkRail = true;
    mount.addEventListener("change", function (e) {
      var t = e.target;
      if (t.matches("[data-file]")) B.readFile(t.getAttribute("data-file"), t.files && t.files[0]);
    });
    mount.addEventListener("toggle", function (e) {
      if (e.target.matches && e.target.matches("[data-pk-how]")) estOpen = e.target.open;
    }, true);
    ["dragover", "dragenter"].forEach(function (type) {
      mount.addEventListener(type, function (e) {
        var zone = e.target.closest && e.target.closest("[data-drop]");
        if (!zone) return;
        e.preventDefault();
        zone.classList.add("is-over");
      });
    });
    mount.addEventListener("dragleave", function (e) {
      var zone = e.target.closest && e.target.closest("[data-drop]");
      if (zone) zone.classList.remove("is-over");
    });
    mount.addEventListener("drop", function (e) {
      var zone = e.target.closest && e.target.closest("[data-drop]");
      if (!zone) return;
      e.preventDefault();
      B.readFile(zone.getAttribute("data-drop"), e.dataTransfer.files && e.dataTransfer.files[0]);
    });
  }

  var view = { render: render, rail: rail, barLine: barLine };
  window.SigilPackView = view;
  B.register("pack", view);
})();
