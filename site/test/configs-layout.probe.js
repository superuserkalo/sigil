// What the site's layout probe (layout-probe.js) does not look for, because it needs scrolling:
// the config builder has blocks that stay put while the page moves (the crosshair preview, the
// rail, the bottom bar), and a block like that can end up drawn over its neighbours only after
// a scroll. This runs in the page, walks it from top to bottom and reports:
//   hidden:    text or a control with something else drawn on top of it at some scroll position,
//              whatever the two are to each other in the tree (the "Console line drawn on top of
//              the Community crosshairs grid" bug; bars marked data-sticky-bar and the site
//              header are meant to cover what scrolls under them and do not count);
//   overflows: a box shorter than what it holds, so the rest lands on whatever follows;
//   covered:   a control hidden under a fixed bar when scrolled as far as it goes.
// site/test/configs-layout.run.cjs drives it, with layout-probe.js, over every state of the
// builder. Returns a Promise of { width, overflows, hidden, covered }.
(function () {
  "use strict";

  function describe(el) {
    var s = el.tagName.toLowerCase();
    if (el.id) s += "#" + el.id;
    var cls = typeof el.className === "string" ? el.className.trim().split(/\s+/).filter(Boolean).slice(0, 3) : [];
    if (cls.length) s += "." + cls.join(".");
    var text = (el.getAttribute("aria-label") || el.textContent || "").trim().replace(/\s+/g, " ").slice(0, 40);
    return text ? s + " \"" + text + "\"" : s;
  }

  function shown(el, cs) {
    if (cs.display === "none" || cs.visibility !== "visible" || cs.display === "contents") return false;
    // What a closed <details> holds has a box but is not drawn.
    if (el.checkVisibility && !el.checkVisibility()) return false;
    var r = el.getBoundingClientRect();
    return r.width > 1 && r.height > 1;
  }

  // Only boxes that take part in the layout: not pop-ups, not screen-reader text, not inline runs.
  function block(el, cs) {
    if (cs.position === "absolute" || cs.position === "fixed") return false;
    if (cs.display === "inline") return false;
    return shown(el, cs);
  }

  // A box shorter than what it holds.
  function scan(root, found, tolerance) {
    var all = [root].concat(Array.prototype.slice.call(root.querySelectorAll("*")));
    all.forEach(function (parent) {
      if (parent === root || parent.closest("svg") || parent.closest("[hidden]") || parent.closest("[data-probe-skip]")) return;
      var pcs = getComputedStyle(parent);
      // display: contents leaves no box of its own.
      if (pcs.display === "none" || pcs.display === "contents" || pcs.display === "inline" || pcs.overflowY !== "visible") return;
      var pr = parent.getBoundingClientRect();
      for (var i = 0; i < parent.children.length; i++) {
        var k = parent.children[i];
        var cs = getComputedStyle(k);
        if (!block(k, cs) || cs.position === "sticky" || k.hasAttribute("data-sticky-bar")) continue;
        var r = k.getBoundingClientRect();
        if (r.bottom > pr.bottom + tolerance + 1) {
          var key = describe(k) + " below " + describe(parent);
          if (!found.overflows[key]) found.overflows[key] = { el: describe(k), container: describe(parent), by: Math.round(r.bottom - pr.bottom) + " px downwards" };
        }
      }
    });
  }

  // The part of an element's box that its scrolling ancestors let through.
  function visibleRect(el) {
    var r = el.getBoundingClientRect();
    var box = { left: r.left, top: r.top, right: r.right, bottom: r.bottom };
    for (var p = el.parentElement; p && p !== document.documentElement; p = p.parentElement) {
      var cs = getComputedStyle(p);
      if (cs.overflowX === "visible" && cs.overflowY === "visible") continue;
      var pr = p.getBoundingClientRect();
      box.left = Math.max(box.left, pr.left); box.right = Math.min(box.right, pr.right);
      box.top = Math.max(box.top, pr.top); box.bottom = Math.min(box.bottom, pr.bottom);
    }
    return box;
  }

  function bar(el) {
    for (var p = el; p && p !== document.body; p = p.parentElement) {
      if (p.hasAttribute("data-sticky-bar") || p.matches("header.bar")) return true;
      if (getComputedStyle(p).position === "fixed") return true;
    }
    return false;
  }

  function ownText(el) {
    for (var i = 0; i < el.childNodes.length; i++) {
      var n = el.childNodes[i];
      if (n.nodeType === 3 && n.textContent.trim().length > 1) return true;
    }
    return false;
  }

  function hidden(root, found) {
    var all = root.querySelectorAll("*");
    Array.prototype.forEach.call(all, function (el) {
      if (el.closest("svg") || el.closest("[hidden]") || el.closest("[data-probe-skip]")) return;
      var control = el.matches("a[href], button, input, select, textarea, summary");
      if (!control && !ownText(el)) return;
      var cs = getComputedStyle(el);
      if (!shown(el, cs) || cs.opacity === "0" || cs.pointerEvents === "none" || cs.clip !== "auto") return;
      if (bar(el)) return;
      var box = visibleRect(el);
      var w = box.right - box.left, hgt = box.bottom - box.top;
      if (w < 4 || hgt < 4) return;
      var points = [[0.5, 0.5], [0.2, 0.5], [0.8, 0.5]];
      for (var i = 0; i < points.length; i++) {
        var x = box.left + w * points[i][0], y = box.top + hgt * points[i][1];
        if (x < 0 || y < 0 || x >= innerWidth || y >= innerHeight) continue;
        var top = document.elementFromPoint(x, y);
        if (!top || top === el || el.contains(top) || top.contains(el)) continue;
        if (bar(top)) continue;
        // A drawn control sits on its own input: both live in one label or one control wrapper.
        var wrap = el.closest("[data-ctl]") || el.closest("label");
        if (wrap && wrap.contains(top)) continue;
        var key = describe(el) + " under " + describe(top);
        if (!found.hidden[key]) found.hidden[key] = { el: describe(el), under: describe(top), scrollY: Math.round(scrollY) };
        break;
      }
    });
  }

  function covered(root, found) {
    var bars = Array.prototype.filter.call(document.querySelectorAll("body *"), function (el) {
      var cs = getComputedStyle(el);
      var r = el.getBoundingClientRect();
      // A bar, not the backdrop of an open sheet or dialog (that one is meant to cover the page).
      return cs.position === "fixed" && shown(el, cs) && r.width > innerWidth * 0.6 && r.height < innerHeight * 0.5 && !el.closest("[aria-modal=true]");
    });
    if (!bars.length) return;
    var controls = root.querySelectorAll("a[href], button, input, select, textarea, summary, [tabindex]");
    Array.prototype.forEach.call(controls, function (el) {
      var cs = getComputedStyle(el);
      if (!shown(el, cs) || el.closest("[hidden]")) return;
      var r = el.getBoundingClientRect();
      if (r.bottom < 0 || r.top > innerHeight) return;
      bars.forEach(function (bar) {
        if (bar.contains(el)) return;
        var br = bar.getBoundingClientRect();
        var y = Math.min(r.bottom, br.bottom) - Math.max(r.top, br.top);
        var x = Math.min(r.right, br.right) - Math.max(r.left, br.left);
        if (x <= 2 || y <= 2) return;
        // Covered only if the bar is what is drawn there (a sheet above the bar is not under it).
        var top = document.elementFromPoint(Math.max(r.left, br.left) + x / 2, Math.max(r.top, br.top) + y / 2);
        if (top && bar.contains(top)) found.covered[describe(el)] = { el: describe(el), under: describe(bar) };
      });
    });
  }

  function frame() { return new Promise(function (ok) { requestAnimationFrame(function () { setTimeout(ok, 30); }); }); }

  window.cbLayoutProbe = async function (options) {
    options = options || {};
    var root = document.querySelector(options.root || "main") || document.body;
    var tolerance = options.tolerance == null ? 1.5 : options.tolerance;
    var found = { overflows: {}, hidden: {}, covered: {} };
    var start = scrollY;
    var max = document.documentElement.scrollHeight - innerHeight;
    var step = Math.max(120, Math.round(innerHeight * 0.4));
    for (var y = 0; ; y += step) {
      scrollTo({ left: 0, top: Math.min(y, max), behavior: "instant" });
      await frame();
      scan(root, found, tolerance);
      hidden(root, found);
      if (y >= max) break;
    }
    covered(document.body, found);
    scrollTo({ left: 0, top: start, behavior: "instant" });
    var values = function (o) { return Object.keys(o).map(function (k) { return o[k]; }); };
    return {
      width: innerWidth,
      overflows: values(found.overflows),
      hidden: values(found.hidden),
      covered: values(found.covered)
    };
  };
})();
