// The Binds step of sigilmods.app/deadlock-config: `bind "KEY" "command"` lines for autoexec.cfg.
// A bind runs one of the actions SigilGuard.BIND_ACTIONS lists or sets one player setting from
// Valve's list to a checked value; there is no free text (SigilGuard.checkBind). Ability, movement
// and item keys are left to the game's own Keybinds menu: their action names are not in Valve's
// lists, so none are written.
(function () {
  "use strict";

  var B = window.SigilBuilder;
  if (!B) return;
  var h = B.h;
  var G = B.guard;
  var C = B.C;
  var ACTIONS = G.BIND_ACTIONS;
  var KEYS = G.BIND_KEYS;

  var CODES = {
    Space: "SPACE", Tab: "TAB", CapsLock: "CAPSLOCK", ShiftLeft: "SHIFT", ShiftRight: "SHIFT", ControlLeft: "CTRL",
    ControlRight: "CTRL", AltLeft: "ALT", AltRight: "ALT", Enter: "ENTER", Backspace: "BACKSPACE", Insert: "INS",
    Delete: "DEL", Home: "HOME", End: "END", PageUp: "PGUP", PageDown: "PGDN", ArrowUp: "UPARROW",
    ArrowDown: "DOWNARROW", ArrowLeft: "LEFTARROW", ArrowRight: "RIGHTARROW", Semicolon: "SEMICOLON"
  };

  // What the form holds between redraws.
  var form = { key: "F5", action: null, setting: "", value: "" };
  var settingOptions = null;

  function keyFromEvent(e) {
    var m = /^Key([A-Z])$/.exec(e.code);
    if (m) return m[1].toLowerCase();
    m = /^Digit(\d)$/.exec(e.code);
    if (m) return m[1];
    if (/^F([1-9]|1[0-2])$/.test(e.code)) return e.code;
    return CODES[e.code] || null;
  }

  function commandFor(action, setting, value) {
    if (action) return action;
    var key = setting.trim(), v = value.trim();
    if (!key || !v) return null;
    return key + " " + v;
  }

  function label(cmd) {
    for (var i = 0; i < ACTIONS.length; i++) if (ACTIONS[i][0] === cmd) return ACTIONS[i][1];
    return null;
  }

  function render(mount) {
    var binds = B.S.binds;
    var used = {};
    binds.forEach(function (b) { used[b[0]] = (used[b[0]] || 0) + 1; });
    var rows = binds.map(function (b, i) {
      var name = label(b[1]);
      return '<li class="cb-bind"><kbd class="cb-kbd">' + h(b[0]) + "</kbd>" +
        '<span class="cb-bind__what">' + (name ? "<span>" + h(name) + "</span>" : "") + '<code class="cb-mono">' + h(b[1]) + "</code>" +
        (used[b[0]] > 1 ? '<span class="cb-warn">Key used twice: the last line wins.</span>' : "") + "</span>" +
        '<button type="button" class="cb-link" id="bind-remove-' + i + '" data-bind-remove="' + i + '" aria-label="Remove the bind on ' + h(b[0]) + '">Remove</button></li>';
    }).join("");
    var actions = ACTIONS.filter(function (a) {
      var word = a[0].split(" ")[0];
      return Object.prototype.hasOwnProperty.call(B.D.commands, word);
    }).map(function (a) { return [a[0], a[1]]; });
    actions.push(["", "Set a setting"]);
    if (form.action == null) form.action = actions[0][0];
    if (!settingOptions) {
      settingOptions = Object.keys(B.D.convars).filter(function (k) { return G.playerSetting(B.D.convars, B.D.commands, k); })
        .sort().map(function (k) { return [k, k]; });
    }
    var custom = form.action === "";
    B.redraw(function () {
      mount.innerHTML =
        '<div class="cb-bindform">' +
        '<div class="cb-field"><label class="cb-label" for="bind-key">Key</label><div class="cb-bindform__key">' +
        C.html.select(KEYS.map(function (k) { return [k, k]; }), { id: "bind-key", value: form.key, search: "Filter keys", attrs: { "data-bind-key": true } }) +
        '<button type="button" class="cb-btn" id="bind-listen" data-bind-listen aria-describedby="bind-msg">Press a key</button></div></div>' +
        '<div class="cb-field"><label class="cb-label" for="bind-action">Action</label>' +
        C.html.select(actions, { id: "bind-action", value: form.action, attrs: { "data-bind-action": true } }) + "</div>" +
        (custom
          ? '<div class="cb-field"><label class="cb-label" for="bind-setting">Setting</label>' +
            C.html.select([["", "Pick a setting"]].concat(settingOptions), { id: "bind-setting", value: form.setting, search: "Filter settings", attrs: { "data-bind-setting": true } }) + "</div>" +
            '<div class="cb-field cb-field--short"><label class="cb-label" for="bind-value">Value</label>' +
            '<input class="ctl-input cb-mono" id="bind-value" data-bind-value value="' + h(form.value) + '" placeholder="240" autocomplete="off" spellcheck="false"></div>'
          : "") +
        '<button type="button" class="cb-btn cb-bindform__add" id="bind-add" data-bind-add>Add bind</button></div>' +
        '<p class="cb-note cb-bindform__msg" id="bind-msg" data-bind-msg role="status"></p>' +
        (rows ? '<ul class="cb-binds" aria-label="Your binds">' + rows + "</ul>"
          : '<div class="cb-blank"><p class="cb-blank__title">No binds yet</p><p class="cb-note">Pick a key and an action, then Add bind.</p></div>');
    });
  }

  function wire(mount) {
    var listening = false;
    var msg = function (text) { var p = B.$("[data-bind-msg]", mount); if (p) p.textContent = text; };
    // The next key pressed anywhere on the page is the key to bind: a clicked button does not
    // take the focus in every browser.
    var onKey = function (e) {
      if (!listening) return;
      e.preventDefault();
      e.stopPropagation();
      listening = false;
      document.removeEventListener("keydown", onKey, true);
      var btn = B.$("[data-bind-listen]", mount);
      if (btn) { btn.textContent = "Press a key"; btn.classList.remove("is-on"); }
      if (e.key === "Escape") { msg(""); return; }
      var key = keyFromEvent(e);
      if (!key) { msg("That key has no name the game uses. Pick it from the list."); return; }
      form.key = key;
      var select = B.$("[data-bind-key]", mount);
      if (select) { select.value = key; C.sync(mount); }
      msg(key + " picked.");
    };
    mount.addEventListener("change", function (e) {
      var t = e.target;
      if (t.matches("[data-bind-action]")) { form.action = t.value; B.soon(function () { render(mount); }); }
      else if (t.matches("[data-bind-key]")) form.key = t.value;
      else if (t.matches("[data-bind-setting]")) form.setting = t.value;
    });
    mount.addEventListener("input", function (e) {
      if (e.target.matches("[data-bind-value]")) form.value = e.target.value;
    });
    mount.addEventListener("click", function (e) {
      var t = e.target.closest("button");
      if (!t) return;
      if (t.hasAttribute("data-bind-listen")) {
        listening = true;
        document.addEventListener("keydown", onKey, true);
        t.textContent = "Press it now";
        t.classList.add("is-on");
        msg("Press the key to bind. Esc cancels.");
      } else if (t.hasAttribute("data-bind-add")) {
        var cmd = commandFor(form.action, form.setting, form.value);
        var checked = cmd && G.checkBind(B.D.convars, B.D.commands, form.key, cmd);
        if (!checked) {
          var problem = "Pick a setting the game takes from a player and a value inside its range.";
          msg(problem);
          B.say(problem);
          return;
        }
        B.S.binds.push([form.key, checked]);
        render(mount);
        B.changed();
        B.say("Bind added: " + form.key + ".");
      } else if (t.hasAttribute("data-bind-remove")) {
        B.S.binds.splice(Number(t.getAttribute("data-bind-remove")), 1);
        render(mount);
        B.changed();
        B.say("Bind removed.");
        var add = B.$("[data-bind-add]", mount);
        if (add && document.activeElement === document.body) add.focus({ preventScroll: true });
      }
    });
  }

  var wired = false;
  B.register("binds", {
    render: function (mount) {
      render(mount);
      if (!wired) { wire(mount); wired = true; }
    }
  });
})();
