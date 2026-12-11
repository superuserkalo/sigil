// Layout probe for /deadlock-config (and any other page). Runs in the page: paste it into the
// console, or let site/test/configs-layout.run.cjs drive it through headless Chrome at several
// widths. It scrolls through the page and reports:
//   overlaps:  two visible sibling blocks whose boxes intersect (the "Console line drawn on top of
//              the Community crosshairs grid" class of bug, which only shows once a sticky block
//              has scrolled over its neighbour);
//   overflows: an element that sticks out of its container (sideways or downwards), or holds
//              content wider than itself without scrolling or an ellipsis;
//   hidden:    text or a control with something else drawn on top of it, whatever the two are to
//              each other in the tree (bars marked data-sticky-bar and the site header are meant
//              to cover what scrolls under them and do not count);
//   covered:   a control hidden under a fixed bar when scrolled as far as it goes;
//   hscroll:   the page scrolls sideways.
// Returns a Promise of { width, overlaps, overflows, hidden, covered, hscroll }.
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

  function scan(root, found, tolerance) {
    var all = [root].concat(Array.prototype.slice.call(root.querySelectorAll("*")));
    all.forEach(function (parent) {
      if (parent.closest("svg") || parent.closest("[hidden]") || parent.closest("[data-probe-skip]")) return;
      var pcs = getComputedStyle(parent);
      if (pcs.display === "none") return;
      var kids = [];
      for (var i = 0; i < parent.children.length; i++) {
        var k = parent.children[i];
        var cs = getComputedStyle(k);
        // A bar that is meant to stay put over what scrolls under it is not an overlap.
        if (block(k, cs) && !k.hasAttribute("data-sticky-bar")) kids.push({ el: k, r: k.getBoundingClientRect(), cs: cs });
      }
      for (var a = 0; a < kids.length; a++) {
        for (var b = a + 1; b < kids.length; b++) {
          var x = Math.min(kids[a].r.right, kids[b].r.right) - Math.max(kids[a].r.left, kids[b].r.left);
          var y = Math.min(kids[a].r.bottom, kids[b].r.bottom) - Math.max(kids[a].r.top, kids[b].r.top);
          if (x > tolerance && y > tolerance) {
            var key = describe(kids[a].el) + " x " + describe(kids[b].el);
            if (!found.overlaps[key]) found.overlaps[key] = { a: describe(kids[a].el), b: describe(kids[b].el), by: Math.round(x) + "x" + Math.round(y), scrollY: Math.round(scrollY) };
          }
        }
      }
      // Sideways overflow of a child out of this box.
      var clips = pcs.overflowX !== "visible";
      var pr = parent.getBoundingClientRect();
      var clipsY = pcs.overflowY !== "visible";
      kids.forEach(function (kid) {
        if (!clips && (kid.r.right > pr.right + tolerance || kid.r.left < pr.left - tolerance)) {
          var key = describe(kid.el) + " out of " + describe(parent);
          if (!found.overflows[key]) found.overflows[key] = { el: describe(kid.el), container: describe(parent), by: Math.round(Math.max(kid.r.right - pr.right, pr.left - kid.r.left)) + " px sideways" };
        }
        // Downwards: the box is shorter than what it holds, so the rest lands on whatever follows.
        if (!clipsY && parent !== root && pcs.display !== "inline" && kid.cs.position !== "sticky" && kid.r.bottom > pr.bottom + tolerance + 1) {
          var keyY = describe(kid.el) + " below " + describe(parent);
          if (!found.overflows[keyY]) found.overflows[keyY] = { el: describe(kid.el), container: describe(parent), by: Math.round(kid.r.bottom - pr.bottom) + " px downwards" };
        }
      });
      // Content wider than its own box, cut off or spilling.
      if (parent.scrollWidth > parent.clientWidth + tolerance && parent.clientWidth > 0 && shown(parent, pcs) && pcs.display !== "inline") {
        var scrolls = pcs.overflowX === "auto" || pcs.overflowX === "scroll";
        var ellipsis = pcs.textOverflow === "ellipsis" && pcs.overflowX === "hidden";
        var hiddenText = pcs.clip !== "auto" || parent.clientWidth <= 2;
        if (!scrolls && !ellipsis && !hiddenText && parent !== document.documentElement && parent !== document.body) {
          var key2 = describe(parent) + " content";
          if (!found.overflows[key2]) found.overflows[key2] = { el: describe(parent), container: "(its own content)", by: (parent.scrollWidth - parent.clientWidth) + " px sideways" };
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
        var wrap = el.closest("label, [data-ctl]");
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
      return cs.position === "fixed" && shown(el, cs) && el.getBoundingClientRect().width > innerWidth * 0.6;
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
        if (x > 2 && y > 2) found.covered[describe(el)] = { el: describe(el), under: describe(bar) };
      });
    });
  }

  function frame() { return new Promise(function (ok) { requestAnimationFrame(function () { setTimeout(ok, 30); }); }); }

  window.cbLayoutProbe = async function (options) {
    options = options || {};
    var root = document.querySelector(options.root || "main") || document.body;
    var tolerance = options.tolerance == null ? 1.5 : options.tolerance;
    var found = { overlaps: {}, overflows: {}, hidden: {}, covered: {} };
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
      hscroll: document.documentElement.scrollWidth > innerWidth + 1 ? document.documentElement.scrollWidth - innerWidth : 0,
      overlaps: values(found.overlaps),
      overflows: values(found.overflows),
      hidden: values(found.hidden),
      covered: values(found.covered)
    };
  };
})();
