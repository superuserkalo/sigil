// Sigil site form controls: the dropdown, and the small script the drawn controls need. Plain
// script, no framework; the styles are the "Controls" block in configs.css (classes `ctl-*`).
//
// The dropdown is a listbox that takes the place of a native <select class="ctl-select">. The
// select stays in the page as the value: choosing an option sets select.value and sends `input`
// and `change` from it, so code written for a select keeps working. The popup lives in <body>
// with fixed position, so a scrolling parent never clips it, and opens upward when there is no
// room below. Long lists get a filter field (data-search on the select).
//
//   SigilControls.watch(root)   upgrade every control under root, now and whenever root changes
//   SigilControls.enhance(root) upgrade once
//   SigilControls.sync(root)    after setting .value from script: redraw labels and slider fills
//
// Segmented controls (the site's .seg over native radios), checkboxes, switches and radio cards
// are native inputs drawn by CSS, so they need nothing from here. Sliders get their filled
// part, colour swatches their hex field.
(function () {
  "use strict";

  var uid = 0;
  var open = null; // the popup that is open: { select, btn, pop, list, filter, items, active, search }

  function esc(text) {
    return String(text).replace(/[&<>"']/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c];
    });
  }

  function coarse() { return window.matchMedia && window.matchMedia("(pointer: coarse)").matches; }

  // ---------------------------------------------------------------- select

  function labelOf(select) {
    var o = select.options[select.selectedIndex];
    return o ? o.textContent : (select.getAttribute("data-placeholder") || "");
  }

  function upgradeSelect(select) {
    if (select._ctl && select._ctl.btn.isConnected) return;
    if (!select.id) select.id = "ctl-" + (++uid);
    var btn = document.createElement("button");
    btn.type = "button";
    btn.className = "ctl-select__btn";
    btn.id = select.id + "-btn";
    btn.setAttribute("aria-haspopup", "listbox");
    btn.setAttribute("aria-expanded", "false");
    var value = document.createElement("span");
    value.className = "ctl-select__val";
    value.id = select.id + "-val";
    value.textContent = labelOf(select);
    var chev = document.createElement("span");
    chev.className = "ctl-select__chev";
    chev.setAttribute("aria-hidden", "true");
    btn.appendChild(value);
    btn.appendChild(chev);
    // The name a screen reader says: the field's label, then the chosen value.
    var label = select.labels && select.labels[0];
    if (label) {
      if (!label.id) label.id = select.id + "-label";
      btn.setAttribute("aria-labelledby", label.id + " " + value.id);
      label.addEventListener("click", function (e) { e.preventDefault(); btn.focus(); });
    } else if (select.getAttribute("aria-label")) {
      btn.setAttribute("aria-label", select.getAttribute("aria-label") + ": " + labelOf(select));
    }
    btn.disabled = select.disabled;
    select.classList.add("ctl-select--on");
    select.tabIndex = -1;
    select.setAttribute("aria-hidden", "true");
    select.insertAdjacentElement("afterend", btn);
    select._ctl = { btn: btn, value: value };
    btn.addEventListener("click", function (e) {
      if (open && open.select === select) close(true);
      else show(select, e.detail === 0);
    });
    btn.addEventListener("keydown", function (e) {
      if (e.key === "ArrowDown" || e.key === "ArrowUp") { e.preventDefault(); show(select, true); }
    });
  }

  function redraw(select) {
    if (!select._ctl) return;
    var text = labelOf(select);
    select._ctl.value.textContent = text;
    select._ctl.btn.disabled = select.disabled;
    if (!select._ctl.btn.hasAttribute("aria-labelledby") && select.getAttribute("aria-label")) {
      select._ctl.btn.setAttribute("aria-label", select.getAttribute("aria-label") + ": " + text);
    }
  }

  function place() {
    if (!open) return;
    var r = open.btn.getBoundingClientRect();
    if (r.bottom < 0 || r.top > window.innerHeight) { close(false); return; }
    var pop = open.pop;
    var gap = 4, edge = 8;
    var below = window.innerHeight - r.bottom - gap - edge;
    var above = r.top - gap - edge;
    pop.style.maxHeight = "none";
    var want = Math.min(pop.scrollHeight, 336);
    var up = below < Math.min(want, 180) && above > below;
    var room = Math.max(120, up ? above : below);
    pop.style.maxHeight = Math.min(want, room) + "px";
    var width = Math.max(r.width, Math.min(pop.scrollWidth, 420));
    width = Math.min(width, window.innerWidth - 2 * edge);
    pop.style.minWidth = r.width + "px";
    pop.style.width = width + "px";
    var left = Math.max(edge, Math.min(r.left, window.innerWidth - width - edge));
    pop.style.left = left + "px";
    if (up) { pop.style.top = ""; pop.style.bottom = (window.innerHeight - r.top + gap) + "px"; }
    else { pop.style.bottom = ""; pop.style.top = (r.bottom + gap) + "px"; }
    // Grows out of the edge it hangs from.
    pop.setAttribute("data-side", up ? "up" : "down");
  }

  function build(query) {
    var o = open;
    var q = (query || "").trim().toLowerCase();
    var html = [];
    o.items = [];
    var shown = 0;
    for (var i = 0; i < o.select.options.length; i++) {
      var opt = o.select.options[i];
      if (opt.disabled) continue;
      var text = opt.textContent;
      if (q && text.toLowerCase().indexOf(q) === -1 && opt.value.toLowerCase().indexOf(q) === -1) continue;
      if (shown >= 200) continue;
      var note = opt.getAttribute("data-note");
      html.push('<div class="ctl-opt" role="option" id="' + o.pop.id + "-o" + shown + '" data-i="' + shown + '" tabindex="-1" aria-selected="' +
        (i === o.select.selectedIndex) + '"><span class="ctl-opt__text">' + esc(text) + "</span>" +
        (note ? '<span class="ctl-opt__note">' + esc(note) + "</span>" : "") + "</div>");
      o.items.push({ index: i, text: text.toLowerCase() });
      shown++;
    }
    if (!shown) html.push('<p class="ctl-pop__none">No match</p>');
    else if (shown >= 200) html.push('<p class="ctl-pop__none">Type to narrow the list</p>');
    o.list.innerHTML = html.join("");
  }

  function optionEl(i) { return open ? open.list.querySelector('[data-i="' + i + '"]') : null; }

  // One row of padding stays between the active row and the edge, and the first row scrolls the
  // list back to its very top.
  function setActive(i, how) {
    var o = open;
    if (!o || !o.items.length) return;
    i = Math.max(0, Math.min(o.items.length - 1, i));
    var prev = optionEl(o.active);
    if (prev) { prev.classList.remove("is-active"); prev.tabIndex = -1; }
    o.active = i;
    var el = optionEl(i);
    if (!el) return;
    el.classList.add("is-active");
    if (how !== "hover") {
      var pad = el.offsetHeight + 4;
      var top = el.offsetTop - o.list.offsetTop;
      if (i === 0) o.list.scrollTop = 0;
      else if (top < o.list.scrollTop + pad) o.list.scrollTop = top - pad;
      else if (top + el.offsetHeight > o.list.scrollTop + o.list.clientHeight - pad) o.list.scrollTop = top + el.offsetHeight - o.list.clientHeight + pad;
    }
    if (o.search) o.filter.setAttribute("aria-activedescendant", el.id);
    else { el.tabIndex = 0; if (how !== "quiet") el.focus({ preventScroll: true }); }
  }

  function show(select, byKeyboard) {
    if (open) close(false);
    var btn = select._ctl.btn;
    var pop = document.createElement("div");
    pop.className = "ctl-pop";
    pop.id = select.id + "-pop";
    var search = select.hasAttribute("data-search");
    var filter = null;
    if (search) {
      filter = document.createElement("input");
      filter.type = "text";
      filter.className = "ctl-pop__filter";
      filter.setAttribute("role", "combobox");
      filter.setAttribute("aria-expanded", "true");
      filter.setAttribute("aria-autocomplete", "list");
      filter.setAttribute("aria-controls", pop.id + "-list");
      filter.setAttribute("aria-label", "Filter");
      filter.placeholder = select.getAttribute("data-search") || "Filter";
      filter.autocomplete = "off";
      filter.spellcheck = false;
      pop.appendChild(filter);
    }
    var list = document.createElement("div");
    list.className = "ctl-pop__list";
    list.id = pop.id + "-list";
    list.setAttribute("role", "listbox");
    list.tabIndex = -1;
    if (btn.getAttribute("aria-labelledby")) list.setAttribute("aria-labelledby", btn.getAttribute("aria-labelledby").split(" ")[0]);
    else if (select.getAttribute("aria-label")) list.setAttribute("aria-label", select.getAttribute("aria-label"));
    pop.appendChild(list);
    document.body.appendChild(pop);
    open = { select: select, btn: btn, pop: pop, list: list, filter: filter, items: [], active: -1, search: search, buffer: "", bufferAt: 0, x: -1, y: -1 };
    build("");
    btn.setAttribute("aria-expanded", "true");
    btn.setAttribute("aria-controls", list.id);
    btn.classList.add("is-open");
    place();
    if (!open) return; // the trigger was out of view
    // A keyboard open is instant; a pointer open grows from the trigger.
    if (byKeyboard) pop.classList.add("ctl-pop--instant");
    void pop.offsetWidth;
    pop.classList.add("is-open");
    var start = 0;
    for (var i = 0; i < open.items.length; i++) if (open.items[i].index === select.selectedIndex) start = i;
    if (search) {
      setActive(start, "quiet");
      // On a touch screen the keyboard stays down until the filter is tapped.
      if (coarse() && !byKeyboard) list.focus({ preventScroll: true }); else filter.focus({ preventScroll: true });
    } else setActive(start);

    pop.addEventListener("keydown", onKey);
    pop.addEventListener("click", function (e) {
      var el = e.target.closest(".ctl-opt");
      if (el) choose(Number(el.getAttribute("data-i")));
    });
    // A parked pointer does not steal the active row while the keyboard scrolls the list under it.
    pop.addEventListener("pointermove", function (e) {
      if (e.clientX === open.x && e.clientY === open.y) return;
      open.x = e.clientX; open.y = e.clientY;
      var el = e.target.closest(".ctl-opt");
      if (el) { var i = Number(el.getAttribute("data-i")); if (i !== open.active) setActive(i, "hover"); }
    });
    if (filter) filter.addEventListener("input", function () { build(filter.value); open.active = -1; setActive(0, "quiet"); place(); });
  }

  function close(focusBtn) {
    if (!open) return;
    var o = open;
    open = null;
    o.btn.setAttribute("aria-expanded", "false");
    o.btn.classList.remove("is-open");
    o.pop.remove();
    if (focusBtn && o.btn.isConnected) o.btn.focus({ preventScroll: true });
  }

  function choose(i) {
    var o = open;
    if (!o || !o.items[i]) return;
    var select = o.select, id = select.id;
    var index = o.items[i].index;
    var changed = select.selectedIndex !== index;
    close(true);
    if (!changed) return;
    select.selectedIndex = index;
    redraw(select);
    select.dispatchEvent(new Event("input", { bubbles: true }));
    select.dispatchEvent(new Event("change", { bubbles: true }));
    // A page that redraws on change replaces the control: focus goes to the new one.
    requestAnimationFrame(function () {
      if (select._ctl.btn.isConnected) return;
      var again = document.getElementById(id);
      if (again && again._ctl) again._ctl.btn.focus({ preventScroll: true });
    });
  }

  function onKey(e) {
    var o = open;
    if (!o) return;
    var key = e.key;
    if (key === "Escape") { e.preventDefault(); e.stopPropagation(); close(true); return; }
    if (key === "Tab") { close(true); return; } // focus is back on the button; Tab moves on from there
    if (key === "ArrowDown") { e.preventDefault(); setActive(o.active + 1); return; }
    if (key === "ArrowUp") { e.preventDefault(); setActive(o.active - 1); return; }
    if (key === "Enter") { e.preventDefault(); choose(o.active); return; }
    if (o.search) return; // every other key types into the filter
    if (key === "Home") { e.preventDefault(); setActive(0); return; }
    if (key === "End") { e.preventDefault(); setActive(o.items.length - 1); return; }
    if (key === " " && !o.buffer) { e.preventDefault(); choose(o.active); return; }
    if (key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey) {
      e.preventDefault();
      var now = Date.now();
      if (now - o.bufferAt > 600) o.buffer = "";
      o.bufferAt = now;
      o.buffer += key.toLowerCase();
      var same = o.buffer.split("").every(function (c) { return c === o.buffer[0]; });
      var needle = same ? o.buffer[0] : o.buffer;
      var from = same ? o.active + 1 : o.active;
      for (var n = 0; n < o.items.length; n++) {
        var at = (from + n) % o.items.length;
        if (o.items[at].text.indexOf(needle) === 0) { setActive(at); break; }
      }
    }
  }

  document.addEventListener("pointerdown", function (e) {
    if (!open) return;
    if (open.pop.contains(e.target) || open.btn.contains(e.target)) return;
    close(false);
  }, true);
  window.addEventListener("scroll", function (e) {
    if (open && !open.pop.contains(e.target)) place();
  }, true);
  window.addEventListener("resize", place);
  window.addEventListener("blur", function () { close(false); });

  // ---------------------------------------------------------------- sliders and colours

  function fill(range) {
    var min = Number(range.min || 0), max = Number(range.max || 100), v = Number(range.value);
    var pct = max > min ? ((v - min) / (max - min)) * 100 : 0;
    range.style.setProperty("--ctl-fill", Math.max(0, Math.min(100, pct)) + "%");
  }

  document.addEventListener("input", function (e) {
    var t = e.target;
    if (!t || !t.classList) return;
    if (t.classList.contains("ctl-range")) fill(t);
    else if (t.type === "color" && t.parentNode && t.parentNode.classList.contains("ctl-color")) {
      var hex = t.parentNode.querySelector(".ctl-color__hex");
      if (hex && hex !== document.activeElement) hex.value = t.value;
    }
  });
  document.addEventListener("change", function (e) {
    var t = e.target;
    // A select changed from script keeps its button's label right.
    if (t && t._ctl) redraw(t);
    if (!t || !t.classList || !t.classList.contains("ctl-color__hex")) return;
    var swatch = t.parentNode.querySelector('input[type="color"]');
    var v = t.value.trim();
    if (/^[0-9a-f]{6}$/i.test(v)) v = "#" + v;
    if (/^#[0-9a-f]{3}$/i.test(v)) v = "#" + v[1] + v[1] + v[2] + v[2] + v[3] + v[3];
    if (!swatch || !/^#[0-9a-f]{6}$/i.test(v)) { t.setAttribute("aria-invalid", "true"); return; }
    t.removeAttribute("aria-invalid");
    t.value = v.toLowerCase();
    swatch.value = v.toLowerCase();
    swatch.dispatchEvent(new Event("input", { bubbles: true }));
    swatch.dispatchEvent(new Event("change", { bubbles: true }));
  });

  // ---------------------------------------------------------------- the page side

  function each(root, selector, fn) {
    if (root.matches && root.matches(selector)) fn(root);
    Array.prototype.forEach.call(root.querySelectorAll(selector), fn);
  }

  function enhance(root) {
    root = root || document;
    each(root, "select.ctl-select", upgradeSelect);
    each(root, "input.ctl-range", fill);
  }

  function sync(root) {
    root = root || document;
    each(root, "select.ctl-select", redraw);
    each(root, "input.ctl-range", fill);
  }

  function watch(root) {
    enhance(root);
    if (!window.MutationObserver) return;
    var queued = false;
    new MutationObserver(function () {
      if (queued) return;
      queued = true;
      Promise.resolve().then(function () {
        queued = false;
        if (open && !open.select.isConnected) close(false);
        enhance(root);
      });
    }).observe(root, { childList: true, subtree: true });
  }

  // Markup for the controls, for pages that write HTML as text. Every value is escaped.
  function attrs(o) {
    return Object.keys(o || {}).map(function (k) {
      if (o[k] === false || o[k] == null) return "";
      return " " + k + (o[k] === true ? "" : '="' + esc(o[k]) + '"');
    }).join("");
  }

  var html = {
    // options: [[value, label, note]]. o: { id, value, label (aria-label), attrs, search }
    select: function (options, o) {
      o = o || {};
      return '<select class="ctl-select"' + attrs({ id: o.id, "aria-label": o.label, "data-search": o.search }) + attrs(o.attrs) + ">" +
        options.map(function (opt) {
          return "<option" + attrs({ value: opt[0], selected: String(opt[0]) === String(o.value), "data-note": opt[2] }) + ">" + esc(opt[1]) + "</option>";
        }).join("") + "</select>";
    },
    // A segmented control: one of a few, as radios inside the site's .seg.
    // o: { name, value, label, labelledby, attrs (on every input), fill }
    seg: function (options, o) {
      o = o || {};
      return '<span class="seg' + (o.fill ? " seg--fill" : "") + '" role="radiogroup"' + attrs({ "aria-label": o.label, "aria-labelledby": o.labelledby }) + ">" +
        options.map(function (opt) {
          return '<label class="seg__b"' + attrs({ "data-label": opt[1] }) + '><input type="radio" class="seg__in"' +
            attrs({ name: o.name, value: opt[0], checked: String(opt[0]) === String(o.value) }) + attrs(o.attrs) + ">" + esc(opt[1]) + "</label>";
        }).join("") + "</span>";
    },
    // o: { checked, attrs, id }. `label` is text; `extra` is trusted markup after it.
    check: function (label, o, extra) {
      o = o || {};
      return '<label class="ctl-check"><input type="checkbox"' + attrs({ id: o.id, checked: !!o.checked }) + attrs(o.attrs) +
        '><span class="ctl-check__box" aria-hidden="true"></span><span class="ctl-check__text">' + esc(label) + (extra || "") + "</span></label>";
    },
    toggle: function (label, o) {
      o = o || {};
      return '<label class="ctl-switch"><input type="checkbox" role="switch"' + attrs({ id: o.id, checked: !!o.checked, "aria-label": o.label }) + attrs(o.attrs) +
        '><span class="ctl-switch__track" aria-hidden="true"></span>' + (label ? '<span class="ctl-switch__text">' + esc(label) + "</span>" : "") + "</label>";
    }
  };

  window.SigilControls = { enhance: enhance, watch: watch, sync: sync, close: function () { close(false); }, html: html, esc: esc };
})();
