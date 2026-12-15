// The Settings and FOV step and the HUD step of sigilmods.app/deadlock-config. Every row is a convar
// the game reads from autoexec.cfg; a row shows only when Valve's current list has the convar for a
// retail game (site/data/configs/convars.json), with its range from that list. Values the visitor
// changes go into the autoexec.cfg of the build; launch options become a line for Steam. Groups
// are disclosures: the ones most players touch start open.
(function () {
  "use strict";

  var B = window.SigilBuilder;
  if (!B) return;
  var h = B.h;
  var C = B.C;

  // [group, rows, open at first]. A row: [key, label, kind, extra]. kind: range (step), bool,
  // choice ([[value, label]]), number (step), color.
  var SETTINGS = [
    ["Field of view", [
      ["citadel_camera_hero_fov", "Field of view", "range", { step: 1 }],
      ["citadel_camera_overrides_enabled", "Unlock the camera", "bool", { note: "Not checked against matchmaking rules." }],
      ["citadel_camera_override_fov", "Field of view, unlocked", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }],
      ["citadel_camera_override_ads_fov", "Aim-down-sights field of view, unlocked", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }],
      ["citadel_camera_override_x_offset", "Camera distance behind the hero", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }],
      ["citadel_camera_override_y_offset", "Camera side offset", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }],
      ["citadel_camera_override_z_offset", "Camera height offset", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }],
      ["citadel_camera_override_pivot_z_offset", "Camera pivot height", "range", { step: 1, needs: "citadel_camera_overrides_enabled" }]
    ], true],
    ["Mouse", [
      ["sensitivity", "Sensitivity", "number", { step: 0.01 }],
      ["zoom_sensitivity_ratio", "Aim-down-sights sensitivity ratio", "number", { step: 0.01, preset: ["0.818933027098955175", "Match hip fire (1:1)"] }],
      ["sensitivity_y_scale", "Vertical sensitivity scale", "range", { step: 0.05 }],
      ["mouse_inverty", "Invert vertical mouse", "bool"]
    ], true],
    ["Frame rate and network", [
      ["fps_max", "Frame rate cap (0 is no cap)", "number", { step: 1, min: 0, max: 1000 }],
      ["fps_max_ui", "Frame rate cap in menus (0 is no cap)", "number", { step: 1, min: 0, max: 1000 }],
      ["engine_low_latency_sleep_after_client_tick", "Low latency sleep after the client tick", "bool"],
      ["rate", "Max download rate", "choice", { choices: [["", "Game default"], ["1000000", "1,000,000"]] }]
    ], true],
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
    ], true],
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

  var SC = window.SigilShowcase;

  function isTrue(v) { return /^(1|true)$/i.test(String(v).trim()); }
  function dflt(key) { var f = B.fact(key); return f ? f.d : ""; }
  function has(key) { return Object.prototype.hasOwnProperty.call(B.S.set, key); }
  function current(key) { return has(key) ? B.S.set[key] : dflt(key); }
  function sameValue(a, b) {
    a = String(a).trim().replace(/^"|"$/g, "");
    b = String(b).trim().replace(/^"|"$/g, "");
    if (a.toLowerCase() === b.toLowerCase()) return true;
    if (/^(true|false|0|1)$/i.test(a) && /^(true|false|0|1)$/i.test(b)) return isTrue(a) === isTrue(b);
    return a !== "" && b !== "" && !isNaN(Number(a)) && Number(a) === Number(b);
  }

  // What the build's gameinfo.gi sets, read once per draw.
  var cfgNow = Object.create(null);

  // Valve's range for a convar, [min, max] (null is no bound).
  function range(key) { var f = B.fact(key); return f ? [f.min, f.max] : [null, null]; }
  // The value the game uses: it clamps every set to the range, gameinfo.gi included.
  function inGame(key, value) {
    var r = range(key);
    return SC ? SC.clamp(value, r[0], r[1]) : { value: String(value), capped: false };
  }

  // ---------------------------------------------------------------- the field of view picture

  function fovState() {
    return SC.buildFov(B.S.set, function (k) { return k in cfgNow ? cfgNow[k] : null; }, dflt, range);
  }

  // The stock view against the build's, from the same tan(fov / 2) maths either way: a view cone
  // drawn here, or the wide screenshot from the manifest with the narrower view framed inside it.
  function fovPic(st) {
    var shot = B.showcase() && SC.lookup(B.showcase(), ["fov"]);
    if (!shot) return SC.coneSvg(st.stock, st.fov);
    var v = SC.shotView(shot.shotFov, st.stock, st.fov);
    var pct = (v.frame * 100).toFixed(2) + "%";
    return '<div class="fov__shot" style="aspect-ratio:' + shot.w + " / " + shot.h + '">' +
      '<img src="' + h(shot.poster) + '" alt="' + h(shot.alt) + '" width="' + shot.w + '" height="' + shot.h + '" loading="lazy" decoding="async" style="transform:scale(' + v.imgScale.toFixed(4) + ')">' +
      '<span class="fov__frame"' + (v.frame > 0.995 ? " hidden" : "") + ' style="width:' + pct + ";height:" + pct + '"><span class="fov__tag">' + (v.innerIs === "stock" ? "Stock" : "Yours") + "</span></span>" +
      '<span class="fov__tag fov__tag--outer">' + (v.innerIs === "stock" ? "Yours" : "Stock") + "</span></div>" +
      (v.clamped ? '<p class="cb-note">The picture was taken at ' + h(shot.shotFov) + ": a wider view is cut there.</p>" : "");
  }

  function fovFacts(st) {
    var pct = Math.round(SC.widthGain(st.stock, st.fov) * 100);
    var line = st.fov === st.stock ? "The game's stock view." :
      pct === 0 ? "About as wide as stock " + st.stock + "." :
      Math.abs(pct) + "% " + (pct > 0 ? "wider" : "narrower") + " than stock " + st.stock + " at any distance.";
    var from = st.from === "autoexec" ? "your autoexec.cfg" : st.from === "gameinfo" ? "the config's gameinfo.gi" : "the game's default";
    var capped = st.capped ? (st.from === "gameinfo" ? "The config sets " : "This build sets ") + st.asked + ". The game caps this at " + st.fov + "." : "";
    return '<p class="fov__num">' + h(st.fov) + '<span class="fov__deg">&deg;</span></p>' +
      '<p class="fov__gain">' + h(line) + "</p>" +
      '<p class="fov__src"><code>' + h(st.key) + " " + h(st.fov) + "</code> from " + h(from) + "</p>" +
      (capped ? '<p class="cb-compat">' + h(capped) + "</p>" : "") +
      '<p class="fov__legend" aria-hidden="true"><span class="fov__sw fov__sw--stock"></span>Stock ' + h(st.stock) + '<span class="fov__sw fov__sw--yours"></span>Yours ' + h(st.fov) + "</p>";
  }

  function fovHtml() {
    if (!SC) return "";
    var st = fovState();
    return '<div class="fov" data-fov data-sc-host><div class="fov__pic" data-fov-pic>' + fovPic(st) + '</div><div class="fov__facts" data-fov-facts aria-live="polite">' + fovFacts(st) + "</div></div>";
  }

  // While a slider moves: the numbers and the picture follow without a redraw of the rows.
  function updateFov(mount) {
    var box = mount.querySelector("[data-fov]");
    if (!box || !SC) return;
    var st = fovState();
    box.querySelector("[data-fov-facts]").innerHTML = fovFacts(st);
    var shot = B.showcase() && SC.lookup(B.showcase(), ["fov"]);
    var img = box.querySelector(".fov__shot img");
    if (!shot || !img) { box.querySelector("[data-fov-pic]").innerHTML = fovPic(st); return; }
    var v = SC.shotView(shot.shotFov, st.stock, st.fov);
    img.style.transform = "scale(" + v.imgScale.toFixed(4) + ")";
    var frame = box.querySelector(".fov__frame");
    frame.hidden = v.frame > 0.995;
    frame.style.width = frame.style.height = (v.frame * 100).toFixed(2) + "%";
    frame.querySelector(".fov__tag").textContent = v.innerIs === "stock" ? "Stock" : "Yours";
    box.querySelector(".fov__tag--outer").textContent = v.innerIs === "stock" ? "Yours" : "Stock";
  }

  // ---------------------------------------------------------------- notes on a row

  // A short line under a row: what else in the build sets the same thing, or what it overrides.
  function compatHtml(key) {
    var lines = [];
    if (key === "citadel_camera_hero_fov" && SC && fovState().unlocked) {
      lines.push(["compat", "Not used while the camera is unlocked: the unlocked field of view is."]);
    }
    if (key in cfgNow) {
      var cv = inGame(key, cfgNow[key]);
      var clash = has(key) && !sameValue(B.S.set[key], cv.value);
      // A value outside Valve's range is clamped by the game: say what it really uses.
      // (The field of view picture above already says it for the setting it shows.)
      if (cv.capped && !(SC && fovState().key === key)) lines.push(["compat", "The config sets " + String(cfgNow[key]).replace(/^"|"$/g, "") + ". The game caps this at " + cv.value + "."]);
      if (clash) lines.push(["compat", cv.capped ? "Your autoexec.cfg sets it too. Keep one of the two." : "The config sets " + cv.value + " in gameinfo.gi too. Keep one of the two."]);
      else if (!has(key) && !cv.capped) lines.push(["note", "The config sets " + cv.value + " in gameinfo.gi."]);
    }
    if (key === "citadel_hud_visible" && has(key) && !isTrue(B.S.set[key])) lines.push(["compat", "Hides the whole HUD, these settings included."]);
    return lines.map(function (l) { return '<p class="cb-set__more ' + (l[0] === "compat" ? "cb-compat" : "cb-note") + '">' + h(l[1]) + "</p>"; }).join("");
  }

  function setValue(key, value) {
    var def = dflt(key);
    var same = value === def || (value !== "" && def !== "" && !isNaN(Number(value)) && Number(value) === Number(def)) ||
      (/^(true|false|0|1)$/i.test(value) && /^(true|false|0|1)$/i.test(def) && isTrue(value) === isTrue(def));
    // The game's default is still written when the config's gameinfo.gi sets something else.
    if (same && key in cfgNow && !sameValue(value, inGame(key, cfgNow[key]).value)) same = false;
    if (same || value === "") delete B.S.set[key];
    else B.S.set[key] = value;
  }

  function hex(r, g, b) {
    return "#" + [r, g, b].map(function (v) { var s = Math.max(0, Math.min(255, Math.round(Number(v) || 0))).toString(16); return s.length === 1 ? "0" + s : s; }).join("");
  }

  // A few short choices are a segmented control; longer ones a dropdown.
  function fitsSeg(choices) {
    return choices.length <= 4 && choices.reduce(function (n, c) { return n + c[1].length; }, 0) <= 30;
  }

  function rowShell(key, id, label, ctl, mine, hidden, note, tipKey, tipText, bool, more) {
    return '<div class="cb-set' + (bool ? " cb-set--bool" : "") + (mine ? " is-mine" : "") + '"' + (hidden ? " hidden" : "") + ' data-row="' + h(key) + '">' +
      '<div class="cb-set__name" data-ctl><label class="cb-label" for="' + id + '" id="' + id + '-l">' + h(label) + "</label>" +
      (note ? '<span class="cb-note">' + h(note) + "</span>" : "") +
      '<button type="button" class="cb-key" id="' + id + '-tip" data-key="' + h(tipKey) + '" title="' + h(tipText) + '" data-probe-ok="target clipped"><span>' + h(tipText) + "</span></button></div>" +
      '<div class="cb-set__ctl">' + ctl + "</div>" +
      '<div class="cb-set__end">' + (mine ? '<button type="button" class="linkbtn" id="' + id + '-reset" data-set-undo="' + h(key) + '" aria-label="Back to the default for ' + h(label) + '">Reset</button>' : "") + "</div>" +
      (more || "") + "</div>";
  }

  // The showcase picture for a row: one for the value it has now, else one for the setting.
  function rowMedia(key, value) {
    return B.media(["set:" + key + "=" + String(value).replace(/[^A-Za-z0-9._-]/g, ""), "set:" + key], { cls: "cb-set__media" });
  }

  function rowHtml(row) {
    var key = row[0], label = row[1], kind = row[2], x = row[3] || {};
    var id = "set-" + B.domId(key);
    if (kind === "color") {
      var keys = ["_r", "_g", "_b"].map(function (s) { return key + s; });
      if (!keys.every(function (k) { return B.fact(k); })) return "";
      var value = hex(current(keys[0]), current(keys[1]), current(keys[2]));
      var changed = keys.some(has);
      return rowShell(key, id, label,
        '<span class="ctl-color"><input type="color" id="' + id + '" data-set-color="' + h(key) + '" value="' + value + '">' +
        '<input type="text" class="ctl-input ctl-color__hex cb-mono" id="' + id + '-hex" value="' + value + '" maxlength="7" autocomplete="off" spellcheck="false" aria-label="' + h(label) + ', hex"></span>',
        changed, false, "", keys[0], key + "_r/g/b");
    }
    var f = B.fact(key);
    if (!f) return "";
    if (f.flags.indexOf("cheat") !== -1) return "";
    var hidden = x.needs && !isTrue(current(x.needs));
    var v = current(key);
    var mine = has(key);
    var ctl;
    var min = x.min != null ? x.min : f.min, max = x.max != null ? x.max : f.max;
    if (kind === "bool") {
      ctl = C.html.toggle("", { id: id, checked: isTrue(v), attrs: { "data-set": key, "aria-labelledby": id + "-l" } });
    } else if (kind === "choice") {
      var blank = x.choices.some(function (c) { return c[0] === ""; });
      var chosen = mine ? B.S.set[key] : blank ? "" : null;
      if (chosen == null) x.choices.forEach(function (c) { if (Number(c[0]) === Number(dflt(key))) chosen = c[0]; });
      if (fitsSeg(x.choices)) ctl = C.html.seg(x.choices, { name: id, value: chosen, labelledby: id + "-l", attrs: { "data-set": key } });
      else ctl = C.html.select(x.choices, { id: id, value: chosen, attrs: { "data-set": key } });
    } else if (kind === "range" && min != null && max != null) {
      ctl = '<input type="range" class="ctl-range" id="' + id + '" data-set="' + h(key) + '" min="' + min + '" max="' + max + '" step="' + (x.step || 1) + '" value="' + h(v) + '">' +
        '<input type="number" class="ctl-num" id="' + id + '-n" data-set="' + h(key) + '" min="' + min + '" max="' + max + '" step="' + (x.step || 1) + '" value="' + h(v) + '" aria-label="' + h(label) + ' value">';
    } else {
      ctl = '<input type="number" class="ctl-num ctl-num--wide" id="' + id + '" data-set="' + h(key) + '"' +
        (min != null ? ' min="' + min + '"' : "") + (max != null ? ' max="' + max + '"' : "") + ' step="' + (x.step || "any") + '" value="' + h(v) + '">' +
        (x.preset ? '<button type="button" class="linkbtn" id="' + id + '-preset" data-set-preset="' + h(key) + '" data-value="' + h(x.preset[0]) + '">' + h(x.preset[1]) + "</button>" : "");
    }
    return rowShell(key, id, label, ctl, mine, hidden, x.note, key, key, kind === "bool", compatHtml(key) + rowMedia(key, v));
  }

  var openGroups = {};

  function groupHtml(id, title, body, open, count) {
    var isOpen = Object.prototype.hasOwnProperty.call(openGroups, id) ? openGroups[id] : open;
    return '<details class="fold cb-fold cb-group" data-group="' + h(id) + '"' + (isOpen ? " open" : "") + '><summary id="grp-' + h(B.domId(id)) + '"><span class="cb-fold__label">' + h(title) +
      '</span><span class="cb-fold__n">' + h(count || "") + '</span><span class="qa__mark" aria-hidden="true"></span></summary><div class="cb-fold__body">' + body + "</div></details>";
  }

  function groupsHtml(groups) {
    return groups.map(function (g) {
      var rows = g[1].map(rowHtml).join("");
      if (!rows) return "";
      if (g[0] === "Field of view") rows = fovHtml() + rows;
      var mine = g[1].filter(function (r) {
        return r[2] === "color" ? ["_r", "_g", "_b"].some(function (s) { return has(r[0] + s); }) : has(r[0]);
      }).length;
      return groupHtml(g[0], g[0], rows, !!g[2], mine ? mine + " changed" : "");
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
      return C.html.check(o[1], { id: "launch-" + o[0], checked: !!l[o[0]], attrs: { "data-launch": o[0] } }, ' <code>' + h(o[2]) + "</code>");
    }).join("");
    var num = function (name, label, ph) {
      return '<div class="cb-field cb-field--short"><label class="cb-label" for="launch-' + name + '">' + h(label) + '</label><input type="number" class="ctl-num ctl-num--wide" id="launch-' + name +
        '" data-launch="' + name + '" min="1" max="10000" step="1" placeholder="' + ph + '" value="' + h(l[name] || "") + '"></div>';
    };
    var line = B.launchText();
    var count = Object.keys(l).length;
    return groupHtml("launch", "Launch options",
      '<div class="cb-checks">' + checks + "</div>" +
      '<div class="cb-launch">' +
      '<div class="cb-field cb-field--seg"><span class="cb-label" id="launch-api-l">Renderer</span>' +
      C.html.seg([["", "Game default"], ["dx11", "DirectX 11"], ["vulkan", "Vulkan"]], { name: "launch-api", value: l.api || "", labelledby: "launch-api-l", attrs: { "data-launch": "api" } }) + "</div>" +
      '<div class="cb-field"><label class="cb-label" for="launch-mode">Window</label>' +
      C.html.select([["", "Game default"], ["fullscreen", "Fullscreen"], ["windowed", "Windowed"], ["borderless", "Borderless"]], { id: "launch-mode", value: l.mode || "", attrs: { "data-launch": "mode" } }) + "</div>" +
      num("w", "Width", "1920") + num("h", "Height", "1080") + num("refresh", "Refresh rate", "144") +
      "</div>" +
      (line ? '<pre class="cb-pre"><code>' + h(line) + "</code></pre>" : ""),
      false, count ? count + " set" : "");
  }

  var HUD_MODS = null;
  var allMods = false;

  // HUD layout changes are mods (Panorama files in a VPK), not settings: the most downloaded ones on
  // GameBanana, as text and links. Install with Sigil opens the mod in Sigil's Install dialog.
  function hudModsHtml() {
    if (!HUD_MODS || !HUD_MODS.length) return "";
    var list = allMods ? HUD_MODS : HUD_MODS.slice(0, 6);
    return groupHtml("mods", "HUD mods on GameBanana",
      '<p class="cb-note">Moving HUD parts takes a mod.</p>' +
      '<p class="cb-compat">Two HUD mods that change the same file clash: the lower pak number wins.</p>' +
      '<ul class="cb-mods">' + list.map(function (m) {
        var id = String(Number(m.id));
        return '<li class="cb-mod"><span class="cb-mod__name">' + h(m.name) + '</span><span class="cb-mod__meta">' + h(m.author) +
          (m.category && m.category !== "HUD" ? ", " + h(m.category) : "") + "</span>" +
          '<span class="cb-mod__acts"><a class="linkbtn" href="sigil://install/mod/' + id + '">Install with Sigil</a>' +
          '<a class="linkbtn" href="https://gamebanana.com/mods/' + id + '" rel="noopener">GameBanana</a></span></li>';
      }).join("") + "</ul>" +
      (HUD_MODS.length > list.length ? '<p><button type="button" class="cb-btn" id="mods-all" data-mods-all>Show all ' + HUD_MODS.length + "</button></p>" : ""),
      false, String(HUD_MODS.length));
  }

  function render(mount, groups, withLaunch, mods) {
    cfgNow = B.configValues ? B.configValues() : Object.create(null);
    mount.innerHTML = groupsHtml(groups) + (withLaunch ? launchHtml() : "") + (mods ? hudModsHtml() : "");
  }

  function wire(mount, rerender) {
    mount.addEventListener("click", function (e) {
      var summary = e.target.closest("summary");
      var details = summary && summary.parentNode;
      if (details && details.hasAttribute("data-group")) setTimeout(function () { openGroups[details.getAttribute("data-group")] = details.open; }, 0);
    });
    mount.addEventListener("input", function (e) {
      var t = e.target;
      if (t.hasAttribute("data-set") && (t.type === "range" || t.type === "number")) {
        if (t.value === "") return;
        var key = t.getAttribute("data-set");
        B.$$('[data-set="' + key + '"]', mount).forEach(function (el) { if (el !== t) el.value = t.value; });
        C.sync(mount);
        setValue(key, t.value);
        if (/^citadel_camera_(hero|override)_fov$/.test(key)) updateFov(mount);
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
        B.soon(rerender);
        B.changed();
      } else if (t.hasAttribute("data-set-color")) {
        var base = t.getAttribute("data-set-color");
        var c = t.value;
        setValue(base + "_r", String(parseInt(c.slice(1, 3), 16)));
        setValue(base + "_g", String(parseInt(c.slice(3, 5), 16)));
        setValue(base + "_b", String(parseInt(c.slice(5, 7), 16)));
        B.soon(rerender);
        B.changed();
      } else if (t.hasAttribute("data-launch")) {
        var name = t.getAttribute("data-launch");
        var val = t.type === "checkbox" ? t.checked : t.value.trim();
        if (t.type === "number" && val !== "" && !/^\d{1,5}$/.test(val)) val = "";
        if (val === false || val === "") delete B.S.launch[name];
        else B.S.launch[name] = val;
        B.soon(rerender);
        B.changed();
      }
    });
    mount.addEventListener("click", function (e) {
      var undo = e.target.closest("[data-set-undo]");
      if (undo) {
        var key = undo.getAttribute("data-set-undo");
        if (B.fact(key)) delete B.S.set[key];
        else ["_r", "_g", "_b"].forEach(function (s) { delete B.S.set[key + s]; });
        rerender();
        B.changed();
        var back = document.getElementById("set-" + B.domId(key));
        if (back && document.activeElement === document.body) back.focus({ preventScroll: true });
        return;
      }
      var p = e.target.closest("[data-set-preset]");
      if (p) {
        setValue(p.getAttribute("data-set-preset"), p.getAttribute("data-value"));
        rerender();
        B.changed();
        return;
      }
      if (e.target.closest("[data-mods-all]")) { allMods = true; rerender(); }
    });
  }

  function tab(groups, withLaunch, mods) {
    var wired = false;
    return {
      render: function (mount) {
        var again = function () { B.redraw(function () { render(mount, groups, withLaunch, mods); }); };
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

  B.register("settings", tab(SETTINGS, true, false));
  B.register("hud", tab(HUD, false, true));
})();
