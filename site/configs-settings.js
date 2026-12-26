// The Settings step (camera, mouse, frame rate, audio, launch options) and the HUD step of
// sigilmods.app/deadlock-config. Every row is a convar the game reads from autoexec.cfg; a row
// shows only when Valve's current list has the convar for a retail game (convars.json). Ranges
// are sliders, on and off is a switch, a few named levels a segmented strip. Values the visitor
// changes go into the build's autoexec.cfg; launch options become a line for Steam. The field of
// view and the view stretch are rows of the gameinfo.gi (configs.js, View).
(function () {
  "use strict";

  var B = window.SigilBuilder, U = window.SigilUI;
  if (!B || !U) return;
  var h = U.esc;

  // A row: [key, label, kind, extra]. kind: range, bool, choice ([[value, label]]), color.
  // A range takes Valve's listed bounds unless `min` and `max` are given (Valve lists none).
  var pct = function (v) { return Math.round(v * 100) + "%"; };
  var two = function (v) { return Number(v).toFixed(2); };
  var cap = function (v) { return v === 0 ? "No cap" : String(v); };
  var READ = [["0", "Never"], ["1", "Only when poor"], ["2", "Always"]];

  var CAMERA = [
    ["citadel_camera_overrides_enabled", "Unlock the camera", "bool"],
    ["citadel_camera_override_fov", "Field of view, unlocked", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }],
    ["citadel_camera_override_ads_fov", "Aim-down-sights field of view", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }],
    ["citadel_camera_override_x_offset", "Camera distance", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }],
    ["citadel_camera_override_y_offset", "Camera side offset", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }],
    ["citadel_camera_override_z_offset", "Camera height", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }],
    ["citadel_camera_override_pivot_z_offset", "Camera pivot height", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }]
  ];

  var SETTINGS = [
    ["Mouse", [
      ["sensitivity", "Sensitivity", "range", { min: 0.1, max: 8, step: 0.01, fmt: two }],
      ["zoom_sensitivity_ratio", "Aim-down-sights ratio", "range", { min: 0.1, max: 3, step: 0.01, fmt: two, preset: ["0.818933027098955175", "1:1"] }],
      ["sensitivity_y_scale", "Vertical scale", "range", { step: 0.05, fmt: two }],
      ["mouse_inverty", "Invert vertical mouse", "bool"]
    ]],
    ["Frame rate and network", [
      ["fps_max", "Frame rate cap", "range", { min: 0, max: 400, step: 1, fmt: cap }],
      ["fps_max_ui", "Frame rate cap in menus", "range", { min: 0, max: 400, step: 1, fmt: cap }],
      ["engine_low_latency_sleep_after_client_tick", "Low latency sleep", "bool"],
      ["rate", "Download rate", "choice", { choices: [["", "Game default"], ["1000000", "1,000,000"]] }]
    ]],
    ["Audio", [
      ["volume", "Master volume", "range", { step: 0.05, fmt: pct }],
      ["snd_musicvolume", "Music volume", "range", { step: 0.05, fmt: pct }],
      ["snd_voipvolume", "Voice chat volume", "range", { step: 0.05, fmt: pct }],
      ["snd_gamevoicevolume", "Game voice volume", "range", { step: 0.05, fmt: pct }],
      ["snd_mute_losefocus", "Mute in the background", "bool"]
    ]]
  ];

  var HUD = [
    ["HUD", [
      ["citadel_hud_visible", "Show the HUD", "bool"],
      ["citadel_unit_status_show_health_value", "Health numbers on enemy bars", "bool"],
      ["citadel_unit_status_show_ally_health_value", "Health numbers on ally bars", "bool"],
      ["citadel_hud_unit_indicators_v2_show_distance", "Distance on off-screen indicators", "bool"],
      ["citadel_damage_offscreen_indicator_disabled", "Hide off-screen damage indicators", "bool"],
      ["citadel_21x9_clamp_hud", "Keep the HUD inside 21:9", "bool"],
      ["deadlock_post_match_survey_disabled", "Skip the post-match survey", "bool"],
      ["citadel_mouse_cursor_scale", "Mouse cursor size", "range", { min: 0.5, max: 3, step: 0.1, fmt: two }],
      ["citadel_subtitles_outline_thickness", "Subtitle outline", "range", { step: 1 }]
    ]],
    ["Damage numbers", [
      ["citadel_damage_text_cumulative_mode", "Damage numbers", "choice", { choices: [["0", "Each hit"], ["1", "Running total"], ["2", "Total at the end"]] }],
      ["citadel_combat_log_show_damage", "Combat log: damage", "bool"],
      ["citadel_combat_log_show_health_deltas", "Combat log: health changes", "bool"],
      ["citadel_enemy_damage_delta_color", "Damage colour on enemy bars", "color"]
    ]],
    ["Read-outs", [
      ["cl_hud_telemetry_frametime_show", "Frame rate", "choice", { choices: READ }],
      ["cl_hud_telemetry_ping_show", "Ping", "choice", { choices: READ }],
      ["cl_hud_telemetry_net_misdelivery_show", "Missed packets", "choice", { choices: READ }],
      ["cl_hud_telemetry_net_quality_graph_show", "Network graph", "choice", { choices: READ }]
    ]],
    ["Minimap", [
      ["citadel_minimap_player_width", "Hero icon size", "range", { min: 3, max: 16, step: 0.5 }],
      ["citadel_minimap_local_player_width", "Your own icon size", "range", { min: 4, max: 24, step: 0.5 }]
    ]],
    ["Pings and chat", [
      ["citadel_allow_ally_pings", "Ally pings", "bool"],
      ["citadel_allow_party_pings", "Party pings", "bool"],
      ["player_ping_indicator_enabled", "Ping indicator", "bool"],
      ["team_chat_auto_join", "Join team voice", "bool"]
    ]]
  ];

  var LAUNCH = [["novid", "Skip the intro video"], ["high", "High process priority"], ["console", "Open the console at start"], ["nojoy", "No controller support"]];
  var COLOURS = ["#ffffff", "#ff3c3c", "#ffbe00", "#ffff00", "#00ff00", "#00ffff", "#3c8cff", "#ff3cdc"];

  function isTrue(v) { return /^(1|true)$/i.test(String(v).trim()); }
  function dflt(key) { var f = B.fact(key); return f ? f.d : ""; }
  function has(key) { return Object.prototype.hasOwnProperty.call(B.S.set, key); }
  function current(key) { return has(key) ? B.S.set[key] : key in cfgNow ? cfgNow[key] : dflt(key); }
  function sameValue(a, b) {
    a = String(a).trim().replace(/^"|"$/g, "");
    b = String(b).trim().replace(/^"|"$/g, "");
    if (a.toLowerCase() === b.toLowerCase()) return true;
    if (/^(true|false|0|1)$/i.test(a) && /^(true|false|0|1)$/i.test(b)) return isTrue(a) === isTrue(b);
    return a !== "" && b !== "" && !isNaN(Number(a)) && Number(a) === Number(b);
  }
  // What the build's gameinfo.gi sets, read once per draw.
  var cfgNow = Object.create(null);

  function setValue(key, value) {
    var same = sameValue(value, dflt(key));
    // The game's default is still written when the config's gameinfo.gi sets something else.
    if (same && key in cfgNow && !sameValue(value, cfgNow[key])) same = false;
    if (same || value === "") delete B.S.set[key];
    else B.S.set[key] = value;
  }

  function hex(r, g, b) {
    return "#" + [r, g, b].map(function (v) { var s = Math.max(0, Math.min(255, Math.round(Number(v) || 0))).toString(16); return s.length === 1 ? "0" + s : s; }).join("");
  }

  var sliders = {};   // key -> slider definition, built when the row is drawn
  function rangeOf(key, x) {
    var f = B.fact(key);
    var min = x.min != null ? x.min : f.min, max = x.max != null ? x.max : f.max;
    return min == null || max == null ? null : [min, max];
  }

  function rowHtml(row) {
    var key = row[0], label = row[1], kind = row[2], x = row[3] || {};
    if (kind === "color") {
      var keys = ["_r", "_g", "_b"].map(function (s) { return key + s; });
      if (!keys.every(function (k) { return B.fact(k); })) return "";
      var value = hex(current(keys[0]), current(keys[1]), current(keys[2]));
      return '<div class="rowx rowx--wide rowx--plain" data-key="' + h(key) + '"><span class="rowx__txt"><span class="rowx__name">' + h(label) + "</span></span>" +
        '<div class="swatches" role="radiogroup" aria-label="' + h(label) + '">' + COLOURS.map(function (c) {
          return '<button class="swatch" type="button" role="radio" aria-checked="' + (c === value) + '" aria-label="' + c + '" style="background:' + c + '" data-colour="' + h(key) + '" data-v="' + c + '"></button>';
        }).join("") + '<input class="fld fld--mono swatch-hex" value="' + h(value) + '" maxlength="7" spellcheck="false" autocomplete="off" aria-label="' + h(label) + ', hex" data-colour-hex="' + h(key) + '"></div>' +
        B.infoBtn("cvar:" + keys[0], label) + "</div>";
    }
    var f = B.fact(key);
    if (!f || f.flags.indexOf("cheat") !== -1) return "";
    if (x.needs && !isTrue(current(x.needs))) return "";
    var v = current(key);
    if (kind === "bool") {
      return '<div class="rowx" data-key="' + h(key) + '" data-on="' + (isTrue(v) ? 1 : 0) + '"><button class="rowx__hit" type="button" role="switch" aria-checked="' + isTrue(v) + '" data-set-bool="' + h(key) + '">' +
        '<span class="rowx__txt"><span class="rowx__name">' + h(label) + '</span></span><span class="sw" aria-hidden="true"></span></button>' + B.infoBtn("cvar:" + key, label) + "</div>";
    }
    if (kind === "choice") {
      var blank = x.choices.some(function (c) { return c[0] === ""; });
      var chosen = has(key) ? B.S.set[key] : blank ? "" : null;
      if (chosen == null) x.choices.forEach(function (c) { if (sameValue(c[0], current(key))) chosen = c[0]; });
      return '<div class="rowx rowx--wide rowx--opt rowx--plain" data-key="' + h(key) + '"><span class="rowx__txt"><span class="rowx__name">' + h(label) + "</span></span>" +
        U.seg(x.choices, { cls: "sg--sm" + (x.choices.length > 3 ? " sg--wrap" : ""), label: label, value: chosen, attrs: ' data-set-choice="' + h(key) + '"' }) + B.infoBtn("cvar:" + key, label) + "</div>";
    }
    var r = rangeOf(key, x);
    if (!r) return "";
    var marks = [{ v: Number(dflt(key)), label: "Default" }];
    if (key in cfgNow && !sameValue(cfgNow[key], dflt(key))) marks.push({ v: Number(cfgNow[key]), label: B.configName ? B.configName() : "Config" });
    var fmt = x.fmt || function (n) { return String(n); };
    sliders[key] = { min: r[0], max: r[1], step: x.step || 1, value: Number(v), fmt: fmt, ends: [fmt(r[0]), fmt(r[1])], marks: marks, label: label };
    return '<div class="rowx rowx--wide rowx--sl rowx--plain" data-key="' + h(key) + '"><span class="rowx__txt"><span class="rowx__name">' + h(label) + "</span></span>" +
      '<div data-set-sl="' + h(key) + '"></div><span class="rowx__val" data-val>' + h(fmt(Number(v))) + "</span>" +
      (x.preset ? '<button class="blk blk--sm" type="button" data-set-preset="' + h(key) + '" data-value="' + h(x.preset[0]) + '">' + h(x.preset[1]) + "</button>" : "") +
      B.infoBtn("cvar:" + key, label) + "</div>";
  }

  function groupHtml(title, rows) {
    var body = rows.map(rowHtml).join("");
    return body ? '<section class="grp"><h3 class="grp__t">' + h(title) + '</h3><div class="rows">' + body + "</div></section>" : "";
  }

  function launchHtml() {
    var l = B.S.launch;
    var line = B.launchText();
    var num = function (name, label, ph) {
      return '<label class="srv__f"><span class="srv__l">' + h(label) + '</span><input class="fld fld--mono" inputmode="numeric" maxlength="5" data-launch-num="' + name + '" placeholder="' + ph + '" value="' + h(l[name] || "") + '"></label>';
    };
    return '<section class="grp"><h3 class="grp__t">Launch options</h3><div class="rows">' +
      LAUNCH.map(function (o) {
        return '<div class="rowx" data-on="' + (l[o[0]] ? 1 : 0) + '"><button class="rowx__hit" type="button" role="switch" aria-checked="' + !!l[o[0]] + '" data-launch="' + o[0] + '"><span class="rowx__txt"><span class="rowx__name">' + h(o[1]) +
          '</span><span class="rowx__line"><code>-' + o[0] + '</code></span></span><span class="sw" aria-hidden="true"></span></button></div>';
      }).join("") +
      '<div class="rowx rowx--wide rowx--opt rowx--plain"><span class="rowx__txt"><span class="rowx__name">Renderer</span></span>' +
      U.seg([["", "Game default"], ["dx11", "DirectX 11"], ["vulkan", "Vulkan"]], { cls: "sg--sm", label: "Renderer", value: l.api || "", attrs: ' data-launch-choice="api"' }) + "</div>" +
      '<div class="rowx rowx--wide rowx--opt rowx--plain"><span class="rowx__txt"><span class="rowx__name">Window</span></span>' +
      U.seg([["", "Game default"], ["fullscreen", "Fullscreen"], ["windowed", "Windowed"], ["borderless", "Borderless"]], { cls: "sg--sm sg--wrap", label: "Window", value: l.mode || "", attrs: ' data-launch-choice="mode"' }) + "</div>" +
      '<div class="rowx rowx--wide rowx--plain"><div class="dims">' + num("w", "Width", "1920") + num("h", "Height", "1080") + num("refresh", "Refresh rate", "144") + "</div></div>" +
      "</div>" + (line ? '<p class="cb-note"><code>' + h(line) + "</code></p>" : "") + "</section>";
  }

  // Overhead health bars are a mod the HP bar builder makes.
  function hpBarHtml() {
    return '<section class="grp"><h3 class="grp__t">Health bars</h3><div class="rows rows--1"><div class="rowx rowx--plain">' +
      '<span class="rowx__txt"><span class="rowx__name">HP bar builder</span><span class="rowx__line">Ally and enemy bar colours and size</span></span>' +
      '<a class="blk blk--sm" href="/deadlock-hp-bar">Open</a></div></div></section>';
  }

  var HUD_MODS = null;
  var allMods = false;
  // HUD layout changes are mods, not settings: the most downloaded ones on GameBanana, as links.
  // Install with Sigil opens the mod in Sigil's Install dialog.
  function hudModsHtml() {
    if (!HUD_MODS || !HUD_MODS.length) return "";
    var list = allMods ? HUD_MODS : HUD_MODS.slice(0, 6);
    return '<section class="grp"><h3 class="grp__t">HUD mods on GameBanana</h3><div class="rows rows--1">' + list.map(function (m) {
      var id = String(Number(m.id));
      return '<div class="rowx rowx--plain"><span class="rowx__txt"><span class="rowx__name">' + h(m.name) + '</span><span class="rowx__line">' + h(m.author) + "</span></span>" +
        '<a class="blk blk--sm" href="sigil://install/mod/' + id + '">Install with Sigil</a><a class="blk blk--sm" href="https://gamebanana.com/mods/' + id + '" target="_blank" rel="noopener">GameBanana</a></div>';
    }).join("") + "</div>" +
      (HUD_MODS.length > list.length ? '<div><button class="blk" type="button" data-mods-all>All ' + HUD_MODS.length + "</button></div>" : "") + "</section>";
  }

  function keysOf(groups) {
    var out = [];
    groups.forEach(function (g) { g[1].forEach(function (r) { if (r[2] === "color") ["_r", "_g", "_b"].forEach(function (s) { out.push(r[0] + s); }); else out.push(r[0]); }); });
    return out;
  }
  function wireSliders(mount) {
    B.$$("[data-set-sl]", mount).forEach(function (el) {
      var key = el.getAttribute("data-set-sl"), def = sliders[key];
      if (!def) return;
      var val = B.$("[data-val]", el.parentNode);
      def.onInput = function (v) {
        val.textContent = def.fmt(v);
        setValue(key, String(v));
        B.changed();
      };
      new U.Slider(el, def);
    });
    U.placeAll(mount);
  }

  function tab(groups, extra) {
    var mountEl = null, cameraEl = null;
    var all = keysOf(groups.concat(extra.camera ? [["", CAMERA]] : []));
    function draw() {
      if (!mountEl) return;
      cfgNow = B.configValues();
      mountEl.innerHTML = groups.map(function (g) { return groupHtml(g[0], g[1]); }).join("") + (extra.launch ? launchHtml() : "") + (extra.mods ? hpBarHtml() + hudModsHtml() : "");
      wireSliders(mountEl);
      if (cameraEl) {
        cameraEl.innerHTML = CAMERA.map(rowHtml).join("");
        wireSliders(cameraEl);
      }
    }
    function wire(el) {
      el.addEventListener("click", function (e) {
        var t = e.target.closest("button");
        if (!t) return;
        var k;
        if ((k = t.getAttribute("data-set-bool"))) { setValue(k, isTrue(current(k)) ? "false" : "true"); draw(); B.changed(); }
        else if (t.matches("[data-set-choice] > .sg__b")) { setValue(t.parentNode.getAttribute("data-set-choice"), t.getAttribute("data-v")); draw(); B.changed(); }
        else if ((k = t.getAttribute("data-colour"))) {
          var c = t.getAttribute("data-v");
          setValue(k + "_r", String(parseInt(c.slice(1, 3), 16)));
          setValue(k + "_g", String(parseInt(c.slice(3, 5), 16)));
          setValue(k + "_b", String(parseInt(c.slice(5, 7), 16)));
          draw(); B.changed();
        } else if ((k = t.getAttribute("data-set-preset"))) { setValue(k, t.getAttribute("data-value")); draw(); B.changed(); }
        else if ((k = t.getAttribute("data-launch"))) {
          if (B.S.launch[k]) delete B.S.launch[k]; else B.S.launch[k] = true;
          draw(); B.changed();
        } else if (t.matches("[data-launch-choice] > .sg__b")) {
          var name = t.parentNode.getAttribute("data-launch-choice"), v = t.getAttribute("data-v");
          if (v) B.S.launch[name] = v; else delete B.S.launch[name];
          draw(); B.changed();
        } else if (t.hasAttribute("data-mods-all")) { allMods = true; draw(); }
      });
      el.addEventListener("change", function (e) {
        var t = e.target;
        var k = t.getAttribute("data-colour-hex");
        if (k && /^#?[0-9a-f]{6}$/i.test(t.value.trim())) {
          var c = t.value.trim().replace(/^#/, "");
          setValue(k + "_r", String(parseInt(c.slice(0, 2), 16)));
          setValue(k + "_g", String(parseInt(c.slice(2, 4), 16)));
          setValue(k + "_b", String(parseInt(c.slice(4, 6), 16)));
          draw(); B.changed();
        }
        var n = t.getAttribute("data-launch-num");
        if (n) {
          var val = t.value.trim();
          if (/^\d{1,5}$/.test(val) && Number(val) >= 1) B.S.launch[n] = val; else delete B.S.launch[n];
          draw(); B.changed();
        }
      });
    }
    return {
      render: function (mount) {
        if (mountEl !== mount) { mountEl = mount; wire(mount); }
        draw();
        if (extra.mods && HUD_MODS === null) {
          HUD_MODS = [];
          fetch("/data/configs/hud-mods.json", { credentials: "omit" }).then(function (r) { return r.json(); })
            .then(function (d) { HUD_MODS = d.mods || []; draw(); }).catch(function () {});
        }
      },
      renderCamera: extra.camera ? function (el) { if (cameraEl !== el) { cameraEl = el; wire(el); } draw(); } : null,
      keys: all,
      count: function () {
        return all.filter(function (k) { return has(k); }).length + (extra.launch ? Object.keys(B.S.launch).length : 0);
      },
      reset: function () {
        all.forEach(function (k) { delete B.S.set[k]; });
        if (extra.launch) Object.keys(B.S.launch).forEach(function (k) { delete B.S.launch[k]; });
        draw();
      },
      // The base changed: marks for the config's own values follow.
      base: draw,
      // Drawn again when it comes on screen: the gameinfo.gi rows may have changed what the config sets.
      shown: draw
    };
  }

  B.register("settings", tab(SETTINGS, { launch: true, camera: true }));
  B.register("hud", tab(HUD, { mods: true }));
})();
