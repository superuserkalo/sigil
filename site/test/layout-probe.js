// Layout probe: plain JavaScript run inside a page. It reports mechanical layout defects and
// returns them as a list of { kind, where, detail }. Nothing here judges taste; it finds boxes
// that collide, overflow or scroll sideways, so a person does not have to hunt for them.
//
// Run it from the console (paste the file, then `layoutProbe()`), or over every page and width
// with `node site/test/layout-run.mjs` (see that file).
//
// Checks:
//   hscroll     the page scrolls sideways, or an element sticks out past the viewport
//   overflow    an element is wider than the box of its parent (and the parent does not scroll)
//   overlap     two sibling boxes in normal flow intersect
//   clipped     text cut off by overflow: hidden (an ellipsis hiding a value)
//   target      a pressable control under 40 px tall, or under 24 px wide (a short word in a
//               40 px line is fine), on touch widths only (<= 640)
//   image       an <img> without width and height attributes (layout shift)
//   heading     a heading level is skipped (h2 to h4), or the page has no single h1
//   anchor      an in-page link lands with its target under the sticky bars (first 12 per page)
//
// An element (or an ancestor) can opt out of one check with data-probe-ok="overflow overlap ...".
(function () {
  "use strict";

  function describe(el) {
    if (!el || el.nodeType !== 1) return String(el);
    var s = el.tagName.toLowerCase();
    if (el.id) s += "#" + el.id;
    var cls = (el.getAttribute("class") || "").trim().split(/\s+/).filter(Boolean).slice(0, 3);
    if (cls.length) s += "." + cls.join(".");
    return s;
  }
  function path(el) {
    var parts = [];
    for (var n = el, i = 0; n && n.nodeType === 1 && i < 4; n = n.parentElement, i++) parts.unshift(describe(n));
    return parts.join(" > ");
  }
  function allowed(el, kind) {
    for (var n = el; n && n.nodeType === 1; n = n.parentElement) {
      var ok = n.getAttribute("data-probe-ok");
      if (ok && (" " + ok + " ").indexOf(" " + kind + " ") !== -1) return true;
    }
    return false;
  }
  function visible(el, cs) {
    if (cs.display === "none" || cs.visibility === "hidden" || cs.visibility === "collapse") return false;
    // Inside a closed details element (or any content-visibility: hidden subtree).
    if (el.checkVisibility && !el.checkVisibility()) return false;
    var r = el.getBoundingClientRect();
    return r.width > 0.5 && r.height > 0.5;
  }
  // Hidden from sight on purpose (the visually-hidden pattern, or a closed details).
  function screenReaderOnly(el, cs) {
    return cs.position === "absolute" && (cs.clip !== "auto" || cs.clipPath !== "none") ||
      (el.getBoundingClientRect().width <= 1.5 && cs.overflow === "hidden");
  }
  function scrolls(cs) {
    return /(auto|scroll|hidden|clip)/.test(cs.overflowX);
  }
  function inClippedAncestor(el) {
    for (var n = el.parentElement; n && n !== document.documentElement; n = n.parentElement) {
      var cs = getComputedStyle(n);
      if (n !== document.body && scrolls(cs)) return n;
    }
    return null;
  }

  function probe(options) {
    options = options || {};
    var out = [];
    var vw = document.documentElement.clientWidth;
    var add = function (kind, el, detail) {
      if (el && allowed(el, kind)) return;
      out.push({ kind: kind, where: el ? path(el) : "page", detail: detail });
    };

    // hscroll: the document itself.
    var sw = Math.max(document.documentElement.scrollWidth, document.body.scrollWidth);
    if (sw > vw + 1) add("hscroll", null, "document is " + sw + " px wide in a " + vw + " px viewport");

    var els = Array.prototype.slice.call(document.body.querySelectorAll("*"));
    var styles = new Map();
    var style = function (el) {
      var s = styles.get(el);
      if (!s) { s = getComputedStyle(el); styles.set(el, s); }
      return s;
    };

    els.forEach(function (el) {
      var tag = el.tagName;
      if (tag === "SCRIPT" || tag === "STYLE" || tag === "BR" || tag === "COL" || tag === "COLGROUP") return;
      var cs = style(el);
      if (!visible(el, cs) || screenReaderOnly(el, cs)) return;
      var r = el.getBoundingClientRect();

      // hscroll: an element past the viewport edge that no scroll container holds.
      if ((r.right > vw + 1 || r.left < -1) && cs.position !== "fixed" && !inClippedAncestor(el)) {
        add("hscroll", el, "spans " + Math.round(r.left) + " to " + Math.round(r.right) + " in a " + vw + " px viewport");
      }

      // overflow: wider than the parent's box.
      var p = el.parentElement;
      if (p && p !== document.body && cs.position !== "absolute" && cs.position !== "fixed") {
        var ps = style(p);
        if (!scrolls(ps) && ps.display !== "contents" && ps.display !== "inline") {
          var pr = p.getBoundingClientRect();
          if (pr.width > 0 && (r.right > pr.right + 1.5 || r.left < pr.left - 1.5)) {
            add("overflow", el, Math.round(r.width) + " px wide in a " + Math.round(pr.width) + " px parent (" +
              describe(p) + "), out by " + Math.round(Math.max(r.right - pr.right, pr.left - r.left)) + " px");
          }
        }
      }

      // clipped: text cut by overflow hidden.
      if (/(hidden|clip)/.test(cs.overflowX) && el.scrollWidth > el.clientWidth + 1 && el.textContent.trim() &&
          el.children.length <= 3 && cs.whiteSpace.indexOf("nowrap") !== -1) {
        add("clipped", el, JSON.stringify(el.textContent.trim().slice(0, 40)) + " needs " + el.scrollWidth +
          " px, has " + el.clientWidth);
      }

      // image: no intrinsic size reserved.
      if (tag === "IMG" && (!el.getAttribute("width") || !el.getAttribute("height"))) {
        add("image", el, "no width and height attributes");
      }

      // target: small pressable control on touch widths.
      if (vw <= 640 && /^(A|BUTTON|INPUT|SELECT|SUMMARY|TEXTAREA)$/.test(tag)) {
        var inProse = tag === "A" && /^(inline)$/.test(cs.display) && p &&
          /^(P|LI|DD|TD|SPAN|FIGCAPTION|TH|H1|H2|H3|H4|DT|LABEL)$/.test(p.tagName) &&
          p.textContent.trim().length > el.textContent.trim().length + 12;
        if (!inProse && !(tag === "INPUT" && el.type === "hidden") && (r.height < 39.5 || r.width < 23.5)) {
          add("target", el, Math.round(r.width) + " by " + Math.round(r.height) + " px");
        }
      }

      // overlap: sibling boxes in flow that intersect.
      if (p && el.children.length >= 0) {
        var kids = el.children;
        if (kids.length > 1 && kids.length <= 400) {
          var boxes = [];
          for (var i = 0; i < kids.length; i++) {
            var k = kids[i], ks = style(k);
            if (!visible(k, ks) || screenReaderOnly(k, ks)) continue;
            if (ks.position === "absolute" || ks.position === "fixed" || ks.position === "sticky") continue;
            if (/^(TR|TD|TH|TBODY|THEAD|TFOOT|COL|COLGROUP|OPTION|BR|SCRIPT)$/.test(k.tagName)) continue;
            var rects = ks.display === "inline" ? Array.prototype.slice.call(k.getClientRects()) : [k.getBoundingClientRect()];
            boxes.push({ el: k, rects: rects, slack: ks.display === "inline" ? 4 : 1 });
          }
          for (var a = 0; a < boxes.length; a++) {
            for (var b = a + 1; b < boxes.length && b < a + 12; b++) {
              var hit = null, slack = Math.max(boxes[a].slack, boxes[b].slack);
              boxes[a].rects.forEach(function (ra) {
                boxes[b].rects.forEach(function (rb) {
                  var w = Math.min(ra.right, rb.right) - Math.max(ra.left, rb.left);
                  var h = Math.min(ra.bottom, rb.bottom) - Math.max(ra.top, rb.top);
                  if (w > slack && h > slack) hit = Math.round(w) + " by " + Math.round(h) + " px";
                });
              });
              if (hit && !allowed(boxes[a].el, "overlap") && !allowed(boxes[b].el, "overlap")) {
                out.push({ kind: "overlap", where: path(boxes[a].el),
                  detail: describe(boxes[a].el) + " and " + describe(boxes[b].el) + " share " + hit });
              }
            }
          }
        }
      }
    });

    // heading: order and a single h1.
    var hs = Array.prototype.slice.call(document.querySelectorAll("h1, h2, h3, h4, h5, h6")).filter(function (h) {
      return style(h).display !== "none";
    });
    var h1 = hs.filter(function (h) { return h.tagName === "H1"; }).length;
    if (h1 !== 1) add("heading", null, h1 + " h1 elements");
    var last = 0;
    hs.forEach(function (h) {
      var lv = +h.tagName.slice(1);
      if (last && lv > last + 1) add("heading", h, "h" + last + " is followed by h" + lv + " (" + h.textContent.trim().slice(0, 40) + ")");
      last = lv;
    });

    if (options.anchors === false) return Promise.resolve(out);

    // anchor: follow in-page links and see where the target lands against the sticky bars.
    var seen = {}, targets = [];
    Array.prototype.forEach.call(document.querySelectorAll('a[href^="#"]'), function (a) {
      var id = decodeURIComponent(a.getAttribute("href").slice(1));
      if (!id || seen[id] || id === "main" || id === "top") return;
      var t = document.getElementById(id);
      if (!t) { add("anchor", a, "no element with id " + id); seen[id] = 1; return; }
      var ts = getComputedStyle(t);
      if (ts.display === "none" || t.closest("[hidden]")) return;
      seen[id] = 1;
      if (targets.length < 12) targets.push(t);
    });
    var html = document.documentElement;
    var smooth = html.style.scrollBehavior;
    html.style.scrollBehavior = "auto";
    var startY = window.scrollY;
    targets.forEach(function (t) {
      t.scrollIntoView();
      var covered = 0;
      Array.prototype.forEach.call(document.querySelectorAll("*"), function (s) {
        var ss = getComputedStyle(s);
        if (ss.position !== "sticky" && ss.position !== "fixed") return;
        if (ss.display === "none" || s.contains(t)) return;
        var sr = s.getBoundingClientRect();
        if (sr.height > 0 && sr.top <= 1 && sr.width > window.innerWidth * 0.5) covered = Math.max(covered, sr.bottom);
        // A bar stuck below the top bar counts as well.
        else if (sr.height > 0 && sr.top < 200 && sr.width > window.innerWidth * 0.5 && parseFloat(ss.top) >= 0 &&
                 Math.abs(sr.top - parseFloat(ss.top)) < 1.5) covered = Math.max(covered, sr.bottom);
      });
      var tr = t.getBoundingClientRect();
      var atEnd = window.scrollY + window.innerHeight >= html.scrollHeight - 2;
      if (tr.top < covered - 1 && !(atEnd && tr.top >= 0 && tr.top > covered - 1)) {
        add("anchor", t, "lands at " + Math.round(tr.top) + " px, under sticky chrome that ends at " + Math.round(covered) + " px");
      }
    });
    window.scrollTo(0, startY);
    html.style.scrollBehavior = smooth;
    return Promise.resolve(out);
  }

  window.layoutProbe = probe;
})();
