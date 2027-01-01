// Sigil site: the Features menu, the small-screen menu, the download for the visitor's system and
// the download count. The page works without this file.
(function () {
  document.documentElement.classList.add("js");

  // Count a press on a Download button with Sigil's own service: the system, which button, the
  // page and the day. No cookie, no visitor id. sendBeacon does not hold up the download, and a
  // failure is ignored.
  var COUNTER = "https://sigil-telemetry.gantchevkaloyan.workers.dev/v1/site/download";
  function count(system, position) {
    try {
      var body = JSON.stringify({
        os: system || "windows",
        position: position,
        page: location.pathname.replace(/\.html$/, "").replace(/\/$/, "").replace(/^\/patches\/.+$/, "/patches") || "/"
      });
      if (navigator.sendBeacon) navigator.sendBeacon(COUNTER, body);
    } catch (_) { /* counting must never block the download */ }
  }
  // The config builder counts its own zip with this (configs.js, position "config-pack").
  window.SigilCount = count;
  document.addEventListener("click", function (e) {
    var link = e.target.closest && e.target.closest("a[data-download]");
    if (link) count(link.getAttribute("data-os"), link.getAttribute("data-download"));
  });

  // Offer the visitor's own system first. The HTML defaults to Windows. Phones, Macs (Deadlock
  // has no macOS version, so there is no Mac build) and anything unknown keep the Windows default.
  var os = (function () {
    var ua = navigator.userAgent || "";
    var p = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || "";
    if (/android|iphone|ipad|ipod/i.test(ua)) return "windows";
    var s = p || ua;
    if (/linux|x11|cros/i.test(s)) return "linux";
    return "windows";
  })();
  if (os !== "windows") {
    Array.prototype.forEach.call(document.querySelectorAll("a[data-dl-main]"), function (a) {
      var src = document.querySelector("a[data-href-" + os + "]");
      if (!src) return;
      var name = src.getAttribute("data-name-" + os), kind = src.getAttribute("data-kind-" + os);
      a.setAttribute("href", src.getAttribute("data-href-" + os));
      a.setAttribute("data-os", os);
      a.setAttribute("data-os-name", name);
      a.setAttribute("data-os-kind", kind);
      a.setAttribute("aria-label", "Download for " + name + " (Sigil " + kind + ")");
      if (a.hasAttribute("data-href-" + os)) a.textContent = "Download for " + name;
    });
  }

  // The small-screen menu is a native details element. Script only adds the ways out a menu
  // should have: Escape, a press outside it, and following one of its links.
  var mnav = document.querySelector("[data-mnav]");
  if (mnav) {
    var mbtn = mnav.querySelector("summary");
    document.addEventListener("keydown", function (e) {
      if (e.key === "Escape" && mnav.open) { mnav.open = false; mbtn.focus(); }
    });
    document.addEventListener("click", function (e) {
      if (mnav.open && (!mnav.contains(e.target) || e.target.closest(".mnav__panel a"))) mnav.open = false;
    });
    // Back to a wide window with the menu open: close it, since it is no longer on screen.
    if (window.matchMedia) {
      var wide = window.matchMedia("(min-width: 901px)");
      var onWide = function () { if (wide.matches) mnav.open = false; };
      wide.addEventListener ? wide.addEventListener("change", onWide) : wide.addListener(onWide);
    }
  }

  // Copy buttons (the crosshair gallery): each names the element whose text it copies. They are
  // hidden in the HTML, where the text itself stays selectable, and shown here.
  var copyButtons = document.querySelectorAll("button[data-copy]");
  if (copyButtons.length) {
    var said = document.createElement("p");
    said.className = "vh";
    said.setAttribute("aria-live", "polite");
    document.body.appendChild(said);
    var copied = function (button) {
      var label = button.getAttribute("data-label") || button.textContent;
      button.setAttribute("data-label", label);
      button.textContent = "Copied";
      said.textContent = "Copied to the clipboard.";
      setTimeout(function () { button.textContent = label; said.textContent = ""; }, 1400);
    };
    Array.prototype.forEach.call(copyButtons, function (button) {
      button.hidden = false;
      button.addEventListener("click", function () {
        var source = document.querySelector(button.getAttribute("data-copy"));
        if (!source) return;
        var text = source.textContent;
        if (navigator.clipboard && window.isSecureContext) {
          navigator.clipboard.writeText(text).then(function () { copied(button); }, function () {});
          return;
        }
        var area = document.createElement("textarea");
        area.value = text;
        area.setAttribute("readonly", "");
        area.style.position = "fixed";
        area.style.opacity = "0";
        document.body.appendChild(area);
        area.select();
        try { if (document.execCommand("copy")) copied(button); } catch (_) { /* the text stays selectable */ }
        area.remove();
      });
    });
  }
  rating();

  var menu = document.querySelector("[data-menu]");
  if (!menu) return;
  var trigger = menu.querySelector(".menu__trigger");
  var panel = menu.querySelector(".menu__panel");
  var links = function () { return Array.prototype.slice.call(panel.querySelectorAll("a")); };

  // A menu opened from the keyboard appears at once; opened with the pointer it eases in.
  function open(fromKeyboard) {
    menu.classList.toggle("is-keyboard", !!fromKeyboard);
    menu.classList.add("is-open");
    trigger.setAttribute("aria-expanded", "true");
    if (fromKeyboard) links()[0].focus();
  }
  function close(returnFocus) {
    menu.classList.remove("is-open");
    trigger.setAttribute("aria-expanded", "false");
    if (returnFocus) trigger.focus();
  }
  function isOpen() { return menu.classList.contains("is-open"); }

  // event.detail is 0 when Enter or Space pressed the button.
  trigger.addEventListener("click", function (e) {
    if (isOpen()) close(false);
    else { open(false); menu.classList.toggle("is-keyboard", e.detail === 0); }
  });
  trigger.addEventListener("keydown", function (e) {
    if (e.key === "ArrowDown") { e.preventDefault(); e.stopPropagation(); open(true); }
  });
  menu.addEventListener("keydown", function (e) {
    if (e.key === "Escape" && isOpen()) { e.preventDefault(); menu.classList.add("is-keyboard"); close(true); return; }
    if (!isOpen() || (e.key !== "ArrowDown" && e.key !== "ArrowUp" && e.key !== "Home" && e.key !== "End")) return;
    var items = links();
    var i = items.indexOf(document.activeElement);
    if (i === -1 && e.key !== "ArrowDown") return;
    e.preventDefault();
    // The list stops at its ends: holding an arrow key does not wrap around.
    if (e.key === "Home") i = 0;
    else if (e.key === "End") i = items.length - 1;
    else i = Math.max(0, Math.min(items.length - 1, i + (e.key === "ArrowDown" ? 1 : -1)));
    items[i].focus();
  });
  menu.addEventListener("focusout", function (e) {
    if (isOpen() && !menu.contains(e.relatedTarget)) close(false);
  });
  document.addEventListener("click", function (e) {
    if (isOpen() && !menu.contains(e.target)) close(false);
  });
  panel.addEventListener("click", function (e) {
    if (e.target.closest("a")) close(false);
  });

  // "Rate Sigil": real ratings from Sigil's own service (services/telemetry/src/site-rating.ts).
  // The row is served hidden and is shown only once the service answers; if it cannot be reached
  // the row is removed. A rating is sent only when the visitor presses a star. The average is shown
  // from 5 ratings, and only then does the home page's structured data get the same two numbers.
  function rating() {
    var row = document.querySelector("[data-rate]");
    if (!row || !window.fetch || !window.JSON) return;
    var API = "https://sigil-telemetry.gantchevkaloyan.workers.dev/v1/site/rating";
    var KEY = "sigil-rating";
    var MIN_SHOWN = 5;
    var group = row.querySelector(".rate__stars");
    var stars = Array.prototype.slice.call(row.querySelectorAll(".rate__star"));
    var label = row.querySelector(".rate__label");
    var line = row.querySelector(".rate__line");
    var mine = remembered(), summary = null, busy = false;

    function remembered() {
      try { var n = Number(localStorage.getItem(KEY)); return n >= 1 && n <= 5 && n % 1 === 0 ? n : 0; } catch (_) { return 0; }
    }
    function remember(n) { try { localStorage.setItem(KEY, String(n)); } catch (_) { /* private mode */ } }
    function drop() { if (row.parentNode) row.parentNode.removeChild(row); }
    // Only an answer with the service's exact shape is shown: nothing is filled in or guessed.
    function valid(s) {
      if (!s || typeof s.count !== "number" || s.count % 1 !== 0 || s.count < 0) return false;
      if (!Array.isArray(s.histogram) || s.histogram.length !== 5) return false;
      var sum = 0;
      for (var i = 0; i < 5; i++) { if (typeof s.histogram[i] !== "number" || s.histogram[i] < 0) return false; sum += s.histogram[i]; }
      if (sum !== s.count) return false;
      return s.count === 0 ? s.average === null : typeof s.average === "number" && s.average >= 1 && s.average <= 5;
    }
    function starsText(n) { return n + (n === 1 ? " star" : " stars"); }

    function paint(n) {
      stars.forEach(function (b, i) { b.classList.toggle("is-on", i < n); });
    }
    function settle() {
      paint(mine);
      stars.forEach(function (b, i) {
        b.setAttribute("aria-checked", i + 1 === mine ? "true" : "false");
        b.tabIndex = i + 1 === (mine || 1) ? 0 : -1;
      });
    }

    // The home page's SoftwareApplication node gets aggregateRating with the numbers on screen,
    // only from MIN_SHOWN ratings. The JSON is parsed, changed and written back as text.
    function markup(shown) {
      var node = document.querySelector('script[type="application/ld+json"]');
      if (!node) return;
      try {
        var data = JSON.parse(node.textContent);
        var graph = Array.isArray(data["@graph"]) ? data["@graph"] : [data];
        var app = null;
        for (var i = 0; i < graph.length; i++) if (graph[i] && graph[i]["@type"] === "SoftwareApplication") app = graph[i];
        if (!app) return;
        if (shown) {
          app.aggregateRating = { "@type": "AggregateRating", ratingValue: shown.value, ratingCount: shown.count, bestRating: 5, worstRating: 1 };
        } else if (app.aggregateRating) {
          delete app.aggregateRating;
        } else {
          return;
        }
        node.textContent = JSON.stringify(data, null, 2)
          .replace(/</g, "\\u003c").replace(/>/g, "\\u003e").replace(/&/g, "\\u0026");
      } catch (_) { /* leave the structured data as served */ }
    }

    function render(thanked) {
      var shown = summary.count >= MIN_SHOWN ? { value: summary.average.toFixed(1), count: summary.count } : null;
      var parts = [];
      if (mine) parts.push("You rated it " + starsText(mine) + ".");
      if (shown) parts.push(shown.value + " from " + shown.count + " ratings");
      else if (!mine) parts.push("Be one of the first to rate it");
      label.textContent = thanked ? "Thanks for rating" : mine ? "Change your rating" : "Rate Sigil";
      line.textContent = parts.join(" ");
      settle();
      markup(shown);
    }

    function send(n) {
      if (busy) return;
      if (n === mine) { render(false); return; }
      busy = true;
      row.setAttribute("aria-busy", "true");
      fetch(API, { method: "POST", mode: "cors", credentials: "omit", headers: { "content-type": "application/json" }, body: JSON.stringify({ stars: n }) })
        .then(function (r) { if (!r.ok) throw new Error(String(r.status)); return r.json(); })
        .then(function (s) {
          if (!valid(s)) throw new Error("shape");
          summary = s;
          mine = n;
          remember(n);
          render(true);
        })
        .catch(function () {
          settle();
          line.textContent = "Your rating could not be sent. Try again later.";
        })
        .then(function () { busy = false; row.removeAttribute("aria-busy"); });
    }

    group.addEventListener("click", function (e) {
      var b = e.target.closest(".rate__star");
      if (b) send(Number(b.getAttribute("data-stars")));
    });
    // Arrow keys move between stars without sending; Enter or Space sends the focused one.
    group.addEventListener("keydown", function (e) {
      var i = stars.indexOf(document.activeElement);
      if (i === -1) return;
      var to = { ArrowRight: i + 1, ArrowUp: i + 1, ArrowLeft: i - 1, ArrowDown: i - 1, Home: 0, End: 4 }[e.key];
      if (to === undefined) return;
      e.preventDefault();
      to = Math.max(0, Math.min(4, to));
      stars.forEach(function (b, k) { b.tabIndex = k === to ? 0 : -1; });
      stars[to].focus();
    });
    group.addEventListener("focusin", function (e) {
      var b = e.target.closest(".rate__star");
      if (b) paint(Number(b.getAttribute("data-stars")));
    });
    group.addEventListener("focusout", function (e) { if (!group.contains(e.relatedTarget)) paint(mine); });
    group.addEventListener("mouseover", function (e) {
      var b = e.target.closest(".rate__star");
      if (b) paint(Number(b.getAttribute("data-stars")));
    });
    group.addEventListener("mouseleave", function () {
      var f = stars.indexOf(document.activeElement);
      paint(f === -1 ? mine : f + 1);
    });

    var controller = window.AbortController ? new AbortController() : null;
    var timer = setTimeout(function () { if (controller) controller.abort(); if (!summary) drop(); }, 8000);
    fetch(API, { mode: "cors", credentials: "omit", signal: controller ? controller.signal : undefined })
      .then(function (r) { if (!r.ok) throw new Error(String(r.status)); return r.json(); })
      .then(function (s) {
        clearTimeout(timer);
        if (!valid(s) || !row.parentNode) throw new Error("shape");
        summary = s;
        render(false);
        row.removeAttribute("hidden");
      })
      .catch(function () { clearTimeout(timer); drop(); });
  }
})();
