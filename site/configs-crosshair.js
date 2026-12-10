// Crosshair model for sigilmods.app/deadlock-config: a port of Sigil's `deadlock_core::crosshair`
// (the convar set, the ranges, the autoexec block and the HUD geometry the editor draws), so the
// preview and the commands match the app. site/test/configs-crosshair.test.cjs checks the geometry
// and the command text against Rust's output. Browser (window.SigilCrosshair) and Node.
(function (root) {
  "use strict";

  var BEGIN = "// dah:crosshair begin";
  var END = "// dah:crosshair end";

  // [field, convar suffix, kind, min, max]
  var FIELDS = [
    ["pipGap", "pip_gap", "int", 0, 64],
    ["pipGapStatic", "pip_gap_static", "bool"],
    ["pipHeight", "pip_height", "int", 0, 64],
    ["pipWidth", "pip_width", "int", 0, 64],
    ["pipOpacity", "pip_opacity", "opacity", 0, 1],
    ["pipOutlineBorder", "pip_outline_border", "int", 0, 16],
    ["pipOutlineGap", "pip_outline_gap", "int", 0, 16],
    ["pipOutlineOpacity", "pip_outline_opacity", "opacity", 0, 1],
    ["dotSize", "dot_size", "int", 0, 64],
    ["dotOpacity", "dot_opacity", "opacity", 0, 1],
    ["dotOutlineBorder", "dot_outline_border", "int", 0, 16],
    ["dotOutlineGap", "dot_outline_gap", "int", 0, 16],
    ["dotOutlineOpacity", "dot_outline_opacity", "opacity", 0, 1],
    ["colorR", "color_r", "int", 0, 255],
    ["colorG", "color_g", "int", 0, 255],
    ["colorB", "color_b", "int", 0, 255],
    ["outlineColorR", "outline_color_r", "int", 0, 255],
    ["outlineColorG", "outline_color_g", "int", 0, 255],
    ["outlineColorB", "outline_color_b", "int", 0, 255],
    ["disableHeroSpecificCrosshairs", "disable_hero_specific_crosshairs", "bool"]
  ];

  var DEFAULTS = {
    pipGap: 5, pipGapStatic: true, pipHeight: 10, pipWidth: 2, pipOpacity: 1, pipOutlineBorder: 1,
    pipOutlineGap: 0, pipOutlineOpacity: 1, dotOpacity: 0, dotSize: 8, dotOutlineBorder: 2,
    dotOutlineGap: 0, dotOutlineOpacity: 0, colorR: 0, colorG: 255, colorB: 0, outlineColorR: 0,
    outlineColorG: 0, outlineColorB: 0, disableHeroSpecificCrosshairs: false
  };

  var GAME_DEFAULTS = {
    pipGap: 4, pipGapStatic: false, pipHeight: 16, pipWidth: 2, pipOpacity: 0.5, pipOutlineBorder: 1,
    pipOutlineGap: 1, pipOutlineOpacity: 0.7, dotOpacity: 0.7, dotSize: 4, dotOutlineBorder: 2,
    dotOutlineGap: 2, dotOutlineOpacity: 0.7, colorR: 255, colorG: 255, colorB: 255, outlineColorR: 0,
    outlineColorG: 0, outlineColorB: 0, disableHeroSpecificCrosshairs: false
  };

  // crosshair::builtin_presets, in the same order.
  function presets() {
    var base = function (over) { return Object.assign({}, DEFAULTS, over); };
    var white = { colorR: 255, colorG: 255, colorB: 255 };
    return [
      { id: "default", name: "Default", settings: base({}) },
      { id: "game", name: "Game default", settings: Object.assign({}, GAME_DEFAULTS) },
      { id: "dot", name: "Dot", settings: base(Object.assign({ pipOpacity: 0, pipOutlineOpacity: 0, dotSize: 4, dotOpacity: 1, dotOutlineBorder: 1, dotOutlineGap: 0, dotOutlineOpacity: 1 }, white)) },
      { id: "small-cross", name: "Small cross", settings: base(Object.assign({ pipGap: 2, pipHeight: 6, pipWidth: 2 }, white)) },
      { id: "cross-dot", name: "Cross and dot", settings: base({ pipGap: 4, pipHeight: 8, dotSize: 2, dotOpacity: 1, dotOutlineBorder: 1, dotOutlineOpacity: 1, colorR: 0, colorG: 255, colorB: 255 }) },
      { id: "wide", name: "Wide gap", settings: base({ pipGap: 14, pipHeight: 10, colorR: 255, colorG: 190, colorB: 0 }) },
      { id: "thin", name: "Thin", settings: base({ pipGap: 4, pipHeight: 12, pipWidth: 1, pipOutlineBorder: 0, pipOutlineOpacity: 0, colorR: 255, colorG: 60, colorB: 220 }) },
      { id: "bold", name: "Bold", settings: base({ pipGap: 6, pipHeight: 12, pipWidth: 4, colorR: 255, colorG: 60, colorB: 60 }) }
    ];
  }

  // The Rust struct and the community library both use camelCase; snake_case is taken too.
  function normalize(input) {
    var out = {};
    FIELDS.forEach(function (f) {
      var camel = f[0], snake = f[1];
      var v = input && (input[camel] !== undefined ? input[camel] : input[snake]);
      out[camel] = v === undefined ? DEFAULTS[camel] : v;
      if (f[2] === "bool") out[camel] = out[camel] === true || out[camel] === "true" || out[camel] === 1;
      else out[camel] = Number(out[camel]);
    });
    return out;
  }

  function clamp(c) {
    var out = {};
    FIELDS.forEach(function (f) {
      var v = c[f[0]];
      if (f[2] === "bool") { out[f[0]] = !!v; return; }
      if (!isFinite(v)) v = DEFAULTS[f[0]];
      v = Math.min(f[4], Math.max(f[3], v));
      out[f[0]] = f[2] === "int" ? Math.round(v) : Math.round(v * 100) / 100;
    });
    return out;
  }

  function opacity(v) { return Number(v).toFixed(2); }

  function commands(c) {
    return FIELDS.map(function (f) {
      var v = c[f[0]];
      var text = f[2] === "bool" ? (v ? "true" : "false") : f[2] === "opacity" ? opacity(v) : String(Math.round(v));
      return "citadel_crosshair_" + f[1] + " " + text;
    });
  }

  // Rust's f32 `round`: half away from zero.
  function roundAway(x) {
    return x < 0 ? -Math.round(-x) : Math.round(x);
  }

  // Crosshair::layout, in f32 like the original: 1080p layout units scaled once to pixels.
  function layout(c, scaleIn) {
    var f = Math.fround;
    var scale = f(scaleIn);
    var pipWidth = f(Math.max(0, c.pipWidth));
    var pipHeight = f(Math.max(0, c.pipHeight));
    var gap = f(Math.max(0, c.pipGap));
    var outlineGap = f(Math.max(0, c.pipOutlineGap));
    var outlineBorder = f(Math.max(0, c.pipOutlineBorder));
    var dot = f(Math.max(0, c.dotSize));
    var dotGap = f(Math.max(0, c.dotOutlineGap));
    var dotBorder = f(Math.max(0, c.dotOutlineBorder));
    var distance = f(4 + gap);
    var dev = function (v) { return roundAway(f(v * scale)); };
    var edge = function (centre, size) { return roundAway(f(f(centre * scale) - f(size / 2))); };
    var specs = pipWidth > 0 && pipHeight > 0
      ? [[0, -distance, pipWidth, pipHeight], [0, distance, pipWidth, pipHeight],
         [-distance, 0, pipHeight, pipWidth], [distance, 0, pipHeight, pipWidth]]
      : [[0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]];
    var rect = function (cx, cy, w, h, grow) {
      var width = dev(f(w + grow));
      var height = dev(f(h + grow));
      return { x: edge(cx, width), y: edge(cy, height), w: width, h: height };
    };
    var pipGrow = f(outlineGap + f(2 * outlineBorder));
    var dotGrow = f(dotGap + f(2 * dotBorder));
    var reachPips = f(f(f(distance + f(pipHeight / 2)) + f(outlineGap / 2)) + outlineBorder);
    var reachDot = f(f(f(dot + dotGap) / 2) + dotBorder);
    return {
      pips: specs.map(function (s) { return rect(s[0], s[1], s[2], s[3], 0); }),
      pipOutlines: specs.map(function (s) { return rect(s[0], s[1], s[2], s[3], pipGrow); }),
      pipOutlineBorder: dev(outlineBorder),
      dot: rect(0, 0, dot, dot, 0),
      dotOutline: rect(0, 0, dot, dot, dotGrow),
      dotOutlineBorder: dev(dotBorder),
      reach: f(Math.max(reachPips, reachDot) + 4)
    };
  }

  // apply_to_autoexec: the managed block, appended or replaced, every other line kept.
  function applyToAutoexec(existing, c) {
    var block = BEGIN + "\n" + commands(c).join("\n") + "\n" + END;
    var begin = existing.indexOf(BEGIN);
    var before = existing, after = "";
    if (begin !== -1) {
      var rel = existing.slice(begin).indexOf(END);
      if (rel === -1) throw new Error("autoexec.cfg has " + BEGIN + " without " + END + ". Fix the block by hand; nothing was merged.");
      before = existing.slice(0, begin);
      after = existing.slice(begin + rel + END.length);
    }
    var out = "";
    var head = before.replace(/[\r\n]+$/, "");
    if (head) out += head + "\n";
    out += block + "\n";
    var tail = after.replace(/^[\r\n]+/, "");
    if (tail) out += tail + "\n";
    return out;
  }

  var api = {
    FIELDS: FIELDS,
    DEFAULTS: DEFAULTS,
    GAME_DEFAULTS: GAME_DEFAULTS,
    presets: presets,
    BEGIN: BEGIN,
    END: END,
    normalize: normalize,
    clamp: clamp,
    commands: commands,
    consoleLine: function (c) { return commands(c).join("; "); },
    layout: layout,
    applyToAutoexec: applyToAutoexec
  };
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  else root.SigilCrosshair = api;
})(typeof window !== "undefined" ? window : this);
