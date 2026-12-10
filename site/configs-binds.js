// The Binds tab of sigilmods.app/deadlock-config: `bind "KEY" "command"` lines for autoexec.cfg.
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
  var ACTIONS = G.BIND_ACTIONS;
  var KEYS = G.BIND_KEYS;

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

  function keyOptions(selected) {
    return KEYS.map(function (k) { return '<option value="' + k + '"' + (k === selected ? " selected" : "") + ">" + k + "</option>"; }).join("");
  }

  function render(mount) {
    var binds = B.S.binds;
    var used = {};
    binds.forEach(function (b) { used[b[0]] = (used[b[0]] || 0) + 1; });
    var rows = binds.map(function (b, i) {
      var name = label(b[1]);
      return '<div class="cb-bind" role="row"><span role="cell" class="cb-bind__key"><code>' + h(b[0]) + "</code></span>" +
        '<span role="cell" class="cb-bind__cmd">' + (name ? h(name) + " " : "") + "<code>" + h(b[1]) + "</code>" +
        (used[b[0]] > 1 ? ' <span class="cb-flag">key used twice; the last line wins</span>' : "") + "</span>" +
        '<span role="cell"><button type="button" class="cb-undo" data-bind-remove="' + i + '" aria-label="Remove the bind on ' + h(b[0]) + '">Remove</button></span></div>';
    }).join("");
    var actions = ACTIONS.filter(function (a) {
      var word = a[0].split(" ")[0];
      return Object.prototype.hasOwnProperty.call(B.D.commands, word);
    }).map(function (a) {
      return '<option value="' + h(a[0]) + '">' + h(a[1]) + "</option>";
    }).join("");
    mount.innerHTML =
      '<p class="cb-file__fine cb-set-note">Abilities, movement and items stay in the game\'s Keybinds menu. A key bound there and here runs this command instead.</p>' +
      '<div class="cb-bindform">' +
      '<label class="cb-field"><span>Key</span><select class="cb-input" data-bind-key>' + keyOptions(mount._key || "F5") + "</select></label>" +
      '<button type="button" class="btn btn--small cb-btn2" data-bind-listen aria-describedby="cb-listen-hint">Press a key</button>' +
      '<label class="cb-field"><span>Action</span><select class="cb-input" data-bind-action>' + actions + '<option value="">Set a setting</option></select></label>' +
      '<label class="cb-field" data-bind-custom-wrap hidden><span>Setting</span><input class="cb-input cb-input--val" data-bind-setting list="cb-cmds" placeholder="fps_max" autocomplete="off" spellcheck="false"></label>' +
      '<label class="cb-field" data-bind-custom-wrap hidden><span>Value</span><input class="cb-input cb-input--val" data-bind-value placeholder="240" autocomplete="off" spellcheck="false"></label>' +
      '<button type="button" class="btn btn--small" data-bind-add>Add bind</button>' +
      '<datalist id="cb-cmds"></datalist></div>' +
      '<p class="cb-file__fine" id="cb-listen-hint" data-bind-msg></p>' +
      (rows ? '<div class="cb-binds" role="table" aria-label="Your binds">' + rows + "</div>" : '<p class="note cb-empty">No binds yet.</p>');
    var list = B.$("#cb-cmds", mount);
    list.innerHTML = Object.keys(B.D.convars).filter(function (k) { return G.playerSetting(B.D.convars, B.D.commands, k); })
      .sort().map(function (c) { return '<option value="' + h(c) + '">'; }).join("");
  }

  function wire(mount) {
    var listening = false;
    var msg = function (text) { var p = B.$("[data-bind-msg]", mount); if (p) p.textContent = text; };
    mount.addEventListener("change", function (e) {
      if (e.target.matches("[data-bind-action]")) {
        B.$$("[data-bind-custom-wrap]", mount).forEach(function (el) { el.hidden = e.target.value !== ""; });
      } else if (e.target.matches("[data-bind-key]")) {
        mount._key = e.target.value;
      }
    });
    mount.addEventListener("click", function (e) {
      var t = e.target.closest("button");
      if (!t) return;
      if (t.hasAttribute("data-bind-listen")) {
        listening = true;
        t.textContent = "Press a key now";
        msg("Press the key to bind. Esc cancels.");
      } else if (t.hasAttribute("data-bind-add")) {
        var key = B.$("[data-bind-key]", mount).value;
        var action = B.$("[data-bind-action]", mount).value;
        var cmd = commandFor(action, B.$("[data-bind-setting]", mount).value, B.$("[data-bind-value]", mount).value);
        var checked = cmd && G.checkBind(B.D.convars, B.D.commands, key, cmd);
        if (!checked) {
          var problem = "Pick a setting the game takes from a player and a value inside its range.";
          msg(problem);
          B.say(problem);
          return;
        }
        B.S.binds.push([key, checked]);
        mount._key = key;
        render(mount);
        B.changed();
        B.say("Bind added: " + key + ".");
      } else if (t.hasAttribute("data-bind-remove")) {
        B.S.binds.splice(Number(t.getAttribute("data-bind-remove")), 1);
        render(mount);
        B.changed();
        B.say("Bind removed.");
      }
    });
    mount.addEventListener("keydown", function (e) {
      if (!listening) return;
      e.preventDefault();
      listening = false;
      var btn = B.$("[data-bind-listen]", mount);
      btn.textContent = "Press a key";
      if (e.key === "Escape") { msg(""); return; }
      var key = keyFromEvent(e);
      if (!key) { msg("That key has no name the game uses. Pick it from the list."); return; }
      mount._key = key;
      B.$("[data-bind-key]", mount).value = key;
      msg(key + " picked.");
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
