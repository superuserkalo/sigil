// What may go into a file the config builder writes. A share link is someone else's text, and a
// visitor's own typing can hold a quote or a line break, so every line passes these checks twice:
// when a link is read, and again when a file is written. Pure functions; site/test/
// configs-guard.test.cjs runs them on hostile links. Browser (window.SigilGuard) and Node.
(function (root) {
  "use strict";

  function escapeHtml(text) {
    return String(text == null ? "" : text).replace(/[&<>"']/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c];
    });
  }

  // Never written from a link or a bind, whatever Valve's flags say: secrets, identity, server
  // control, downloads and anything that runs other text.
  var NEVER = /password|rcon|^name$|hostname|^connect|^password|download|upload|url|steam|^sv_|^mp_|^exec|^alias|^bind|^unbind|^host_|^net_fake|^cl_downloadfilter|^log/i;
  var BAD_FLAGS = ["cheat", "developmentonly", "hidden", "protected", "server_can_execute", "gameinfo_cannot_override_never"];

  function flagsOf(fact) { return fact && fact[4] ? String(fact[4]).split(" ") : []; }

  // A setting a player's own client takes: in Valve's list, client-side or saved by the game, not
  // cheat-protected, not a server variable, not on the NEVER list, and not also a console command.
  function playerSetting(convars, commands, key) {
    if (typeof key !== "string" || !/^[A-Za-z_][A-Za-z0-9_.]{0,127}$/.test(key)) return null;
    if (NEVER.test(key)) return null;
    if (commands && Object.prototype.hasOwnProperty.call(commands, key)) return null;
    var fact = convars && Object.prototype.hasOwnProperty.call(convars, key) ? convars[key] : null;
    if (!fact) return null;
    var flags = flagsOf(fact);
    if (BAD_FLAGS.some(function (f) { return flags.indexOf(f) !== -1; })) return null;
    var client = flags.indexOf("clientdll") !== -1 || flags.indexOf("archive") !== -1 || flags.indexOf("release") !== -1;
    var serverOnly = flags.indexOf("gamedll") !== -1 && flags.indexOf("clientdll") === -1 && flags.indexOf("replicated") === -1;
    if (!client || serverOnly) return null;
    return fact;
  }

  // A value for `fact`, by the type its default has: true/false, a number inside Valve's range, or
  // a short plain token. Returns the value to write, or null.
  function checkValue(fact, value) {
    if (value == null) return null;
    var v = String(value).trim();
    if (!v || v.length > 32) return null;
    var d = String(fact[0]).trim().toLowerCase();
    if (d === "true" || d === "false") {
      var lower = v.toLowerCase();
      if (lower === "true" || lower === "1") return "true";
      if (lower === "false" || lower === "0") return "false";
      return null;
    }
    if (d !== "" && !isNaN(Number(d)) && /^[-+]?\d*\.?\d+(e[-+]?\d+)?$/i.test(d)) {
      if (!/^[-+]?\d*\.?\d+$/.test(v)) return null;
      var n = Number(v);
      if (!isFinite(n)) return null;
      if (fact[1] != null && n < fact[1]) return null;
      if (fact[2] != null && n > fact[2]) return null;
      if (/^[-+]?\d+$/.test(d) && !/^[-+]?\d+$/.test(v)) return null;
      return v;
    }
    return /^[A-Za-z0-9_.\-]{1,32}$/.test(v) ? v : null;
  }

  function checkSetting(convars, commands, key, value) {
    var fact = playerSetting(convars, commands, key);
    return fact ? checkValue(fact, value) : null;
  }

  // Key names as the game's own key files write them.
  var BIND_KEYS = ["MOUSE3", "MOUSE4", "MOUSE5", "MWHEELUP", "MWHEELDOWN"]
    .concat("abcdefghijklmnopqrstuvwxyz".split(""))
    .concat("0123456789".split(""))
    .concat(["F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12"])
    .concat(["SPACE", "TAB", "CAPSLOCK", "SHIFT", "CTRL", "ALT", "ENTER", "BACKSPACE", "INS", "DEL", "HOME", "END",
      "PGUP", "PGDN", "UPARROW", "DOWNARROW", "LEFTARROW", "RIGHTARROW", "SEMICOLON"]);

  // The actions the Binds tab offers: each a command Valve's list has for a retail client.
  var BIND_ACTIONS = [
    ["toggleconsole", "Open and close the console"],
    ["citadel_purchase_quickbuy", "Buy the next quick-buy item"],
    ["+chatwheel", "Comms wheel while held"],
    ["+in_ability_instant_ping", "Ping without the wheel"],
    ["citadel_open_hero_sheet", "Open the hero sheet"],
    ["hud_free_cursor_toggle", "Free the mouse cursor"],
    ["citadel_toggle_mute", "Mute and unmute game audio"],
    ["toggle citadel_hud_visible", "Show and hide the HUD"]
  ];

  // A bind's command: one of the actions above, or a single `setting value` pair that passes
  // checkSetting. Never free text, never two statements.
  function checkBind(convars, commands, key, command) {
    if (BIND_KEYS.indexOf(key) === -1 || typeof command !== "string") return null;
    if (/[;"\r\n]|\/\//.test(command)) return null;
    for (var i = 0; i < BIND_ACTIONS.length; i++) if (BIND_ACTIONS[i][0] === command) return command;
    var parts = command.trim().split(/\s+/);
    if (parts.length !== 2) return null;
    var value = checkSetting(convars, commands, parts[0], parts[1]);
    return value == null ? null : parts[0] + " " + value;
  }

  // Launch options: known options with plain values only.
  function checkLaunch(l) {
    var out = {};
    if (!l || typeof l !== "object") return out;
    ["novid", "high", "console", "nojoy"].forEach(function (k) { if (l[k] === true) out[k] = true; });
    if (l.api === "dx11" || l.api === "vulkan") out.api = l.api;
    if (["fullscreen", "windowed", "borderless"].indexOf(l.mode) !== -1) out.mode = l.mode;
    if (/^\d{3,5}$/.test(String(l.w || "")) && Number(l.w) <= 16384) out.w = String(l.w);
    if (/^\d{3,5}$/.test(String(l.h || "")) && Number(l.h) <= 16384) out.h = String(l.h);
    if (/^\d{2,3}$/.test(String(l.refresh || "")) && Number(l.refresh) <= 1000) out.refresh = String(l.refresh);
    return out;
  }

  function launchLine(l) {
    l = checkLaunch(l);
    var parts = [];
    if (l.novid) parts.push("-novid");
    if (l.high) parts.push("-high");
    if (l.api) parts.push("-" + l.api);
    if (l.mode === "fullscreen") parts.push("-fullscreen");
    if (l.mode === "windowed") parts.push("-windowed");
    if (l.mode === "borderless") parts.push("-windowed", "-noborder");
    if (l.w && l.h) parts.push("-w " + l.w, "-h " + l.h);
    if (l.refresh) parts.push("-refresh " + l.refresh);
    if (l.console) parts.push("-console");
    if (l.nojoy) parts.push("-nojoy");
    return parts.join(" ");
  }

  // A value typed into a server field: one cfg line, no quotes or command separators.
  function cfgSafe(v) { return typeof v === "string" && !/["";\u0000-\u001f\u007f]/.test(v); }

  // The chosen config's own values: `config` from perf.json -> a map with no prototype, so a key such
  // as __proto__ or constructor is never "in the config".
  function configValues(config) {
    var out = Object.create(null);
    if (!config) return out;
    (config.convars || []).forEach(function (kv) { out[kv[0]] = String(kv[1]); });
    (config.optIns || []).forEach(function (opt) { if (!(opt.key in out)) out[opt.key] = String(opt.value); });
    return out;
  }

  // A gameinfo.gi edit from a link. Exactly the chosen config's own value passes (it changes
  // nothing the author did not write); another value for a key the config writes never does. An edit
  // for a key the config does not write follows the one rule for settings from someone else: playerSetting (Valve's list, no bad flags, not server-only, not a command, not on
  // the NEVER list) and a value of its type inside its range. Either way the value cannot leave its
  // line (edits::is_valid_edit and more).
  function checkEdit(convars, commands, values, key, value) {
    if (typeof key !== "string" || typeof value !== "string") return null;
    if (!/^[A-Za-z_][A-Za-z0-9_.]{0,127}$/.test(key)) return null;
    if (!value || value.length > 64 || /["\r\n{};]|\/\/|[\u0000-\u001f\u007f]/.test(value)) return null;
    var own = values && Object.prototype.hasOwnProperty.call(values, key);
    // A different value for the config's own key is never taken from a link: it can only be offered
    // to the visitor as a suggestion (suggestion below) and becomes an edit when they apply it.
    if (own) return values[key] === value ? value : null;
    var fact = playerSetting(convars, commands, key);
    return fact ? checkValue(fact, value) : null;
  }

  // The kind of a config's own value: "bool" (true/false), "int", "decimal", or null for anything
  // else (which is never offered).
  function kindOf(v) {
    var t = String(v).trim().toLowerCase();
    if (t === "true" || t === "false") return "bool";
    if (/^-?\d+$/.test(t)) return "int";
    if (/^-?\d*\.\d+$/.test(t)) return "decimal";
    return null;
  }

  // A link's different value for a key the chosen config writes, offered to the visitor and never
  // written until they apply it. Offered only when the key is the config's own (a switch only while
  // it is on), not on the NEVER list, not a command, has no cheat, server-only, hidden or protected
  // flag in Valve's list, and the value is the same kind as the config's (an integer for an
  // integer, a plain decimal for a decimal, true or false for true or false), at most 12
  // characters, inside Valve's range when it lists one. Returns { key, configValue, value, unknown }
  // or null.
  function suggestion(convars, commands, config, onKeys, key, value) {
    if (!config || typeof key !== "string" || typeof value !== "string") return null;
    var mine = null;
    (config.convars || []).forEach(function (kv) { if (mine === null && kv[0] === key) mine = String(kv[1]); });
    if (mine === null) {
      (config.optIns || []).forEach(function (opt) {
        if (mine === null && opt.key === key && onKeys && Object.prototype.hasOwnProperty.call(onKeys, key)) mine = String(opt.value);
      });
    }
    if (mine === null || mine === value) return null;
    if (!/^[A-Za-z_][A-Za-z0-9_.]{0,127}$/.test(key) || NEVER.test(key)) return null;
    if (commands && Object.prototype.hasOwnProperty.call(commands, key)) return null;
    var v = value.trim();
    if (v !== value || v.length === 0 || v.length > 12) return null;
    var kind = kindOf(mine);
    if (kind === "bool" && !/^(true|false)$/i.test(v)) return null;
    if (kind === "int" && !/^-?\d+$/.test(v)) return null;
    if (kind === "decimal" && !/^-?\d+(\.\d+)?$|^-?\.\d+$/.test(v)) return null;
    if (!kind) return null;
    var fact = convars && Object.prototype.hasOwnProperty.call(convars, key) ? convars[key] : null;
    if (fact) {
      var flags = flagsOf(fact);
      if (BAD_FLAGS.some(function (f) { return flags.indexOf(f) !== -1; })) return null;
      if (flags.indexOf("gamedll") !== -1 && flags.indexOf("clientdll") === -1 && flags.indexOf("replicated") === -1) return null;
      if (kind !== "bool") {
        var n = Number(v);
        if (fact[1] != null && n < fact[1]) return null;
        if (fact[2] != null && n > fact[2]) return null;
      }
    }
    return { key: key, configValue: mine, value: kind === "bool" ? v.toLowerCase() : v, unknown: !fact };
  }

  // The edits of a build, each checked: `trusted` names the keys the visitor typed on this page
  // (their own input, held only to the line rule a gameinfo.gi value must keep); every other edit
  // came from a link and passes checkEdit. Returns { edits, dropped: [key] }.
  function cleanEdits(convars, commands, values, edits, trusted) {
    var out = {};
    var dropped = [];
    Object.keys(edits || {}).forEach(function (k) {
      var v = String(edits[k]);
      var ok = trusted && Object.prototype.hasOwnProperty.call(trusted, k)
        ? (/^[A-Za-z0-9_.]{1,128}$/.test(k) && v && v.length <= 256 && !/["\r\n{}]|[\u0000-\u001f\u007f]/.test(v) ? v : null)
        : checkEdit(convars, commands, values, k, v);
      if (ok == null) dropped.push(k);
      else out[k] = ok;
    });
    return { edits: out, dropped: dropped };
  }

  // Everything a shared link may set, checked. `ctx`: { convars, commands, tabs (built tab ids),
  // config (the perf.json config the link names) }. Returns { state, dropped: [text] }.
  function cleanLink(o, ctx) {
    var dropped = [];
    var state = {};
    var tabs = ctx.tabs || [];
    if (o && o.p && typeof o.p === "object" && typeof o.p.i === "string" && tabs.indexOf("performance") !== -1) {
      var p = { i: o.p.i, e: {}, suggest: [] };
      ["f", "n"].forEach(function (f) {
        if (Array.isArray(o.p[f])) p[f] = o.p[f].filter(function (k) { return typeof k === "string" && /^[A-Za-z0-9_.]{1,128}$/.test(k); });
      });
      // The switches that will be on: the config's defaults, as the link turns them.
      var onKeys = Object.create(null);
      if (ctx.config) (ctx.config.optIns || []).forEach(function (opt) {
        var on = opt.on;
        if (p.f && p.f.indexOf(opt.key) !== -1) on = false;
        if (p.n && p.n.indexOf(opt.key) !== -1) on = true;
        if (on) onKeys[opt.key] = true;
      });
      var values = configValues(ctx.config);
      if (o.p.e && typeof o.p.e === "object") Object.keys(o.p.e).forEach(function (k) {
        var raw = String(o.p.e[k]);
        var v = checkEdit(ctx.convars, ctx.commands, values, k, raw);
        if (v != null) { p.e[k] = v; return; }
        var offer = Object.prototype.hasOwnProperty.call(values, k) ? suggestion(ctx.convars, ctx.commands, ctx.config, onKeys, k, raw) : null;
        if (offer) p.suggest.push(offer);
        else dropped.push("gameinfo.gi: " + k + " " + raw);
      });
      if (o.p.g === 0) p.g = 0;
      if (typeof o.p.v === "number" && o.p.v >= 0 && o.p.v < 8) p.v = Math.floor(o.p.v);
      state.p = p;
    }
    if (o && o.x && typeof o.x === "object") {
      if (tabs.indexOf("crosshair") !== -1) state.x = o.x; // clamped to numbers by the crosshair model
      else dropped.push("crosshair (that tab is not on this page)");
    }
    if (o && Array.isArray(o.b)) {
      if (tabs.indexOf("binds") === -1) dropped.push("binds (that tab is not on this page)");
      else {
        state.b = [];
        o.b.slice(0, 64).forEach(function (b) {
          var ok = Array.isArray(b) && checkBind(ctx.convars, ctx.commands, String(b[0]), String(b[1]));
          if (ok) state.b.push([String(b[0]), ok]);
          else dropped.push("bind: " + (Array.isArray(b) ? String(b[0]) + " " + String(b[1]) : String(b)));
        });
      }
    }
    if (o && o.s && typeof o.s === "object") {
      if (tabs.indexOf("settings") === -1 && tabs.indexOf("hud") === -1) dropped.push("settings (those tabs are not on this page)");
      else {
        state.s = {};
        Object.keys(o.s).slice(0, 200).forEach(function (k) {
          var v = checkSetting(ctx.convars, ctx.commands, k, o.s[k]);
          if (v == null) dropped.push("autoexec.cfg: " + k + " " + String(o.s[k]));
          else state.s[k] = v;
        });
      }
    }
    if (o && o.l && typeof o.l === "object") {
      if (tabs.indexOf("settings") === -1) dropped.push("launch options (that tab is not on this page)");
      else {
        state.l = checkLaunch(o.l);
        Object.keys(o.l).forEach(function (k) {
          if (!Object.prototype.hasOwnProperty.call(state.l, k)) dropped.push("launch option: " + k + " " + String(o.l[k]));
        });
      }
    }
    return { state: state, dropped: dropped };
  }

  // The autoexec.cfg lines for settings and binds, each checked again as it is written.
  function autoexecLines(convars, commands, set, binds) {
    var lines = [];
    Object.keys(set || {}).forEach(function (k) {
      var v = checkSetting(convars, commands, k, set[k]);
      if (v != null) lines.push(k + " " + v);
    });
    (binds || []).forEach(function (b) {
      var cmd = checkBind(convars, commands, b[0], b[1]);
      if (cmd) lines.push('bind "' + b[0] + '" "' + cmd + '"');
    });
    return lines;
  }

  var api = {
    escapeHtml: escapeHtml,
    playerSetting: playerSetting,
    checkValue: checkValue,
    checkSetting: checkSetting,
    checkBind: checkBind,
    checkEdit: checkEdit,
    suggestion: suggestion,
    configValues: configValues,
    cleanEdits: cleanEdits,
    checkLaunch: checkLaunch,
    launchLine: launchLine,
    cfgSafe: cfgSafe,
    cleanLink: cleanLink,
    autoexecLines: autoexecLines,
    BIND_KEYS: BIND_KEYS,
    BIND_ACTIONS: BIND_ACTIONS
  };
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  else root.SigilGuard = api;
})(typeof window !== "undefined" ? window : this);
