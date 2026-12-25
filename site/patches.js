// Deadlock patch diffs: "My heroes", the filter and the open and close helpers on /patches and
// /patches/<id>. Every change is in the HTML; this only hides, shows and opens what is there.
// No dependencies. One thing is stored, in this browser only: the heroes you picked.
(function () {
  var doc = document;
  var page = doc.querySelector(".pd");
  if (!page) return;
  // site.js sets this too, but it loads after this file, and the filter row is measured below.
  doc.documentElement.classList.add("js");
  var each = function (list, fn) { Array.prototype.forEach.call(list, fn); };
  var all = function (sel, el) { return Array.prototype.slice.call((el || doc).querySelectorAll(sel)); };

  // Build times are written in UTC; show them in the reader's own time zone instead.
  each(doc.querySelectorAll("time[data-local]"), function (t) {
    var d = new Date(t.getAttribute("datetime"));
    if (isNaN(d.getTime())) return;
    try {
      var day = d.toLocaleDateString("en-GB", { day: "numeric", month: "short", year: "numeric" });
      var hour = d.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" });
      t.title = t.textContent;
      t.textContent = day + ", " + hour;
    } catch (e) { /* keep the UTC text */ }
  });

  // Small menus built on <details data-pop> close like a menu: Escape, or a press outside.
  doc.addEventListener("click", function (e) {
    each(doc.querySelectorAll("details[data-pop][open]"), function (d) {
      if (!d.contains(e.target)) d.open = false;
    });
  });
  doc.addEventListener("keydown", function (e) {
    if (e.key !== "Escape") return;
    each(doc.querySelectorAll("details[data-pop][open]"), function (d) {
      d.open = false;
      if (d.contains(doc.activeElement)) d.querySelector("summary").focus();
    });
  });

  var ents = all(".pd-ent");
  var groups = all(".pd-group");
  var months = all(".pd-month");
  var empty = doc.querySelector(".pd-empty");
  var emptyText = empty ? empty.textContent : "";
  var allBtn = doc.querySelector("[data-all]");

  // A link to a hero or to one change must land on it: open what holds it, drop a filter that
  // hides it, then scroll (the sticky rows are allowed for in CSS, with scroll-margin-top).
  function reveal(id, clearFilter) {
    var el = id && doc.getElementById(id);
    if (!el || !page.contains(el)) return;
    if (clearFilter && (el.hidden || el.closest("[hidden]"))) clearFilter();
    for (var d = el; d; d = d.parentElement && d.parentElement.closest("details")) {
      if (d.tagName === "DETAILS") d.open = true;
    }
    el.scrollIntoView();
  }
  var resetFilter = null;
  function fromHash() {
    var id = decodeURIComponent(location.hash.slice(1));
    if (id) reveal(id, resetFilter);
  }
  window.addEventListener("hashchange", fromHash);
  page.addEventListener("click", function (e) {
    var a = e.target.closest && e.target.closest('a[href^="#"]');
    // The same link pressed twice changes no hash, so no event: handle the press itself.
    if (a && a.getAttribute("href") === location.hash) { e.preventDefault(); fromHash(); }
  });

  if (allBtn && ents.length) {
    allBtn.hidden = false;
    var syncAll = function () {
      var closed = ents.some(function (d) { return !d.hidden && !d.open; });
      allBtn.textContent = closed ? "Open all" : "Close all";
      return closed;
    };
    allBtn.addEventListener("click", function () {
      var open = syncAll();
      ents.forEach(function (d) { if (!d.hidden) d.open = open; });
      syncAll();
    });
    page.addEventListener("toggle", function (e) { if (e.target.classList.contains("pd-ent")) syncAll(); }, true);
    syncAll();
  }

  var tools = doc.querySelector(".pd-tools");
  if (!tools) { fromHash(); return; }

  var KEY = "sigil.patches.heroes";
  var heroes = (tools.getAttribute("data-heroes") || "").split("|").filter(Boolean).map(function (s) {
    var i = s.indexOf(":");
    return { key: s.slice(0, i), name: s.slice(i + 1) };
  });
  var saved = { heroes: [], on: false };
  try {
    var raw = JSON.parse(localStorage.getItem(KEY) || "null");
    if (raw && Array.isArray(raw.heroes)) {
      saved.heroes = raw.heroes.filter(function (k) { return heroes.some(function (h) { return h.key === k; }); });
      saved.on = !!raw.on;
    }
  } catch (_) { /* no storage: the pick lasts for this page */ }
  function store() {
    try { localStorage.setItem(KEY, JSON.stringify(saved)); } catch (_) { /* as above */ }
  }

  var segs = all(".seg__b", tools);
  var input = tools.querySelector(".field__in");
  var clear = tools.querySelector(".field__x");
  var status = tools.querySelector(".pd-status");
  var pickBtn = tools.querySelector("[data-pick]");
  var pick = tools.querySelector(".pd-pick");
  var mineSeg = tools.querySelector('.seg__b[data-f="mine"]');
  var mode = saved.on && saved.heroes.length ? "mine" : "all";
  var toc = {};
  each(doc.querySelectorAll(".pd-toc li[data-t]"), function (li) { toc[li.getAttribute("data-t")] = li; });
  // A change is a row, a cell of a row (one tier of a stat) or a name in a row's list.
  var CH = ".pd-ent [data-n]";
  var total = doc.querySelectorAll(CH).length;
  var forced = false;
  var dirty = false;
  var cache = null;

  function rowsOf(ent) {
    if (!cache) cache = new Map();
    var rows = cache.get(ent);
    if (rows) return rows;
    var name = ent.querySelector("h3").textContent.toLowerCase();
    rows = [];
    each(ent.querySelectorAll(".pd-t:not(.pd-t--k) > tbody"), function (body) {
      var sec = "", block = "";
      each(body.rows, function (r) {
        if (r.classList.contains("pd-sec")) sec = r.textContent;
        else if (r.classList.contains("pd-gh")) block = r.textContent;
        if (!r.classList.contains("pd-r")) return;
        if (!r.classList.contains("pd-r--in")) block = "";
        var names = all(".pd-names li", r);
        var label = r.querySelector(names.length ? ".pd-l" : "th").textContent;
        var text = [name, sec, block, label].join(" ").toLowerCase();
        rows.push({ el: r, body: body, names: names, text: text,
          // Each change on the row: its status and, in a list of names, its own words.
          chs: (r.hasAttribute("data-n") ? [r] : all("[data-n]", r)).map(function (c) {
            var mark = c.querySelector(".pd-m__t");
            var own = text;
            if (names.length) own += " " + (c.textContent + " " + c.title).toLowerCase();
            if (mark) own += " " + mark.textContent.toLowerCase() + mark.textContent.replace(/^T/, "tier ");
            return { el: c, n: c.getAttribute("data-n"), text: own };
          }) });
      });
    });
    cache.set(ent, rows);
    return rows;
  }

  function setMode(next) {
    mode = next;
    segs.forEach(function (b) { b.setAttribute("aria-pressed", b.getAttribute("data-f") === mode ? "true" : "false"); });
    saved.on = mode === "mine";
    store();
  }

  function mineLabel() {
    var n = saved.heroes.length;
    mineSeg.textContent = n ? "My heroes " : "My heroes";
    if (n) mineSeg.appendChild(doc.createElement("span")).textContent = n;
    pickBtn.textContent = n ? "Change" : "Choose heroes";
  }

  function applyPatch() {
    var terms = input ? input.value.toLowerCase().split(/\s+/).filter(Boolean) : [];
    var mine = new Set(saved.heroes);
    var filtering = terms.length > 0 || mode === "not_in_notes";
    var want = filtering || mode === "mine";
    if (want && !forced) { ents.forEach(function (d) { d._open = d.open; }); forced = true; }
    var shown = 0;
    groups.forEach(function (g) {
      var gShown = 0;
      each(g.querySelectorAll(".pd-ent"), function (ent) {
        var hero = ent.getAttribute("data-g") === "heroes";
        var isMine = hero && mine.has(ent.getAttribute("data-e"));
        ent.classList.toggle("is-mine", isMine);
        var ok = mode !== "mine" || isMine;
        var eShown = 0;
        if (ok && !filtering) {
          eShown = ent.querySelectorAll("[data-n]").length;
          if (dirty) each(ent.querySelectorAll("tr, tbody, .pd-names li, .pd-int"), function (x) { x.hidden = false; });
        } else if (ok) {
          var bodies = new Map();
          rowsOf(ent).forEach(function (r) {
            var hit = 0;
            r.chs.forEach(function (c) {
              var ok = (mode !== "not_in_notes" || c.n === "not_in_notes") &&
                terms.every(function (t) { return c.text.indexOf(t) !== -1; });
              if (r.names.length) c.el.hidden = !ok;
              if (ok) hit++;
            });
            r.el.hidden = !hit;
            // The values a row stands for go with it.
            var kids = r.el.nextElementSibling;
            if (kids && kids.classList.contains("pd-kids")) kids.hidden = !hit;
            bodies.set(r.body, (bodies.get(r.body) || 0) + hit);
            eShown += hit;
          });
          bodies.forEach(function (n, body) {
            body.hidden = n === 0;
            // A block's name and a header of tiers stay only with a row of theirs.
            each(body.querySelectorAll(".pd-gh, .pd-mh"), function (h) {
              var cls = h.classList.contains("pd-gh") ? "pd-r--in" : "pd-r--m";
              var used = false;
              for (var x = h.nextElementSibling; x && !x.classList.contains("pd-gh"); x = x.nextElementSibling) {
                if (x.classList.contains("pd-r") && !x.classList.contains(cls)) break;
                if (x.classList.contains(cls) && !x.hidden) used = true;
              }
              h.hidden = !used;
            });
          });
          each(ent.querySelectorAll(".pd-int"), function (d) {
            var n = d.querySelectorAll("tr.pd-r:not([hidden])").length;
            d.hidden = n === 0;
            if (n) d.open = true;
          });
        }
        ent.hidden = eShown === 0;
        if (toc[ent.id]) toc[ent.id].hidden = eShown === 0;
        if (want && eShown) ent.open = true;
        gShown += eShown;
      });
      // "All heroes" changes apply to your heroes too; a text or notes filter looks at rows only.
      var glob = g.querySelector(".pd-glob");
      if (glob) glob.hidden = filtering;
      g.hidden = gShown === 0 && (!glob || glob.hidden);
      shown += gShown;
    });
    each(doc.querySelectorAll(".pd-more:not(.pd-made)"), function (m) { m.hidden = want; });
    // The long tail of General opens while a filter is on, so its matches can be seen.
    each(doc.querySelectorAll(".pd-tail"), function (t) { if (filtering) t.open = true; });
    dirty = filtering;
    if (!want && forced) { ents.forEach(function (d) { d.open = d._open; }); forced = false; }
    each(doc.querySelectorAll(".pd-who .chip[data-e]"), function (c) {
      c.classList.toggle("is-mine", mine.has(c.getAttribute("data-e")));
    });
    if (empty) {
      empty.hidden = shown !== 0;
      empty.textContent = mode === "mine" && !terms.length ? "None of your heroes changed in this update." : emptyText;
    }
    status.textContent = want ? shown.toLocaleString("en") + " of " + total.toLocaleString("en") + " changes" : "";
    if (clear) clear.hidden = !input.value;
    if (allBtn) allBtn.textContent = ents.some(function (d) { return !d.hidden && !d.open; }) ? "Open all" : "Close all";
  }

  function applyIndex() {
    var mine = new Set(saved.heroes);
    var names = new Set(heroes.filter(function (h) { return mine.has(h.key); }).map(function (h) { return h.name; }));
    var want = mode === "mine";
    if (want && !forced) { months.forEach(function (d) { d._open = d.open; }); forced = true; }
    var shown = 0;
    months.forEach(function (m) {
      var n = 0;
      each(m.querySelectorAll(".pd-up"), function (row) {
        var ok = !want || (row.getAttribute("data-h") || "").split(" ").some(function (k) { return mine.has(k); });
        row.hidden = !ok;
        if (ok) n++;
      });
      m.hidden = n === 0;
      if (want && n) m.open = true;
      shown += n;
    });
    if (!want && forced) { months.forEach(function (d) { d.open = d._open; }); forced = false; }
    each(doc.querySelectorAll(".pd-up .chip"), function (c) {
      c.classList.toggle("is-mine", names.has(c.textContent));
    });
    if (empty) empty.hidden = shown !== 0;
    status.textContent = want ? shown.toLocaleString("en") + " updates touched your heroes" : "";
  }

  var apply = months.length ? applyIndex : applyPatch;
  resetFilter = function () {
    if (input) input.value = "";
    setMode("all");
    apply();
  };

  // The picker is built on first use: one toggle per hero the data has seen.
  // Built with DOM calls, not markup: hero ids and names come from game data.
  function make(tag, cls, text) {
    var el = doc.createElement(tag);
    if (cls) el.className = cls;
    if (text) el.textContent = text;
    if (tag === "button") el.type = "button";
    return el;
  }
  function buildPick() {
    if (pick.firstChild) return;
    pick.appendChild(make("p", "pd-pick__h", "Pick your heroes."));
    var list = pick.appendChild(make("div", "pd-pick__l"));
    list.setAttribute("role", "group");
    list.setAttribute("aria-label", "Heroes");
    heroes.forEach(function (h) {
      var b = list.appendChild(make("button", "chip", h.name));
      b.setAttribute("data-k", h.key);
      b.setAttribute("aria-pressed", saved.heroes.indexOf(h.key) !== -1 ? "true" : "false");
    });
    var foot = pick.appendChild(make("div", "pd-pick__f"));
    foot.appendChild(make("button", "linkbtn", "Done")).setAttribute("data-done", "");
    foot.appendChild(make("button", "linkbtn", "Clear")).setAttribute("data-none", "");
  }
  // Anchors must clear whatever is stuck under the top bar: the whole row, or on phones only the
  // search. Its height changes when the row wraps, so it is measured, not assumed.
  var find = tools.querySelector(".pd-find");
  function measure() {
    var stuck = getComputedStyle(tools).display === "contents" ? find : tools;
    var h = tools.classList.contains("is-picking") && stuck === tools ? 0 : stuck.offsetHeight;
    page.style.setProperty("--pd-tools", h + "px");
  }
  if (window.ResizeObserver) {
    var ro = new ResizeObserver(measure);
    ro.observe(tools);
    ro.observe(find);
  }
  window.addEventListener("resize", measure);

  function showPick(open) {
    if (open) buildPick();
    tools.classList.toggle("is-picking", open);
    pick.hidden = !open;
    pickBtn.setAttribute("aria-expanded", open ? "true" : "false");
    if (open) pick.querySelector(".chip").focus();
    else pickBtn.focus();
  }
  pickBtn.addEventListener("click", function () { showPick(pick.hidden); });
  pick.addEventListener("click", function (e) {
    var b = e.target.closest("button");
    if (!b) return;
    if (b.hasAttribute("data-done")) { showPick(false); return; }
    if (b.hasAttribute("data-none")) {
      saved.heroes = [];
      all(".chip", pick).forEach(function (c) { c.setAttribute("aria-pressed", "false"); });
    } else {
      var k = b.getAttribute("data-k");
      var i = saved.heroes.indexOf(k);
      if (i === -1) saved.heroes.push(k); else saved.heroes.splice(i, 1);
      b.setAttribute("aria-pressed", i === -1 ? "true" : "false");
    }
    // Picking a hero is asking to see it: switch to My heroes, and back to All when none is left.
    setMode(saved.heroes.length ? "mine" : (mode === "mine" ? "all" : mode));
    mineLabel();
    apply();
  });
  pick.addEventListener("keydown", function (e) {
    if (e.key === "Escape") { e.stopPropagation(); showPick(false); }
  });

  segs.forEach(function (b) {
    b.addEventListener("click", function () {
      var f = b.getAttribute("data-f");
      if (f === "mine" && !saved.heroes.length) { showPick(true); return; }
      setMode(f);
      apply();
    });
  });
  if (input) {
    var timer;
    input.addEventListener("input", function () {
      clear.hidden = !input.value;
      clearTimeout(timer);
      timer = setTimeout(apply, 80);
    });
    input.addEventListener("keydown", function (e) {
      if (e.key === "Escape" && input.value) { input.value = ""; apply(); }
    });
    clear.addEventListener("click", function () { input.value = ""; input.focus(); apply(); });
  }

  setMode(mode);
  mineLabel();
  measure();
  apply();
  fromHash();
})();
