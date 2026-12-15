// The console command index on sigilmods.app/deadlock-console-commands. Loads site/data/cvars.json
// (the game's own console lists, written by scripts/cvars/generate.py) once the page is idle or
// the visitor starts to search, then filters it in the browser. Nothing typed leaves the page.
//
// Search: every word must match the name or the help; -word leaves out, "a phrase" matches as
// typed, ^start and end$ match the name's ends, * and ? are wildcards over the whole name, and
// /regex/ tests the name and the help. Flags cycle: require, leave out, any.
// The list writes rows in batches as its box scrolls, so thousands of matches stay smooth.
(function () {
  "use strict";

  var main = document.querySelector("main.cx");
  if (!main || !window.fetch || !window.history || !document.querySelector) return;
  var list = document.getElementById("cx-list");
  var input = document.getElementById("cx-q");
  var count = document.getElementById("cx-count");
  var live = document.getElementById("cx-live");
  var field = input.closest(".field");
  var clearBtn = field.querySelector("[data-clear]");
  var filtersBtn = main.querySelector("[data-filters]");
  var nFilters = main.querySelector("[data-nfilters]");
  var tool = document.getElementById("search");
  var TOPICS = {};
  try { TOPICS = JSON.parse(main.getAttribute("data-topics") || "{}"); } catch (e) { /* none */ }
  var TOPIC_NAMES = {};
  Array.prototype.forEach.call(document.querySelectorAll(".cx-topic"), function (s) {
    var h3 = s.querySelector("h3");
    TOPIC_NAMES[s.id] = h3 ? h3.textContent : s.id;
  });
  var SLUG = location.pathname.replace(/\.html$/, "");
  var BATCH = 80;
  var COPY_ICON = '<svg viewBox="0 0 16 16" aria-hidden="true" focusable="false" class="cx-two"><path d="M5.5 5.5h8v8h-8zM10.5 3.5v-1h-8v8h1" fill="none" stroke="currentColor" stroke-width="1.4"/></svg>' +
    '<svg viewBox="0 0 16 16" aria-hidden="true" focusable="false" class="cx-ok"><path d="M3 8.5l3 3 7-7" fill="none" stroke="currentColor" stroke-width="1.6"/></svg>';

  var items = null;          // the list, in name order
  var S = { q: "", kind: "", scope: "", sort: "", flags: {}, topic: "" };
  var results = [];          // indices into items, in the order shown
  var hiddenMatches = 0;     // matches the Retail scope leaves out
  var tokens = [];
  var badRegex = false;
  var rendered = 0;
  var active = -1;
  var opened = {};           // item index -> true

  main.classList.add("is-live");

  // ------------------------------------------------------------------ helpers

  function h(s) {
    return String(s).replace(/[&<>"']/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c];
    });
  }
  function fmt(n) { return n.toLocaleString("en-US"); }
  function reEscape(s) { return s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"); }

  function topicOf(name) {
    var bare = name.replace(/^[+-]/, "").toLowerCase();
    var first = bare.split("_")[0];
    for (var t in TOPICS) {
      if (TOPICS[t].indexOf(bare) !== -1 || TOPICS[t].indexOf(first) !== -1) return t;
    }
    return /^[+-]/.test(name) ? "input" : "other";
  }

  // ------------------------------------------------------------------ the query

  function parse(q) {
    var out = [];
    badRegex = false;
    var re = /(-?)(?:"([^"]*)"?|\/((?:\\.|[^\/\\])+)\/([a-z]*)|(\S+))/g;
    var m;
    while ((m = re.exec(q))) {
      var neg = m[1] === "-";
      if (m[2] !== undefined) {
        if (m[2].trim()) out.push({ neg: neg, t: "phrase", s: m[2].toLowerCase() });
        continue;
      }
      if (m[3] !== undefined) {
        try { out.push({ neg: neg, t: "re", re: new RegExp(m[3], "i") }); } catch (e) { badRegex = true; }
        continue;
      }
      var w = m[5].toLowerCase();
      if (!w || w === "-" || w === "^" || w === "$") continue;
      if (/[*?]/.test(w)) {
        var body = w.replace(/^\^/, "").replace(/\$$/, "");
        var src = "^" + body.split("").map(function (c) {
          return c === "*" ? ".*" : c === "?" ? "." : reEscape(c);
        }).join("") + "$";
        out.push({ neg: neg, t: "glob", re: new RegExp(src) });
      } else if (w.length > 1 && w[0] === "^" && w[w.length - 1] === "$") {
        out.push({ neg: neg, t: "exact", s: w.slice(1, -1) });
      } else if (w.length > 1 && w[0] === "^") {
        out.push({ neg: neg, t: "prefix", s: w.slice(1) });
      } else if (w.length > 1 && w[w.length - 1] === "$") {
        out.push({ neg: neg, t: "suffix", s: w.slice(0, -1) });
      } else {
        out.push({ neg: neg, t: "word", s: w });
      }
    }
    return out;
  }

  function test(tok, it) {
    switch (tok.t) {
      case "word": case "phrase": return it.ln.indexOf(tok.s) !== -1 || it.lh.indexOf(tok.s) !== -1;
      case "exact": return it.ln === tok.s;
      case "prefix": return it.ln.slice(0, tok.s.length) === tok.s;
      case "suffix": return it.ln.slice(-tok.s.length) === tok.s;
      case "glob": return tok.re.test(it.ln);
      case "re": return tok.re.test(it.name) || tok.re.test(it.help);
    }
    return true;
  }

  // Lower is better: the name itself, then names that start with a word, then names that hold
  // it, then the help only.
  function score(it) {
    var s = 0;
    for (var i = 0; i < tokens.length; i++) {
      var t = tokens[i];
      if (t.neg || (t.t !== "word" && t.t !== "phrase")) continue;
      var bare = it.ln.replace(/^[+-]/, "");
      s += bare === t.s ? 0 : bare.indexOf(t.s) === 0 ? 1 : it.ln.indexOf(t.s) !== -1 ? 2 : 4;
    }
    return s;
  }

  function flagsOk(it, need, not) {
    for (var a = 0; a < need.length; a++) if (it.flags.indexOf(need[a]) === -1) return false;
    for (var b = 0; b < not.length; b++) if (it.flags.indexOf(not[b]) !== -1) return false;
    return true;
  }

  function run() {
    tokens = parse(S.q);
    results = [];
    hiddenMatches = 0;
    if (!items) return;
    var need = [], not = [];
    for (var f in S.flags) (S.flags[f] === "only" ? need : not).push(f);
    outer:
    for (var i = 0; i < items.length; i++) {
      var it = items[i];
      if (S.kind && it.kind !== S.kind) continue;
      if (!flagsOk(it, need, not)) continue;
      if (S.topic && it.topic !== S.topic) continue;
      for (var k = 0; k < tokens.length; k++) {
        if (test(tokens[k], it) === tokens[k].neg) continue outer;
      }
      if (!S.scope && it.hide) { hiddenMatches++; continue; }
      results.push(i);
    }
    if (S.sort === "new") {
      results.sort(function (a, b) { return (items[b].recent - items[a].recent) || (a - b); });
    } else if (S.sort !== "name") {
      // Best match: how well the name matches, then what players use first, then the name.
      var sc = {};
      results.forEach(function (i) { sc[i] = score(items[i]) * 4 + items[i].tier; });
      results.sort(function (a, b) { return (sc[a] - sc[b]) || (a - b); });
    }
  }

  // What players use first: saved settings with a description and no cheat flag, then public ones,
  // then other described ones, then the rest (console_index.py tier() agrees). 0 to 3.
  function tier(it) {
    var cheat = it.flags.indexOf("cheat") !== -1;
    var saved = ["archive", "release", "per_user", "userinfo"].some(function (f) { return it.flags.indexOf(f) !== -1; });
    if (!it.hide && !cheat && it.help && saved) return it.flags.indexOf("archive") !== -1 ? 0 : 1;
    return it.help && !cheat ? 2 : 3;
  }

  // ------------------------------------------------------------------ rows

  function highlight(it) {
    var marks = [];
    var ln = it.ln;
    tokens.forEach(function (t) {
      if (t.neg) return;
      var at = -1, len = 0;
      if (t.t === "word" || t.t === "phrase") { at = ln.indexOf(t.s); len = t.s.length; }
      else if (t.t === "prefix" && ln.indexOf(t.s) === 0) { at = 0; len = t.s.length; }
      else if (t.t === "suffix" && ln.slice(-t.s.length) === t.s) { at = ln.length - t.s.length; len = t.s.length; }
      if (at !== -1 && len) for (var j = at; j < at + len; j++) marks[j] = true;
    });
    if (!marks.length) return h(it.name);
    var out = "", on = false;
    for (var j = 0; j < it.name.length; j++) {
      if (!!marks[j] !== on) { out += on ? "</mark>" : "<mark>"; on = !on; }
      out += h(it.name[j]);
    }
    return out + (on ? "</mark>" : "");
  }

  function lineFor(it) {
    if (it.kind === "c") return it.name;
    var v = it.def == null ? "" : it.def;
    return it.name + " " + (v === "" || /\s/.test(v) ? '"' + v + '"' : v);
  }

  function linkFor(it) {
    return location.origin + SLUG + "?q=" + encodeURIComponent("^" + it.name + "$") +
      (it.hide ? "&scope=all" : "");
  }

  function detail(it) {
    var facts = [];
    facts.push(["Kind", it.kind === "v" ? "Variable" : "Command"]);
    if (it.kind === "v") facts.push(["Default", it.def ? "<code>" + h(it.def) + "</code>" : (it.def === "" ? "empty" : "not readable in the dump")]);
    if (it.min != null || it.max != null) {
      facts.push(["Range", (it.min != null ? "<code>" + h(it.min) + "</code>" : "any") + " to " + (it.max != null ? "<code>" + h(it.max) + "</code>" : "any")]);
    }
    facts.push(["Flags", it.flags.length ? '<span class="cx-tags">' + it.flags.map(function (f) {
      return '<span class="cx-tag">' + h(f) + "</span>";
    }).join("") + "</span>" : "none"]);
    var hist = [];
    if (it.added) hist.push("Added in build " + h(it.added) + ".");
    if (it.changed) hist.push("Changed in build " + h(it.changed) + (it.was != null ? ", default was <code>" + h(it.was === "" ? '""' : it.was) + "</code>" : "") + ".");
    if (hist.length) facts.push(["History", hist.join(" ")]);
    return '<div class="cx-more" id="cx-d' + it.i + '">' +
      '<p class="cx-more__help">' + (it.help ? h(it.help) : '<span class="cx-none">Valve wrote no description for this one.</span>') + "</p>" +
      '<dl class="cx-facts">' + facts.map(function (f) { return "<dt>" + f[0] + "</dt><dd>" + f[1] + "</dd>"; }).join("") + "</dl>" +
      '<div class="cx-acts">' +
      (it.kind === "v" ? '<button type="button" class="chip" data-copy-line="' + it.i + '">Copy <code>' + h(lineFor(it).length > 40 ? it.name + " …" : lineFor(it)) + "</code></button>" : "") +
      '<button type="button" class="chip" data-copy-link="' + it.i + '">Copy link</button>' +
      "</div></div>";
  }

  function row(pos) {
    var it = items[results[pos]];
    var open = !!opened[it.i];
    var value = it.kind === "v"
      ? '<span class="cx-def">' + (it.def ? h(it.def) : "<i>" + (it.def === "" ? "empty" : "unknown") + "</i>") + "</span>"
      : '<span class="cx-def cx-def--cmd">command</span>';
    var mark = it.flags.indexOf("cheat") !== -1 ? '<span class="cx-mark">cheat</span>' : "";
    var help = it.help ? h(it.help.split("\n")[0]) : '<span class="cx-none">No description</span>';
    return '<li class="cx-row' + (open ? " is-open" : "") + (pos === active ? " is-active" : "") + '" data-pos="' + pos + '">' +
      '<div class="cx-row__line"><button type="button" class="cx-row__main" id="cx-r' + it.i + '" tabindex="' + (pos === Math.max(active, 0) ? 0 : -1) + '"' +
      ' aria-expanded="' + open + '"' + (open ? ' aria-controls="cx-d' + it.i + '"' : "") + ">" +
      '<span class="cx-name" title="' + h(it.name) + '">' + highlight(it) + "</span>" + value +
      '<span class="cx-help">' + mark + help + "</span></button>" +
      '<button type="button" class="cx-copy" tabindex="-1" data-copy="' + it.i + '" aria-label="Copy ' + h(it.name) + '" title="Copy the name">' + COPY_ICON + "</button></div>" +
      (open ? detail(it) : "") + "</li>";
  }

  function renderMore(upTo) {
    var end = Math.min(results.length, Math.max(rendered + BATCH, upTo == null ? 0 : upTo + 1));
    if (end <= rendered) return;
    var html = "";
    for (var p = rendered; p < end; p++) html += row(p);
    list.insertAdjacentHTML("beforeend", html);
    rendered = end;
  }

  function render() {
    rendered = 0;
    active = -1;
    list.scrollTop = 0;
    if (!results.length) {
      list.innerHTML = '<li class="cx-empty">' + emptyText() + "</li>";
    } else {
      list.innerHTML = "";
      renderMore();
    }
    status();
  }

  function emptyText() {
    if (badRegex) return "<p>That regular expression does not parse.</p>";
    var lines = ["<p>Nothing matches.</p>"];
    if (hiddenMatches) {
      lines.push("<p>" + fmt(hiddenMatches) + (hiddenMatches === 1 ? " developer-only or hidden entry matches. " : " developer-only or hidden entries match. ") +
        '<button type="button" class="linkbtn" data-scope-all>Show everything</button></p>');
    } else {
      lines.push("<p>Try fewer words, or clear the flags.</p>");
    }
    return lines.join("");
  }

  function status() {
    var n = results.length;
    var filtered = S.q.trim() || S.kind || S.topic || Object.keys(S.flags).length;
    var parts = [];
    if (S.topic) {
      parts.push('<button type="button" class="chip" data-clear-topic aria-label="Clear the topic ' + h(TOPIC_NAMES[S.topic] || S.topic) + '">' +
        h(TOPIC_NAMES[S.topic] || S.topic) + ' <span aria-hidden="true">×</span></button> ');
    }
    if (!items) {
      parts.push("Loading the list…");
    } else if (filtered) {
      parts.push("<strong>" + fmt(n) + "</strong> " + (n === 1 ? "match" : "matches"));
    } else {
      parts.push("<strong>" + fmt(n) + "</strong> of " + fmt(items.length) + (S.scope ? "" : " in the retail game"));
    }
    if (badRegex) parts.push(". The regular expression does not parse, so it is left out");
    if (items && !S.scope && hiddenMatches && n) {
      parts.push(". " + fmt(hiddenMatches) + ' developer-only or hidden left out. <button type="button" class="linkbtn" data-scope-all>Show them</button>');
    }
    count.innerHTML = parts.join("");
  }

  // ------------------------------------------------------------------ state and address

  function readUrl() {
    var p = new URLSearchParams(location.search);
    S.q = p.get("q") || "";
    S.kind = { v: "v", c: "c", var: "v", command: "c" }[p.get("kind")] || "";
    S.scope = p.get("scope") === "all" ? "all" : "";
    S.sort = { name: "name", new: "new" }[p.get("sort")] || "";
    S.topic = Object.prototype.hasOwnProperty.call(TOPICS, p.get("topic")) || p.get("topic") === "other" ? p.get("topic") : "";
    S.flags = {};
    (p.get("f") || "").split(",").forEach(function (f) {
      f = f.trim();
      if (!f) return;
      if (f[0] === "-") S.flags[f.slice(1)] = "not"; else S.flags[f] = "only";
    });
  }

  var urlTimer = 0;
  function writeUrl() {
    clearTimeout(urlTimer);
    urlTimer = setTimeout(function () {
      var p = new URLSearchParams();
      if (S.q.trim()) p.set("q", S.q.trim());
      if (S.kind) p.set("kind", S.kind === "v" ? "var" : "command");
      if (S.scope) p.set("scope", "all");
      if (S.sort) p.set("sort", S.sort);
      if (S.topic) p.set("topic", S.topic);
      var f = Object.keys(S.flags).map(function (k) { return (S.flags[k] === "not" ? "-" : "") + k; });
      if (f.length) p.set("f", f.join(","));
      var qs = p.toString().replace(/%2C/g, ",").replace(/%5E/g, "^").replace(/%24/g, "$");
      history.replaceState(null, "", SLUG + (qs ? "?" + qs : "") + location.hash);
    }, 250);
  }

  function syncControls() {
    if (input.value !== S.q) input.value = S.q;
    field.classList.toggle("has-text", !!input.value);
    clearBtn.hidden = !input.value;
    var segs = { kind: S.kind, scope: S.scope, sort: S.sort };
    Array.prototype.forEach.call(main.querySelectorAll("[data-seg]"), function (g) {
      var v = segs[g.getAttribute("data-seg")];
      Array.prototype.forEach.call(g.querySelectorAll(".seg__b"), function (b) {
        b.setAttribute("aria-pressed", String(b.getAttribute("data-v") === v));
      });
    });
    Array.prototype.forEach.call(main.querySelectorAll(".cx-flag"), function (b) {
      var st = S.flags[b.getAttribute("data-flag")] || "";
      b.setAttribute("aria-pressed", String(!!st));
      if (st) b.setAttribute("data-state", st); else b.removeAttribute("data-state");
    });
    // The Filters button (phones) says how many filters differ from the defaults.
    var n = Object.keys(S.flags).length + (S.kind ? 1 : 0) + (S.scope ? 1 : 0) + (S.sort ? 1 : 0);
    nFilters.textContent = n ? "(" + n + ")" : "";
  }

  var pending = 0;
  function update(keepUrl) {
    syncControls();
    if (!keepUrl) writeUrl();
    if (!items) { status(); return; }
    cancelAnimationFrame(pending);
    pending = requestAnimationFrame(function () { run(); render(); });
  }

  // ------------------------------------------------------------------ data

  var loading = null;
  function load() {
    if (loading) return loading;
    loading = fetch(main.getAttribute("data-json"), { credentials: "same-origin" })
      .then(function (r) { if (!r.ok) throw new Error(r.status); return r.json(); })
      .then(function (data) {
        var F = data.flags;
        var ix = {};
        data.fields.forEach(function (f, i) { ix[f] = i; });
        items = data.items.map(function (r, i) {
          // The flags are one number, bit b for data.flags[b]; read without 32-bit operators.
          var mask = r[ix.flags];
          var help = r[ix.help] || "";
          var flags = F.filter(function (f, b) { return Math.floor(mask / Math.pow(2, b)) % 2 === 1; });
          return {
            i: i, name: r[ix.name], ln: r[ix.name].toLowerCase(), kind: r[ix.kind], def: r[ix.default],
            min: r[ix.min], max: r[ix.max], help: help, lh: help.toLowerCase(), flags: flags,
            hide: flags.indexOf("developmentonly") !== -1 || flags.indexOf("hidden") !== -1,
            added: r[ix.added], changed: r[ix.changed], was: r[ix.was],
            recent: Math.max(r[ix.added] || 0, r[ix.changed] || 0),
            topic: topicOf(r[ix.name])
          };
        });
        items.forEach(function (it) { it.tier = tier(it); });
        run();
        render();
      })
      .catch(function () {
        count.textContent = "The list did not load. Reload the page to try again.";
        loading = null;
      });
    return loading;
  }

  // ------------------------------------------------------------------ copy

  function copyText(text, done) {
    function fallback() {
      var ta = document.createElement("textarea");
      ta.value = text;
      ta.setAttribute("readonly", "");
      ta.style.position = "fixed";
      ta.style.opacity = "0";
      document.body.appendChild(ta);
      ta.select();
      try { document.execCommand("copy"); } catch (e) { /* nothing to do */ }
      document.body.removeChild(ta);
      done();
    }
    if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(text).then(done, fallback);
    else fallback();
  }

  function flash(el, label) {
    if (el.classList.contains("cx-copy")) {
      el.classList.add("is-done");
      setTimeout(function () { el.classList.remove("is-done"); }, 1200);
    } else {
      var old = el.innerHTML;
      el.textContent = "Copied";
      setTimeout(function () { if (el.isConnected) el.innerHTML = old; }, 1200);
    }
    live.textContent = "";
    setTimeout(function () { live.textContent = "Copied " + label; }, 30);
  }

  // ------------------------------------------------------------------ focus and opening

  function setActive(pos, focus) {
    if (!results.length) return;
    pos = Math.max(0, Math.min(results.length - 1, pos));
    if (pos >= rendered) renderMore(pos);
    var prev = list.querySelector(".cx-row.is-active");
    if (prev) {
      prev.classList.remove("is-active");
      var pb = prev.querySelector(".cx-row__main");
      if (pb) pb.tabIndex = -1;
    }
    var first = list.querySelector('.cx-row__main[tabindex="0"]');
    if (first) first.tabIndex = -1;
    active = pos;
    var li = list.querySelector('.cx-row[data-pos="' + pos + '"]');
    if (!li) return;
    li.classList.add("is-active");
    var btn = li.querySelector(".cx-row__main");
    btn.tabIndex = 0;
    if (focus) {
      btn.focus({ preventScroll: true });
      var top = li.offsetTop, bottom = top + li.offsetHeight;
      if (top < list.scrollTop) list.scrollTop = top;
      else if (bottom > list.scrollTop + list.clientHeight) list.scrollTop = bottom - list.clientHeight;
    }
  }

  function toggle(pos) {
    var it = items[results[pos]];
    opened[it.i] = !opened[it.i];
    if (!opened[it.i]) delete opened[it.i];
    var li = list.querySelector('.cx-row[data-pos="' + pos + '"]');
    if (!li) return;
    var focused = li.contains(document.activeElement);
    li.outerHTML = row(pos);
    setActive(pos, focused);
  }

  // ------------------------------------------------------------------ events

  input.addEventListener("input", function () {
    S.q = input.value;
    load();
    update();
  });
  input.addEventListener("focus", load);
  input.addEventListener("keydown", function (e) {
    if (e.key === "ArrowDown" && results.length) { e.preventDefault(); setActive(0, true); }
    else if (e.key === "Enter") { e.preventDefault(); if (results.length) setActive(0, true); }
    else if (e.key === "Escape" && input.value) { e.preventDefault(); S.q = ""; update(); }
  });
  clearBtn.addEventListener("click", function () { S.q = ""; update(); input.focus(); });

  main.addEventListener("click", function (e) {
    var t = e.target.closest("button, a");
    if (!t || !main.contains(t)) return;
    if (t === filtersBtn) {
      var show = !tool.classList.contains("show-filters");
      tool.classList.toggle("show-filters", show);
      filtersBtn.setAttribute("aria-expanded", String(show));
    } else if (t.hasAttribute("data-v") && t.parentNode.hasAttribute("data-seg")) {
      S[t.parentNode.getAttribute("data-seg")] = t.getAttribute("data-v");
      load();
      update();
    } else if (t.classList.contains("cx-flag")) {
      var f = t.getAttribute("data-flag");
      var next = { "": "only", only: "not", not: "" }[S.flags[f] || ""];
      if (next) S.flags[f] = next; else delete S.flags[f];
      load();
      update();
    } else if (t.hasAttribute("data-scope-all")) {
      S.scope = "all";
      update();
    } else if (t.hasAttribute("data-clear-topic")) {
      S.topic = "";
      update();
      input.focus();
    } else if (t.hasAttribute("data-topic")) {
      e.preventDefault();
      S.topic = t.getAttribute("data-topic");
      S.q = "";
      load();
      update();
      document.getElementById("search").scrollIntoView({ block: "start" });
    } else if (t.hasAttribute("data-copy")) {
      var it = items[+t.getAttribute("data-copy")];
      copyText(it.name, function () { flash(t, it.name); });
    } else if (t.hasAttribute("data-copy-line")) {
      var il = items[+t.getAttribute("data-copy-line")];
      copyText(lineFor(il), function () { flash(t, lineFor(il)); });
    } else if (t.hasAttribute("data-copy-link")) {
      var ik = items[+t.getAttribute("data-copy-link")];
      copyText(linkFor(ik), function () { flash(t, "the link to " + ik.name); });
    } else if (t.classList.contains("cx-row__main")) {
      var li = t.closest(".cx-row");
      if (li && li.hasAttribute("data-pos")) toggle(+li.getAttribute("data-pos"));
    }
  });

  list.addEventListener("keydown", function (e) {
    var li = e.target.closest && e.target.closest(".cx-row");
    if (!li || !li.hasAttribute("data-pos") || e.altKey || e.ctrlKey || e.metaKey) return;
    var pos = +li.getAttribute("data-pos");
    var step = { ArrowDown: 1, ArrowUp: -1, PageDown: 10, PageUp: -10 }[e.key];
    if (step) {
      e.preventDefault();
      if (pos + step < 0) { input.focus(); return; }
      setActive(pos + step, true);
    } else if (e.key === "Home") { e.preventDefault(); setActive(0, true); }
    else if (e.key === "End") { e.preventDefault(); setActive(results.length - 1, true); }
    else if (e.key === "Escape") { e.preventDefault(); input.focus(); }
    else if ((e.key === "c" || e.key === "C") && e.target.classList.contains("cx-row__main")) {
      e.preventDefault();
      var copyBtn = li.querySelector(".cx-copy");
      var it = items[results[pos]];
      copyText(it.name, function () { flash(copyBtn, it.name); });
    }
  });
  list.addEventListener("focusin", function (e) {
    var li = e.target.closest && e.target.closest(".cx-row");
    if (li && li.hasAttribute("data-pos") && +li.getAttribute("data-pos") !== active) setActive(+li.getAttribute("data-pos"), false);
  });
  list.addEventListener("scroll", function () {
    if (items && rendered < results.length && list.scrollTop + list.clientHeight > list.scrollHeight - 800) renderMore();
  }, { passive: true });

  document.addEventListener("keydown", function (e) {
    if (e.key !== "/" || e.ctrlKey || e.metaKey || e.altKey) return;
    var tag = (e.target.tagName || "").toLowerCase();
    if (tag === "input" || tag === "textarea" || tag === "select" || e.target.isContentEditable) return;
    e.preventDefault();
    input.focus();
    input.select();
  });

  // ------------------------------------------------------------------ start

  readUrl();
  syncControls();
  var wanted = location.search.length > 1;
  if (wanted) {
    load();
  } else if ("requestIdleCallback" in window) {
    requestIdleCallback(load, { timeout: 2000 });
  } else {
    setTimeout(load, 600);
  }
})();
