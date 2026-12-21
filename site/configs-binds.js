// The Binds step of sigilmods.app/deadlock-config: `bind "KEY" "command"` lines for autoexec.cfg.
// A bind runs one of the actions SigilGuard.BIND_ACTIONS lists or sets one player setting from
// Valve's list to a checked value; there is no free text (SigilGuard.checkBind). One row per
// action: its keys are caps, the + cap listens for the next key or mouse button. Ability,
// movement and item keys are left to the game's own Keybinds menu.
(function () {
  "use strict";

  var B = window.SigilBuilder, U = window.SigilUI;
  if (!B || !U) return;
  var h = U.esc;
  var G = B.guard;
  var ACTIONS = G.BIND_ACTIONS;

  var CODES = {
    Space: "SPACE", Tab: "TAB", CapsLock: "CAPSLOCK", ShiftLeft: "SHIFT", ShiftRight: "SHIFT", ControlLeft: "CTRL",
    ControlRight: "CTRL", AltLeft: "ALT", AltRight: "ALT", Enter: "ENTER", Backspace: "BACKSPACE", Insert: "INS",
    Delete: "DEL", Home: "HOME", End: "END", PageUp: "PGUP", PageDown: "PGDN", ArrowUp: "UPARROW",
    ArrowDown: "DOWNARROW", ArrowLeft: "LEFTARROW", ArrowRight: "RIGHTARROW", Semicolon: "SEMICOLON"
  };
  function keyFromEvent(e) {
    var m = /^Key([A-Z])$/.exec(e.code);
    if (m) return m[1].toLowerCase();
    m = /^Digit(\d)$/.exec(e.code);
    if (m) return m[1];
    if (/^F([1-9]|1[0-2])$/.test(e.code)) return e.code;
    return CODES[e.code] || null;
  }
  // Mouse buttons a bind can take: the middle button and the two side buttons.
  var MOUSE = { 1: "MOUSE3", 3: "MOUSE4", 4: "MOUSE5" };

  // The setting a "Setting" bind sets, while it is being picked.
  var form = { setting: "", value: "", open: false, hi: 0 };
  var listen = null;   // the command waiting for a key
  var msg = "";
  var mountEl = null;
  var settingKeys = null;

  function actions() {
    return ACTIONS.filter(function (a) { return Object.prototype.hasOwnProperty.call(B.D.commands, a[0].split(" ")[0]); });
  }
  function keyCaps(cmd) {
    var caps = B.S.binds.map(function (b, i) { return [b, i]; }).filter(function (x) { return x[0][1] === cmd; }).map(function (x) {
      return '<button class="key" type="button" data-s="set" data-bind-remove="' + x[1] + '" aria-label="' + h(x[0][0]) + ': press to remove">' + h(x[0][0]) + "</button>";
    }).join("");
    var waiting = listen === cmd;
    return '<span class="keys">' + caps + '<button class="key' + (waiting ? "" : " key--add") + '" type="button"' + (waiting ? ' data-s="listen"' : "") + ' data-bind-listen="' + h(cmd) + '" aria-label="Add a key for ' + h(cmd) + '">' + (waiting ? "Press a key" : "") + "</button></span>";
  }
  function matches() {
    if (!settingKeys) settingKeys = Object.keys(B.D.convars).filter(function (k) { return G.playerSetting(B.D.convars, B.D.commands, k); }).sort();
    var q = form.setting.trim().toLowerCase();
    if (!q) return [];
    return settingKeys.filter(function (k) { return k.indexOf(q) !== -1; }).slice(0, 8);
  }
  function listHtml() {
    var list = form.open ? matches() : [];
    if (!list.length) return "";
    return '<ul class="pickr__list" role="listbox" id="bind-setting-list">' + list.map(function (k, i) {
      return '<li><button class="pickr__opt" type="button" role="option" aria-selected="' + (i === form.hi) + '" data-pick-setting="' + h(k) + '">' + h(k) + "</button></li>";
    }).join("") + "</ul>";
  }

  function render() {
    if (!mountEl) return;
    var acts = actions();
    var known = acts.map(function (a) { return a[0]; });
    var custom = [];
    B.S.binds.forEach(function (b) { if (known.indexOf(b[1]) === -1 && custom.indexOf(b[1]) === -1) custom.push(b[1]); });
    var used = {};
    B.S.binds.forEach(function (b) { used[b[0]] = (used[b[0]] || 0) + 1; });
    var twice = Object.keys(used).filter(function (k) { return used[k] > 1; });
    mountEl.innerHTML =
      '<div class="rows rows--1">' + acts.map(function (a) {
        return '<div class="rowx rowx--plain rowx--bind"><span class="rowx__txt"><span class="rowx__name">' + h(a[1]) + '</span><span class="rowx__line"><code>' + h(a[0]) + "</code></span></span>" + keyCaps(a[0]) + "</div>";
      }).join("") +
      custom.map(function (cmd) {
        return '<div class="rowx rowx--plain rowx--bind"><span class="rowx__txt"><span class="rowx__name"><code>' + h(cmd) + "</code></span></span>" + keyCaps(cmd) + "</div>";
      }).join("") + "</div>" +
      '<section class="grp"><h3 class="grp__t">Bind a setting</h3><div class="rowx rowx--plain bindform">' +
        '<div class="pickr"><input class="fld fld--mono" role="combobox" aria-expanded="' + !!(form.open && matches().length) + '" aria-controls="bind-setting-list" aria-autocomplete="list" aria-label="Setting" placeholder="fps_max" autocomplete="off" spellcheck="false" data-bind-setting value="' + h(form.setting) + '">' + listHtml() + "</div>" +
        '<input class="fld fld--mono fld--val" aria-label="Value" placeholder="240" autocomplete="off" spellcheck="false" data-bind-value value="' + h(form.value) + '">' +
        '<button class="blk" type="button" data-bind-custom>Pick a key</button>' +
      "</div><p class=\"cb-msg\" role=\"status\" data-bind-msg>" + h(msg || (twice.length ? twice.join(", ") + ": bound twice, the last line wins." : "")) + "</p></section>";
  }

  function stopListening() {
    listen = null;
    document.removeEventListener("keydown", onKey, true);
    document.removeEventListener("mousedown", onMouse, true);
    document.removeEventListener("wheel", onWheel, true);
  }
  function bindTo(key) {
    var cmd = listen;
    stopListening();
    var checked = G.checkBind(B.D.convars, B.D.commands, key, cmd);
    if (!checked) msg = "That key or setting value cannot be bound.";
    else {
      B.S.binds.push([key, checked]);
      msg = "";
      B.say(key + " bound.");
    }
    render();
    B.changed();
    var again = mountEl && mountEl.querySelector('[data-bind-listen="' + cmd.replace(/["\\]/g, "\\$&") + '"]');
    if (again) again.focus({ preventScroll: true });
  }
  function onKey(e) {
    if (!listen) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") { stopListening(); msg = ""; render(); return; }
    var key = keyFromEvent(e);
    if (!key) { msg = "That key has no name the game uses."; stopListening(); render(); return; }
    bindTo(key);
  }
  function onMouse(e) {
    if (!listen || !MOUSE[e.button]) return;
    e.preventDefault();
    e.stopPropagation();
    bindTo(MOUSE[e.button]);
  }
  function onWheel(e) {
    if (!listen) return;
    e.preventDefault();
    bindTo(e.deltaY < 0 ? "MWHEELUP" : "MWHEELDOWN");
  }
  function startListening(cmd) {
    stopListening();
    listen = cmd;
    msg = "";
    document.addEventListener("keydown", onKey, true);
    document.addEventListener("mousedown", onMouse, true);
    document.addEventListener("wheel", onWheel, { capture: true, passive: false });
    render();
    var cap = mountEl.querySelector('[data-s="listen"]');
    if (cap) cap.focus({ preventScroll: true });
  }

  function wire(el) {
    el.addEventListener("click", function (e) {
      var t = e.target.closest("button");
      if (!t) return;
      if (t.hasAttribute("data-bind-listen")) {
        var cmd = t.getAttribute("data-bind-listen");
        if (listen === cmd) { stopListening(); render(); } else startListening(cmd);
      } else if (t.hasAttribute("data-bind-remove")) {
        stopListening();
        B.S.binds.splice(Number(t.getAttribute("data-bind-remove")), 1);
        render();
        B.changed();
        B.say("Bind removed.");
      } else if (t.hasAttribute("data-pick-setting")) {
        form.setting = t.getAttribute("data-pick-setting");
        form.open = false;
        render();
        var v = el.querySelector("[data-bind-value]");
        if (v) v.focus();
      } else if (t.hasAttribute("data-bind-custom")) {
        var key = form.setting.trim(), val = form.value.trim();
        if (!G.checkSetting(B.D.convars, B.D.commands, key, val)) {
          msg = "Pick a setting the game takes from a player and a value inside its range.";
          render();
          B.say(msg);
          return;
        }
        startListening(key + " " + G.checkSetting(B.D.convars, B.D.commands, key, val));
      }
    });
    el.addEventListener("input", function (e) {
      var t = e.target;
      if (t.hasAttribute("data-bind-setting")) {
        form.setting = t.value;
        form.open = true;
        form.hi = 0;
        var box = t.parentNode, list = box.querySelector(".pickr__list");
        if (list) list.remove();
        box.insertAdjacentHTML("beforeend", listHtml());
        t.setAttribute("aria-expanded", String(!!box.querySelector(".pickr__list")));
      } else if (t.hasAttribute("data-bind-value")) form.value = t.value;
    });
    el.addEventListener("keydown", function (e) {
      var t = e.target;
      if (!t.hasAttribute("data-bind-setting")) return;
      var list = matches();
      if (!form.open || !list.length) return;
      if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault();
        form.hi = (form.hi + (e.key === "ArrowDown" ? 1 : list.length - 1)) % list.length;
        U.$$(".pickr__opt", el).forEach(function (o, i) { o.setAttribute("aria-selected", String(i === form.hi)); });
      } else if (e.key === "Enter") {
        e.preventDefault();
        form.setting = list[form.hi];
        form.open = false;
        render();
        el.querySelector("[data-bind-value]").focus();
      } else if (e.key === "Escape") { form.open = false; render(); el.querySelector("[data-bind-setting]").focus(); }
    });
    el.addEventListener("focusout", function (e) {
      if (!e.target.hasAttribute || !e.target.hasAttribute("data-bind-setting")) return;
      setTimeout(function () {
        if (el.contains(document.activeElement) && document.activeElement.closest(".pickr")) return;
        if (form.open) { form.open = false; var l = el.querySelector(".pickr__list"); if (l) l.remove(); }
      }, 120);
    });
  }

  B.register("binds", {
    render: function (mount) {
      if (mountEl !== mount) { mountEl = mount; wire(mount); }
      render();
    },
    count: function () { return B.S.binds.length; },
    reset: function () { B.S.binds.length = 0; stopListening(); render(); }
  });
})();
