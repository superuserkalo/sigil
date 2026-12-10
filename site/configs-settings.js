// The Settings and FOV tab and the HUD tab of sigilmods.app/deadlock-config. Every row is a convar
// the game reads from autoexec.cfg; a row shows only when Valve's current list has the convar for a
// retail game (site/data/configs/convars.json), with its range from that list. Values the visitor
// changes go into the autoexec.cfg in Your build; launch options become a line for Steam.
(function () {
  "use strict";

  var B = window.SigilBuilder;
  if (!B) return;
  var h = B.h;

  // [key, label, kind, extra]. kind: range (step), bool, choice ([[value, label]]), number (step).
  var SETTINGS = [
    ["Field of view", [
      ["citadel_camera_hero_fov", "Field of view", "range", { step: 1 }],
      ["citadel_camera_overrides_enabled", "Unlock the camera (wider FOV and camera position)", "bool"],
      ["citadel_camera_override_fov", "Field of view, unlocked", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }],
      ["citadel_camera_override_ads_fov", "Aim-down-sights field of view, unlocked", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }],
      ["citadel_camera_override_x_offset", "Camera distance behind the hero", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }],
      ["citadel_camera_override_y_offset", "Camera side offset", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }],
      ["citadel_camera_override_z_offset", "Camera height offset", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }],
      ["citadel_camera_override_pivot_z_offset", "Camera pivot height", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }]
    ]],
    ["Mouse", [
      ["sensitivity", "Sensitivity", "number", { step: 0.01 }],
      ["zoom_sensitivity_ratio", "Aim-down-sights sensitivity ratio", "number", { step: 0.01, preset: ["0.818933027098955175", "Match hip fire (1:1)"] }],
      ["sensitivity_y_scale", "Vertical sensitivity scale", "range", { step: 0.05 }],
      ["mouse_inverty", "Invert vertical mouse", "bool"]
    ]],
    ["Frame rate and latency", [
      ["fps_max", "Frame rate cap (0 is no cap)", "number", { step: 1, min: 0, max: 1000 }],
      ["fps_max_ui", "Frame rate cap in menus (0 is no cap)", "number", { step: 1, min: 0, max: 1000 }],
      ["engine_low_latency_sleep_after_client_tick", "Low latency sleep after the client tick", "bool"]
    ]],
    ["Network", [
      ["rate", "Max download rate", "choice", { choices: [["", "Game default"], ["1000000", "1,000,000 (most players use this)"]] }]
    ]],
    ["Audio", [
      ["volume", "Master volume", "range", { step: 0.05 }],
      ["snd_musicvolume", "Music volume", "range", { step: 0.05 }],
      ["snd_voipvolume", "Voice chat volume", "range", { step: 0.05 }],
      ["snd_gamevoicevolume", "Game voice volume", "range", { step: 0.05 }],
      ["snd_mute_losefocus", "Mute when the game is in the background", "bool"]
    ]]
  ];

  var HUD = [
    ["HUD", [
      ["citadel_hud_visible", "Show the HUD", "bool"],
      ["citadel_unit_status_show_health_value", "Health numbers on enemy health bars", "bool"],
      ["citadel_unit_status_show_ally_health_value", "Health numbers on ally health bars", "bool"],
      ["citadel_hud_unit_indicators_v2_show_distance", "Distance on off-screen indicators", "bool"],
      ["citadel_21x9_clamp_hud", "Keep the HUD inside 21:9 on wider screens", "bool"],
      ["citadel_damage_offscreen_indicator_disabled", "Hide off-screen damage indicators", "bool"],
      ["citadel_mouse_cursor_scale", "Mouse cursor size", "number", { step: 0.1 }],
      ["citadel_subtitles_outline_thickness", "Subtitle outline thickness", "range", { step: 1 }],
      ["deadlock_post_match_survey_disabled", "Skip the post-match survey", "bool"]
    ]],
    ["Damage numbers", [
      ["citadel_damage_text_cumulative_mode", "Damage numbers", "choice", { choices: [["0", "Each hit"], ["1", "Running total while dealing damage"], ["2", "Total once damage stops"]] }],
      ["citadel_combat_log_show_damage", "Combat log: damage", "bool"],
      ["citadel_combat_log_show_health_deltas", "Combat log: health changes", "bool"],
      ["citadel_enemy_damage_delta_color", "Damage number colour on enemies", "color"]
    ]],
    ["Performance read-outs", [
      ["cl_hud_telemetry_frametime_show", "Frame rate", "choice", { choices: [["0", "Never"], ["1", "Only when poor"], ["2", "Always"]] }],
      ["cl_hud_telemetry_ping_show", "Ping", "choice", { choices: [["0", "Never"], ["1", "Only when poor"], ["2", "Always"]] }],
      ["cl_hud_telemetry_net_misdelivery_show", "Missed network packets", "choice", { choices: [["0", "Never"], ["1", "Only when poor"], ["2", "Always"]] }],
      ["cl_hud_telemetry_net_quality_graph_show", "Network quality graph", "choice", { choices: [["0", "Never"], ["1", "Only when poor"], ["2", "Always"]] }]
    ]],
    ["Minimap", [
      ["citadel_minimap_player_width", "Hero icon size", "number", { step: 0.5 }],
      ["citadel_minimap_local_player_width", "Your own icon size", "number", { step: 0.5 }]
    ]],
    ["Pings and chat", [
      ["citadel_allow_ally_pings", "Show ally pings", "bool"],
      ["citadel_allow_party_pings", "Show party pings", "bool"],
      ["player_ping_indicator_enabled", "Ping indicator", "bool"],
      ["team_chat_auto_join", "Join team voice automatically", "bool"]
    ]]
  ];

  function isTrue(v) { return /^(1|true)$/i.test(String(v).trim()); }
  function dflt(key) { var f = B.fact(key); return f ? f.d : ""; }
  function current(key) { return Object.prototype.hasOwnProperty.call(B.S.set, key) ? B.S.set[key] : dflt(key); }

  function setValue(key, value) {
    var def = dflt(key);
    var same = value === def || (value !== "" && def !== "" && !isNaN(Number(value)) && Number(value) === Number(def)) ||
      (/^(true|false|0|1)$/i.test(value) && /^(true|false|0|1)$/i.test(def) && isTrue(value) === isTrue(def));
    if (same || value === "") delete B.S.set[key];
    else B.S.set[key] = value;
  }

  function hex(r, g, b) {
    return "#" + [r, g, b].map(function (v) { var s = Math.max(0, Math.min(255, Math.round(Number(v) || 0))).toString(16); return s.length === 1 ? "0" + s : s; }).join("");
  }

  function rowHtml(row) {
    var key = row[0], label = row[1], kind = row[2], x = row[3] || {};
    if (kind === "color") {
      var keys = ["_r", "_g", "_b"].map(function (s) { return key + s; });
      if (!keys.every(function (k) { return B.fact(k); })) return "";
      var id = "set-" + key;
      return '<div class="cb-set"><label class="cb-set__label" for="' + id + '">' + h(label) + '</label>' +
        '<span class="cb-set__ctl"><input type="color" id="' + id + '" class="cb-set__color" data-set-color="' + h(key) + '" value="' +
        hex(current(keys[0]), current(keys[1]), current(keys[2])) + '"></span>' +
        '<span class="cb-set__key"><button type="button" class="cb-key" data-key="' + h(keys[0]) + '">' + h(key) + "_r/g/b</button></span></div>";
    }
    var f = B.fact(key);
    if (!f) return "";
    if (f.flags.indexOf("cheat") !== -1) return "";
    var hidden = x.needs && !isTrue(current(x.needs));
    var value = current(key);
    var id2 = "set-" + key;
    var mine = Object.prototype.hasOwnProperty.call(B.S.set, key);
    var ctl;
    var min = x.min != null ? x.min : f.min, max = x.max != null ? x.max : f.max;
    if (kind === "bool") {
      ctl = '<input type="checkbox" id="' + id2 + '" data-set="' + h(key) + '"' + (isTrue(value) ? " checked" : "") + ">";
    } else if (kind === "choice") {
      ctl = '<select class="cb-input" id="' + id2 + '" data-set="' + h(key) + '">' + x.choices.map(function (c) {
        var v = c[0] === "" ? "" : c[0];
        var on = (mine ? B.S.set[key] : "") === v || (!mine && v !== "" && Number(v) === Number(dflt(key)) && !x.choices.some(function (cc) { return cc[0] === ""; }));
        return '<option value="' + h(v) + '"' + (on ? " selected" : "") + ">" + h(c[1]) + "</option>";
      }).join("") + "</select>";
    } else if (kind === "range" && min != null && max != null) {
      ctl = '<input type="range" id="' + id2 + '" data-set="' + h(key) + '" min="' + min + '" max="' + max + '" step="' + (x.step || 1) + '" value="' + h(value) + '">' +
        '<input type="number" class="cb-input cb-input--num" data-set="' + h(key) + '" min="' + min + '" max="' + max + '" step="' + (x.step || 1) + '" value="' + h(value) + '" aria-label="' + h(label) + ' value">';
    } else {
      ctl = '<input type="number" class="cb-input cb-input--num cb-input--wide" id="' + id2 + '" data-set="' + h(key) + '"' +
        (min != null ? ' min="' + min + '"' : "") + (max != null ? ' max="' + max + '"' : "") + ' step="' + (x.step || "any") + '" value="' + h(value) + '">';
      if (x.preset) ctl += '<button type="button" class="cb-link" data-set-preset="' + h(key) + '" data-value="' + h(x.preset[0]) + '">' + h(x.preset[1]) + "</button>";
    }
    return '<div class="cb-set' + (kind === "bool" ? " cb-set--bool" : "") + (mine ? " is-mine" : "") + '"' + (hidden ? " hidden" : "") + ' data-row="' + h(key) + '">' +
      '<label class="cb-set__label" for="' + id2 + '">' + h(label) + "</label>" +
      '<span class="cb-set__ctl">' + ctl + "</span>" +
      '<span class="cb-set__key"><button type="button" class="cb-key" data-key="' + h(key) + '">' + h(key) + "</button>" +
      (mine ? '<button type="button" class="cb-undo" data-set-undo="' + h(key) + '" aria-label="Back to the default for ' + h(label) + '">Default</button>' : "") + "</span></div>";
  }

  function groupsHtml(groups) {
    return groups.map(function (g) {
      var rows = g[1].map(rowHtml).join("");
      if (!rows) return "";
      return '<fieldset class="cb-fs cb-fs--set"><legend>' + h(g[0]) + "</legend>" + rows + "</fieldset>";
    }).join("");
  }

  var LAUNCH = [
    ["novid", "Skip the intro video", "-novid"],
    ["high", "High process priority", "-high"],
    ["console", "Open the console at start", "-console"],
    ["nojoy", "No controller support", "-nojoy"]
  ];

  function launchHtml() {
    var l = B.S.launch;
    var checks = LAUNCH.map(function (o) {
      return '<label class="cb-switch cb-switch--block"><input type="checkbox" data-launch="' + o[0] + '"' + (l[o[0]] ? " checked" : "") + "> " + h(o[1]) + " <code>" + h(o[2]) + "</code></label>";
    }).join("");
    var sel = function (name, label, opts) {
      return '<label class="cb-field"><span>' + h(label) + '</span><select class="cb-input" data-launch="' + name + '">' + opts.map(function (o) {
        return '<option value="' + o[0] + '"' + ((l[name] || "") === o[0] ? " selected" : "") + ">" + h(o[1]) + "</option>";
      }).join("") + "</select></label>";
    };
    var num = function (name, label, ph) {
      return '<label class="cb-field"><span>' + h(label) + '</span><input type="number" class="cb-input" data-launch="' + name + '" min="1" max="10000" step="1" placeholder="' + ph + '" value="' + h(l[name] || "") + '"></label>';
    };
    return '<fieldset class="cb-fs cb-fs--set"><legend>Launch options</legend>' + checks +
      '<div class="cb-launch">' +
      sel("api", "Renderer", [["", "Game default"], ["dx11", "DirectX 11"], ["vulkan", "Vulkan"]]) +
      sel("mode", "Window", [["", "Game default"], ["fullscreen", "Fullscreen"], ["windowed", "Windowed"], ["borderless", "Borderless"]]) +
      num("w", "Width", "1920") + num("h", "Height", "1080") + num("refresh", "Refresh rate", "144") +
      "</div><p class=\"cb-file__fine\">The line to paste into Steam is in Your build.</p></fieldset>";
  }

  var HUD_MODS = null;

  // HUD layout changes are mods (Panorama files in a VPK), not settings: the most downloaded ones on
  // GameBanana, as text and links. Install with Sigil opens the mod in Sigil's Install dialog.
  function hudModsHtml() {
    if (!HUD_MODS || !HUD_MODS.length) return "";
    return '<fieldset class="cb-fs cb-fs--set"><legend>HUD mods</legend>' +
      '<p class="cb-file__fine cb-set-note">Moving or restyling HUD parts takes a mod. The most downloaded on GameBanana:</p>' +
      '<ul class="cb-mods">' + HUD_MODS.map(function (m) {
        var id = String(Number(m.id));
        return '<li class="cb-mod"><span class="cb-mod__name">' + h(m.name) + '</span><span class="cb-mod__meta">' + h(m.author) +
          (m.category && m.category !== "HUD" ? " · " + h(m.category) : "") + "</span>" +
          '<span class="cb-mod__acts"><a class="cb-link" href="sigil://install/mod/' + id + '">Install with Sigil</a>' +
          '<a class="cb-link" href="https://gamebanana.com/mods/' + id + '" rel="noopener">GameBanana</a></span></li>';
      }).join("") + "</ul>" +
      '<p class="cb-file__fine">Install with Sigil opens the mod in Sigil when Sigil is installed.</p></fieldset>';
  }

  function render(mount, groups, withLaunch, note, mods) {
    mount.innerHTML = (note || "") + groupsHtml(groups) + (withLaunch ? launchHtml() : "") + (mods ? hudModsHtml() : "");
  }

  function wire(mount, rerender) {
    mount.addEventListener("input", function (e) {
      var t = e.target;
      if (t.hasAttribute("data-set") && (t.type === "range" || t.type === "number")) {
        if (t.value === "") return;
        var key = t.getAttribute("data-set");
        B.$$('[data-set="' + key + '"]', mount).forEach(function (el) { if (el !== t) el.value = t.value; });
        setValue(key, t.value);
        B.changed();
      }
    });
    mount.addEventListener("change", function (e) {
      var t = e.target;
      if (t.hasAttribute("data-set")) {
        var key = t.getAttribute("data-set");
        var v = t.type === "checkbox" ? (t.checked ? "true" : "false") : t.value;
        if (t.type === "number" && v !== "") {
          var n = Number(v), min = t.min !== "" ? Number(t.min) : null, max = t.max !== "" ? Number(t.max) : null;
          if (min != null && n < min) v = String(min);
          if (max != null && n > max) v = String(max);
        }
        setValue(key, v);
        rerender();
        B.changed();
      } else if (t.hasAttribute("data-set-color")) {
        var base = t.getAttribute("data-set-color");
        var c = t.value;
        setValue(base + "_r", String(parseInt(c.slice(1, 3), 16)));
        setValue(base + "_g", String(parseInt(c.slice(3, 5), 16)));
        setValue(base + "_b", String(parseInt(c.slice(5, 7), 16)));
        rerender();
        B.changed();
      } else if (t.hasAttribute("data-launch")) {
        var name = t.getAttribute("data-launch");
        var val = t.type === "checkbox" ? t.checked : t.value.trim();
        if (t.type === "number" && val !== "" && !/^\d{1,5}$/.test(val)) val = "";
        if (val === false || val === "") delete B.S.launch[name];
        else B.S.launch[name] = val;
        B.changed();
      }
    });
    mount.addEventListener("click", function (e) {
      var undo = e.target.closest("[data-set-undo]");
      if (undo) {
        delete B.S.set[undo.getAttribute("data-set-undo")];
        rerender();
        B.changed();
        return;
      }
      var p = e.target.closest("[data-set-preset]");
      if (p) {
        setValue(p.getAttribute("data-set-preset"), p.getAttribute("data-value"));
        rerender();
        B.changed();
      }
    });
  }

  function tab(groups, withLaunch, note, mods) {
    var wired = false;
    return {
      render: function (mount) {
        var again = function () {
          var focus = document.activeElement && mount.contains(document.activeElement) ? document.activeElement.id : null;
          render(mount, groups, withLaunch, note, mods);
          if (focus && document.getElementById(focus)) document.getElementById(focus).focus();
        };
        again();
        if (!wired) { wire(mount, again); wired = true; }
        if (mods && HUD_MODS === null) {
          HUD_MODS = [];
          fetch("/data/configs/hud-mods.json", { credentials: "omit" }).then(function (r) { return r.json(); })
            .then(function (d) { HUD_MODS = d.mods || []; again(); }).catch(function () {});
        }
      }
    };
  }

  var FOV_NOTE = '<p class="cb-file__fine cb-set-note">The game\'s own slider stops at 90. Unlocking the camera uses Valve\'s camera override settings; that is not checked against matchmaking rules.</p>';
  B.register("settings", tab(SETTINGS, true, FOV_NOTE));
  B.register("hud", tab(HUD, false, "", true));
})();
