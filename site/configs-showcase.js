// Showcase media, freshness and the field of view picture for sigilmods.app/deadlock-config.
//
// Media: site/data/showcase.json maps an option id to a poster and an optional looping clip under
// site/img/showcase/. Ids: "config:<config id>", "set:<convar>" or "set:<convar>=<value>" for a
// Settings or HUD row, and "fov" for the wide screenshot behind the field of view picture. An
// option with no entry shows no media slot at all. docs/runbooks/showcase-captures.md lists the
// captures; dropping the files in and adding the entry is all it takes.
//
// Clips load nothing until they play (preload none, no poster on the video: the poster is a lazy
// <img>). They play while hovered or focused, or on a touch screen while mostly in view, and pause
// off screen. With reduced motion asked for, only the poster is drawn.
//
// Field of view: the width the camera sees at any distance grows with tan(fov / 2). That ratio
// does not depend on whether the setting names a horizontal or a vertical angle, so the numbers
// here hold either way.
//
// Runs in the browser (window.SigilShowcase) and in Node (module.exports) for the tests.
(function (root) {
  "use strict";

  var BASE = "/img/showcase/";
  // Pack mode rows take "pack:<row>" and "pack:<row>:<version>" (configs-pack-view.js).
  var ID = /^(config:[a-z0-9][a-z0-9-]{0,63}|set:[a-z0-9_]{1,80}(=[A-Za-z0-9._-]{1,32})?|fov|pack:[a-z0-9][a-z0-9-]{0,63}(:[a-z0-9][a-z0-9._-]{0,31})?)$/;
  var NAME = /^[a-z0-9][a-z0-9._-]{0,95}$/;
  var KINDS = { poster: /\.(webp|avif|jpg|jpeg|png)$/, webm: /\.webm$/, mp4: /\.mp4$/ };

  function esc(text) {
    return String(text).replace(/[&<>"']/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c];
    });
  }

  function fileOk(name, kind) {
    return typeof name === "string" && NAME.test(name) && name.indexOf("..") === -1 && KINDS[kind].test(name);
  }

  // The manifest, checked entry by entry: a bad entry is left out (and named in `dropped`), the
  // rest still show. Only plain file names under BASE are taken, never a path or an address.
  function parse(json) {
    var out = { items: Object.create(null), dropped: [] };
    var items = json && typeof json === "object" && json.items && typeof json.items === "object" ? json.items : {};
    Object.keys(items).forEach(function (id) {
      var e = items[id];
      var why = "";
      if (!ID.test(id)) why = "unknown id";
      else if (!e || typeof e !== "object") why = "not an entry";
      else if (!fileOk(e.poster, "poster")) why = "poster must be a .webp, .avif, .jpg or .png file name";
      else if (e.webm != null && !fileOk(e.webm, "webm")) why = "webm must be a .webm file name";
      else if (e.mp4 != null && !fileOk(e.mp4, "mp4")) why = "mp4 must be a .mp4 file name";
      else if (typeof e.alt !== "string" || !e.alt.trim() || e.alt.length > 240) why = "alt text is required (up to 240 characters)";
      else if (!(e.w > 0 && e.h > 0 && e.w <= 7680 && e.h <= 4320 && e.w % 1 === 0 && e.h % 1 === 0)) why = "w and h must be the poster's size in pixels";
      else if (id === "fov" && !(e.shotFov >= 50 && e.shotFov <= 150)) why = "fov needs shotFov, the field of view it was captured at (50 to 150)";
      if (why) { out.dropped.push(id + ": " + why); return; }
      var entry = { poster: BASE + e.poster, alt: e.alt.trim(), w: e.w, h: e.h };
      if (e.webm) entry.webm = BASE + e.webm;
      if (e.mp4) entry.mp4 = BASE + e.mp4;
      if (id === "fov") entry.shotFov = Number(e.shotFov);
      out.items[id] = entry;
    });
    return out;
  }

  // The first of `ids` the manifest has.
  function lookup(manifest, ids) {
    if (!manifest) return null;
    for (var i = 0; i < ids.length; i++) if (manifest.items[ids[i]]) return manifest.items[ids[i]];
    return null;
  }

  // The media for a slot. `tag` is the wrapper element ("span" inside a label, "div" elsewhere);
  // `still` draws the poster only.
  function mediaHtml(entry, o) {
    if (!entry) return "";
    o = o || {};
    var tag = o.tag || "div";
    var clip = !o.still && (entry.webm || entry.mp4);
    var out = "<" + tag + ' class="sc' + (o.cls ? " " + o.cls : "") + '" style="aspect-ratio:' + entry.w + " / " + entry.h + '"' + (clip ? " data-sc" : "") + ">" +
      '<img class="sc__img" src="' + esc(entry.poster) + '" alt="' + esc(entry.alt) + '" width="' + entry.w + '" height="' + entry.h + '" loading="lazy" decoding="async">';
    if (clip) {
      out += '<video class="sc__clip" muted loop playsinline disablepictureinpicture preload="none" aria-hidden="true" tabindex="-1" data-sc-clip>' +
        (entry.webm ? '<source src="' + esc(entry.webm) + '" type="video/webm">' : "") +
        (entry.mp4 ? '<source src="' + esc(entry.mp4) + '" type="video/mp4">' : "") + "</video>";
    }
    return out + "</" + tag + ">";
  }

  // ------------------------------------------------------------------ freshness

  var MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

  // "2026-12-01" as "1 Dec 2026". Anything else is no date.
  function fmtDate(iso) {
    var m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(String(iso || ""));
    if (!m) return "";
    var month = Number(m[2]), day = Number(m[3]);
    if (month < 1 || month > 12 || day < 1 || day > 31) return "";
    return day + " " + MONTHS[month - 1] + " " + m[1];
  }

  // The config's file history on GitHub at the pinned commit: newest change first.
  function historyUrl(link) {
    var m = /^https:\/\/github\.com\/([\w.-]+\/[\w.-]+)\/blob\/([0-9a-f]{40})\/(.+)$/.exec(String(link || ""));
    return m ? "https://github.com/" + m[1] + "/commits/" + m[2] + "/" + m[3] : "";
  }

  // The config changed most recently by its author (ties: the first in the list).
  function newest(configs) {
    var best = null;
    (configs || []).forEach(function (c) {
      if (!fmtDate(c.date)) return;
      if (!best || c.date > best.date) best = c;
    });
    return best;
  }

  // ------------------------------------------------------------------ field of view

  function rad(deg) { return deg * Math.PI / 180; }
  function isTrue(v) { return /^(1|true)$/i.test(String(v == null ? "" : v).trim().replace(/^"|"$/g, "")); }

  // How much wider than `base` the view at `fov` is, at any distance: 0.19 is 19% wider.
  function widthGain(base, fov) {
    return Math.tan(rad(fov) / 2) / Math.tan(rad(base) / 2) - 1;
  }

  // A number setting against the range Valve lists for it. Values outside it are kept as they are:
  // the game takes them from gameinfo.gi and autoexec.cfg (configs set the field of view to 100,
  // past the listed 90, and it works in game). `min` or `max` null is no bound.
  // { value, capped: false, outside } (outside: the value lies outside the listed range); a text
  // that is not a number comes back as it is.
  function clamp(value, min, max) {
    var text = String(value == null ? "" : value).trim().replace(/^"|"$/g, "");
    var n = Number(text);
    if (text === "" || isNaN(n)) return { value: text, capped: false, outside: false };
    var outside = (min != null && n < min) || (max != null && n > max);
    return { value: text, capped: false, outside: outside };
  }

  // The field of view settings are angles on a 4:3 screen, the Source engine's convention; on a
  // wider screen the view the player sees is wider. 90 on 16:9 is about 106 degrees, 100 about 116.
  function onScreen(fov, aspect) {
    var a = aspect || 16 / 9;
    return 2 * Math.atan(Math.tan(rad(fov) / 2) * a / (4 / 3)) * 180 / Math.PI;
  }

  // The field of view a build ends up with, from the three places that can set it: the visitor's
  // autoexec.cfg (`set`), the config's gameinfo.gi (`fromConfig(key)`, null when it does not set
  // the key) and the game's default (`dflt(key)`). With the camera unlocked the override is used.
  // `range(key)` gives Valve's listed [min, max]; a value outside it is kept and flagged.
  // { stock, fov, asked, capped, key, from: "autoexec" | "gameinfo" | "default", unlocked }
  function buildFov(set, fromConfig, dflt, range) {
    var pick = function (key) {
      if (Object.prototype.hasOwnProperty.call(set, key) && set[key] !== "") return [set[key], "autoexec"];
      var c = fromConfig(key);
      if (c != null && c !== "") return [c, "gameinfo"];
      return [dflt(key), "default"];
    };
    var bounded = function (key, v) {
      var r = (range && range(key)) || [null, null];
      return clamp(v, r[0], r[1]);
    };
    var unlocked = isTrue(pick("citadel_camera_overrides_enabled")[0]);
    var key = unlocked ? "citadel_camera_override_fov" : "citadel_camera_hero_fov";
    var v = pick(key);
    var stock = Number(bounded("citadel_camera_hero_fov", dflt("citadel_camera_hero_fov")).value);
    var asked = Number(String(v[0]).trim().replace(/^"|"$/g, ""));
    var c = bounded(key, v[0]);
    var fov = Number(c.value);
    if (!(fov > 0 && fov < 180)) return { stock: stock, fov: stock, asked: stock, capped: false, key: key, from: "default", unlocked: unlocked };
    return { stock: stock, fov: fov, asked: asked, capped: c.capped, key: key, from: v[1], unlocked: unlocked };
  }

  // A screenshot taken at `shotFov`, shown as the wider of the two views, with the narrower one
  // as a frame inside it. imgScale enlarges the picture so it shows exactly `outer`; frame is the
  // inner view's share of that width and height. clamped: the view is wider than the picture.
  function shotView(shotFov, stock, fov) {
    var clamped = Math.max(stock, fov) > shotFov;
    var outer = Math.min(Math.max(stock, fov), shotFov);
    var inner = Math.min(stock, fov, shotFov);
    return {
      outer: outer,
      inner: inner,
      innerIs: fov >= stock ? "stock" : "yours",
      imgScale: Math.tan(rad(shotFov) / 2) / Math.tan(rad(outer) / 2),
      frame: Math.tan(rad(inner) / 2) / Math.tan(rad(outer) / 2),
      clamped: clamped
    };
  }

  function fmt(n) { return String(Math.round(n * 100) / 100); }

  // A top-down view cone: the stock angle dashed, the build's angle filled.
  function coneSvg(stock, fov) {
    var cx = 120, cy = 124, r = 108;
    var wedge = function (deg) {
      var a = rad(Math.min(deg, 170)) / 2;
      var x1 = cx - r * Math.sin(a), x2 = cx + r * Math.sin(a), y = cy - r * Math.cos(a);
      return "M" + cx + " " + cy + "L" + fmt(x1) + " " + fmt(y) + "A" + r + " " + r + " 0 0 1 " + fmt(x2) + " " + fmt(y) + "Z";
    };
    return '<svg class="fov__cone" viewBox="0 0 240 132" aria-hidden="true" focusable="false" data-probe-ok="overlap">' +
      '<path class="fov__yours" d="' + wedge(fov) + '"/>' +
      '<path class="fov__stock" d="' + wedge(stock) + '"/>' +
      '<rect class="fov__hero" x="' + (cx - 4) + '" y="' + (cy - 4) + '" width="8" height="8"/></svg>';
  }

  // ------------------------------------------------------------------ playback (browser only)

  var seen = typeof WeakSet !== "undefined" ? new WeakSet() : null;
  var io = null;
  var touch = false;

  function clipOf(el) { return el && el.querySelector ? el.querySelector("[data-sc-clip]") : null; }
  function play(clip) {
    if (!clip) return;
    var p = clip.play();
    clip.closest("[data-sc]").classList.add("is-playing");
    if (p && p.catch) p.catch(function () { /* blocked or no source: the poster stays */ });
  }
  function pause(clip) {
    if (!clip || clip.paused) return;
    clip.pause();
  }
  function host(el) { return el && el.closest ? el.closest(".ctl-card, .cb-set, [data-sc-host]") : null; }

  // Starts watching the clips under `scope`. Safe to call after every redraw.
  function watch(scope) {
    if (typeof document === "undefined" || !scope) return;
    if (!io && typeof IntersectionObserver !== "undefined") {
      touch = !!(window.matchMedia && window.matchMedia("(hover: none)").matches);
      io = new IntersectionObserver(function (entries) {
        entries.forEach(function (e) {
          var clip = clipOf(e.target);
          if (!e.isIntersecting || e.intersectionRatio < 0.2) pause(clip);
          else if (touch && e.intersectionRatio >= 0.6) play(clip);
        });
      }, { threshold: [0, 0.2, 0.6] });
      var enter = function (e) { var h = host(e.target); if (h) play(clipOf(h)); };
      var leave = function (e) {
        var h = host(e.target);
        if (!h || (e.relatedTarget && h.contains(e.relatedTarget))) return;
        if (!h.contains(document.activeElement)) pause(clipOf(h));
      };
      document.addEventListener("pointerover", function (e) { if (e.pointerType === "mouse") enter(e); });
      document.addEventListener("pointerout", function (e) { if (e.pointerType === "mouse") leave(e); });
      document.addEventListener("focusin", enter);
      document.addEventListener("focusout", leave);
    }
    if (!io) return;
    Array.prototype.forEach.call(scope.querySelectorAll("[data-sc]"), function (fig) {
      if (seen && seen.has(fig)) return;
      if (seen) seen.add(fig);
      io.observe(fig);
    });
  }

  function reducedMotion() {
    return typeof window !== "undefined" && !!window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  }

  var api = {
    BASE: BASE,
    parse: parse,
    lookup: lookup,
    mediaHtml: mediaHtml,
    fmtDate: fmtDate,
    historyUrl: historyUrl,
    newest: newest,
    widthGain: widthGain,
    clamp: clamp,
    onScreen: onScreen,
    buildFov: buildFov,
    shotView: shotView,
    coneSvg: coneSvg,
    watch: watch,
    reducedMotion: reducedMotion
  };
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  else root.SigilShowcase = api;
})(typeof window !== "undefined" ? window : this);
