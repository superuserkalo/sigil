// The controls of /deadlock-config and /server-hosting (config-builder.css): the slider, the
// sliding block of a segmented control, a number that springs to its value, and the springs the
// CSS uses. No browser-drawn control: each is a button or a div with its ARIA role. Browser only
// (window.SigilUI).
(function () {
  "use strict";

  var reduce = window.matchMedia ? window.matchMedia("(prefers-reduced-motion: reduce)") : { matches: false };
  function $(s, r) { return (r || document).querySelector(s); }
  function $$(s, r) { return Array.prototype.slice.call((r || document).querySelectorAll(s)); }
  function esc(s) {
    return String(s == null ? "" : s).replace(/[&<>"']/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c];
    });
  }
  function clamp(v, lo, hi) { return Math.max(lo, Math.min(hi, v)); }

  // A damped spring sampled into a CSS linear() curve, so a slide can overshoot a little and
  // still be a transition (it can be turned round mid-flight).
  function springCurve(zeta) {
    var w = 6.9 / zeta, wd = w * Math.sqrt(1 - zeta * zeta), pts = [];
    for (var i = 0; i <= 40; i++) {
      var t = i / 40;
      var x = 1 - Math.exp(-zeta * w * t) * (Math.cos(wd * t) + ((zeta * w) / wd) * Math.sin(wd * t));
      pts.push(i === 40 ? "1" : x.toFixed(4));
    }
    return "linear(" + pts.join(", ") + ")";
  }
  if (window.CSS && CSS.supports && CSS.supports("transition-timing-function", "linear(0, 1)")) {
    // Small things bounce, slides overshoot a little, big surfaces settle.
    document.documentElement.style.setProperty("--spring-pop", springCurve(0.45));
    document.documentElement.style.setProperty("--spring", springCurve(0.72));
    document.documentElement.style.setProperty("--spring-soft", springCurve(0.86));
  }

  // A number that springs to its value: no overshoot, keeps its speed when the target changes.
  function Num(el, fmt) { this.el = el; this.fmt = fmt; this.x = null; this.v = 0; this.to = 0; this.raf = 0; this.last = 0; }
  Num.prototype.set = function (to) {
    this.to = to;
    if (this.x === null || reduce.matches || document.hidden) {
      if (this.raf) { cancelAnimationFrame(this.raf); this.raf = 0; }
      this.x = to; this.v = 0; this.el.textContent = this.fmt(to);
      return;
    }
    if (this.raf) return;
    var self = this;
    this.last = performance.now();
    this.raf = requestAnimationFrame(function step(now) {
      var dt = Math.min(0.032, (now - self.last) / 1000);
      self.last = now;
      var k = 210, c = 29; // critically damped
      for (var i = 0; i < 2; i++) {
        self.v += (-k * (self.x - self.to) - c * self.v) * (dt / 2);
        self.x += self.v * (dt / 2);
      }
      var span = Math.max(1, Math.abs(self.to));
      if (Math.abs(self.x - self.to) < span * 0.0008 && Math.abs(self.v) < span * 0.01) { self.x = self.to; self.v = 0; self.raf = 0; }
      else self.raf = requestAnimationFrame(step);
      self.el.textContent = self.fmt(self.x);
    });
  };

  // The app's slider (rust/crates/desktop/src/ui/parts.rs): 24 high, an 8 px slot track, a 4 px
  // fill inside it, a 12 by 16 block knob. Marks sit on the track with a word under them: the
  // config's own value, stock, a default. def: { min, max, step, value, fmt, ends: [left, right],
  // marks: [{ v, label }], stops (a tick at every step), label, onInput(value), onDone(value) }.
  function Slider(el, def) {
    this.el = el; this.def = def;
    var self = this, span = def.max - def.min;
    var frac = function (v) { return span ? clamp((v - def.min) / span, 0, 1) : 0; };
    this.frac = frac;
    this.value = this.snap(def.value);
    var marks = (def.marks || []).filter(function (k) { return k.v >= def.min - 1e-9 && k.v <= def.max + 1e-9; });
    // Two marks too close to read: the later one keeps its word.
    marks = marks.filter(function (k, i) { return !marks.slice(i + 1).some(function (o) { return Math.abs(frac(o.v) - frac(k.v)) < 0.12; }); });
    var ticks = "";
    if (def.stops) for (var v = def.min; v <= def.max + 1e-9; v += def.step) ticks += '<span class="sl__tick" style="--m:' + frac(v).toFixed(4) + '"></span>';
    // An end word gives way to a mark whose word would reach it (about 6 px a letter on a 300 px track).
    var near = function (f) { return marks.some(function (k) { return Math.abs(frac(k.v) - f) < 0.1 + String(k.label).length * 0.011; }); };
    el.innerHTML =
      '<span class="sl__track"></span><span class="sl__fill"></span>' + ticks +
      marks.map(function (k) {
        var f = frac(k.v), side = f < 0.06 ? " sl__mark--l" : f > 0.94 ? " sl__mark--r" : "";
        return '<span class="sl__mark' + side + '" style="--m:' + f.toFixed(4) + '"><i></i><b>' + esc(k.label) + "</b></span>";
      }).join("") +
      '<span class="sl__knob"></span>' +
      (def.ends ? '<span class="sl__end sl__end--l"' + (near(0) ? " hidden" : "") + ">" + esc(def.ends[0]) + '</span><span class="sl__end sl__end--r"' + (near(1) ? " hidden" : "") + ">" + esc(def.ends[1]) + "</span>" : "");
    el.classList.add("sl");
    el.classList.toggle("sl--labels", !!(def.ends || marks.length));
    el.setAttribute("role", "slider");
    el.setAttribute("tabindex", "0");
    el.setAttribute("aria-valuemin", def.min);
    el.setAttribute("aria-valuemax", def.max);
    if (def.label) el.setAttribute("aria-label", def.label);
    this.paint();
    var drag = function (ev) {
      var r = el.getBoundingClientRect();
      self.set(def.min + clamp((ev.clientX - r.left - 6) / (r.width - 12), 0, 1) * span, true);
    };
    el.onpointerdown = function (ev) {
      if (ev.button) return;
      try { el.setPointerCapture(ev.pointerId); } catch (e) { /* a synthetic press has no pointer to capture */ }
      el.classList.add("is-drag");
      drag(ev);
      el.focus({ preventScroll: true });
    };
    el.onpointermove = function (ev) { if (el.classList.contains("is-drag")) drag(ev); };
    el.onpointerup = el.onpointercancel = function () {
      if (!el.classList.contains("is-drag")) return;
      el.classList.remove("is-drag");
      if (def.onDone) def.onDone(self.value);
    };
    el.onkeydown = function (ev) {
      var d = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1, PageUp: 10, PageDown: -10 }[ev.key];
      var to = null;
      if (ev.key === "Home") to = def.min;
      else if (ev.key === "End") to = def.max;
      else if (d) to = self.value + d * def.step;
      if (to === null) return;
      ev.preventDefault();
      ev.stopPropagation();
      self.set(to, true);
      if (def.onDone) def.onDone(self.value);
    };
  }
  Slider.prototype.snap = function (v) {
    var d = this.def;
    v = clamp(d.min + Math.round((Number(v) - d.min) / d.step) * d.step, d.min, d.max);
    var dec = (String(d.step).split(".")[1] || "").length;
    return Number(v.toFixed(dec));
  };
  Slider.prototype.set = function (v, tell) {
    v = this.snap(v);
    if (v === this.value) return;
    this.value = v;
    this.paint();
    if (tell && this.def.onInput) this.def.onInput(v);
  };
  Slider.prototype.paint = function () {
    this.el.style.setProperty("--f", this.frac(this.value).toFixed(4));
    this.el.setAttribute("aria-valuenow", this.value);
    this.el.setAttribute("aria-valuetext", this.def.fmt ? this.def.fmt(this.value) : String(this.value));
  };

  // Puts a slot's block under its checked choice. `.is-live` (transitions) comes a frame after
  // the first placement, so nothing slides in from the corner on load.
  function place(el, knobSel) {
    if (!el) return;
    var knob = $(knobSel || ".sg__knob", el);
    if (!knob) return;
    var on = $$('[aria-checked="true"], [aria-selected="true"]', el).filter(function (b) { return b.parentNode === el; })[0];
    if (!on || !on.offsetWidth) { el.classList.remove("is-set"); return; }
    knob.style.setProperty("--x", on.offsetLeft + "px");
    knob.style.setProperty("--y", on.offsetTop + "px");
    knob.style.setProperty("--w", on.offsetWidth + "px");
    knob.style.setProperty("--h", on.offsetHeight + "px");
    el.classList.add("is-set");
    if (!el.classList.contains("is-live")) requestAnimationFrame(function () { requestAnimationFrame(function () { el.classList.add("is-live"); }); });
  }
  function placeAll(root) {
    $$(".sg", root).forEach(function (s) { place(s); });
    $$(".presets, .picks", root).forEach(function (s) { place(s, ".presets__knob"); });
  }
  // Marks one child of a radio group checked.
  function check(group, value) {
    if (!group) return;
    $$("[role=radio], [role=tab]", group).forEach(function (b) {
      if (b.parentNode !== group) return;
      b.setAttribute(b.getAttribute("role") === "tab" ? "aria-selected" : "aria-checked", String(b.getAttribute("data-v") === String(value)));
    });
  }
  // A segmented control: [[value, label, sub]]. o: { label, attrs, cls, value }.
  function seg(choices, o) {
    o = o || {};
    return '<div class="sg' + (o.cls ? " " + o.cls : "") + '" role="radiogroup"' + (o.label ? ' aria-label="' + esc(o.label) + '"' : "") + (o.attrs || "") + '><span class="sg__knob" aria-hidden="true"></span>' +
      choices.map(function (c) {
        var on = String(c[0]) === String(o.value);
        return '<button class="sg__b" type="button" role="radio" aria-checked="' + on + '" tabindex="' + (on ? 0 : -1) + '" data-v="' + esc(c[0]) + '"><span>' + esc(c[1]) + "</span>" + (c[2] ? "<small>" + esc(c[2]) + "</small>" : "") + "</button>";
      }).join("") + "</div>";
  }
  // A row that is a switch: the whole row presses.
  function switchRow(label, on, attrs, extra) {
    return '<button class="rowx rowx__hit rowx--plain" type="button" role="switch" aria-checked="' + !!on + '"' + (attrs || "") + '><span class="rowx__txt"><span class="rowx__name">' + esc(label) + "</span></span>" + (extra || "") + '<span class="sw" aria-hidden="true"></span></button>';
  }

  // Arrow keys inside a radio group or a tab list move the choice, as a radio group does.
  document.addEventListener("keydown", function (ev) {
    var radio = ev.target.closest && ev.target.closest("[role=radio], [role=tab]");
    if (!radio || !radio.parentNode || !radio.parentNode.matches("[role=radiogroup], [role=tablist]")) return;
    var dir = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[ev.key];
    if (!dir) return;
    var all = $$("[role=radio], [role=tab]", radio.parentNode).filter(function (b) { return b.parentNode === radio.parentNode && !b.hidden; });
    var next = all[clamp(all.indexOf(radio) + dir, 0, all.length - 1)];
    if (next && next !== radio) { ev.preventDefault(); next.focus(); next.click(); }
  });

  window.SigilUI = { Num: Num, Slider: Slider, place: place, placeAll: placeAll, check: check, seg: seg, switchRow: switchRow, esc: esc, clamp: clamp, $: $, $$: $$, reduce: reduce };
})();
