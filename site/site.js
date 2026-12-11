// Sigil site: the Features menu, the small-screen menu, the download for the visitor's system and
// the download count. The page works without this file.
(function () {
  document.documentElement.classList.add("js");

  // Count a press on a Download button with Sigil's own service: the system, which button, the
  // page and the day. No cookie, no visitor id. sendBeacon does not hold up the download, and a
  // failure is ignored.
  var COUNTER = "https://sigil-telemetry.gantchevkaloyan.workers.dev/v1/site/download";
  document.addEventListener("click", function (e) {
    var link = e.target.closest && e.target.closest("a[data-download]");
    if (!link) return;
    try {
      var body = JSON.stringify({
        os: link.getAttribute("data-os") || "windows",
        position: link.getAttribute("data-download"),
        page: location.pathname.replace(/\.html$/, "").replace(/\/$/, "").replace(/^\/patches\/.+$/, "/patches") || "/"
      });
      if (navigator.sendBeacon) navigator.sendBeacon(COUNTER, body);
    } catch (_) { /* counting must never block the download */ }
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
})();
