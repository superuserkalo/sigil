// The HP bar builder's file formats for sigilmods.app/deadlock-hp-bar: the player's choices as
// Panorama CSS, the compiled stylesheet (.vcss_c), the overhead bar's layout (.vxml_c) that loads
// it, and the VPK. No page code and no network: hpbar.js runs it in the browser,
// site/test/hpbar.test.mjs in Node, and the test reads the VPK back with Sigil's Rust reader.
// The VPK, KV3 and resource writers are hitsound-core.js's (SigilHitsound).
// How the files are made and kept current: docs/runbooks/hp-bar-builder.md.
(function (root) {
  "use strict";

  var F = root.SigilHitsound || (typeof require === "function" ? require("./hitsound-core.js") : null);
  if (!F) throw new Error("hpbar-core.js needs hitsound-core.js");
  var Int = F.Int, UInt = F.UInt;

  // ---------------------------------------------------------------- the files the mod holds

  // The overhead bar's layout is the game's own path, so the mod replaces it. The stylesheet is
  // a new file the layout includes after the game's own, so only what the player changes is in it.
  var LAYOUT_PATH = "panorama/layout/unit_status_overlay_v2.vxml_c";
  var STYLE_PATH = "panorama/styles/sigil_hpbar.vcss_c";
  var GAME_STYLE = "panorama/styles/unit_status_v2.vcss";
  var OUR_STYLE = "panorama/styles/sigil_hpbar.vcss";
  // GameTracking-Deadlock build 6871 (2026-11-26): the layout's panel tree the game's code fills.
  var LAYOUT_BUILD = 6871;

  // ---------------------------------------------------------------- choices

  // The game's own look (unit_status_v2.css and citadel_base_styles.css). A value equal to the
  // stock one writes nothing, so the game keeps its own rule for it.
  var STOCK = {
    enemy: { health: "#fd4949", damage: "#ffe55b", missing: "#000000", frame: "#10130d", ticks: "#500202" },
    ally: { health: "#ffefd7", damage: "#cc340a", missing: "#000000", frame: "#042517", ticks: "#042517" },
    width: 79, height: 18, shape: "slant", fill: "shaded", ticks: true, flash: true,
    number: "game", place: "right", size: 18
  };

  var RANGE = { width: [50, 160], height: [8, 36], size: [12, 30] };
  var SIDES = ["enemy", "ally"];
  var PARTS = ["health", "damage", "missing", "frame", "ticks"];

  var PRESETS = [
    { id: "stock", name: "Stock", set: {} },
    { id: "contrast", name: "High contrast", set: {
      enemy: { health: "#ff1f1f", damage: "#ffffff", missing: "#000000", frame: "#000000", ticks: "#000000" },
      ally: { health: "#2bff6a", damage: "#ffffff", missing: "#000000", frame: "#000000", ticks: "#000000" },
      height: 22, fill: "flat", number: "always", place: "above", size: 20 } },
    { id: "colourblind", name: "Colour-blind", set: {
      enemy: { health: "#ff9f1c", damage: "#ffffff", missing: "#101010", frame: "#000000", ticks: "#3d2400" },
      ally: { health: "#2d8cff", damage: "#ffffff", missing: "#101010", frame: "#000000", ticks: "#0b2a52" },
      fill: "flat" } },
    { id: "slim", name: "Slim", set: {
      enemy: { health: "#ff4d4d", damage: "#ffd166", missing: "#141414", frame: "#141414", ticks: "#141414" },
      ally: { health: "#e8e8e8", damage: "#ff8a3d", missing: "#141414", frame: "#141414", ticks: "#141414" },
      width: 96, height: 10, shape: "square", fill: "flat", ticks: false, number: "always", place: "above", size: 15 } }
  ];

  function hex(v, fallback) {
    v = String(v == null ? "" : v).trim().toLowerCase();
    if (/^([0-9a-f]{3}){1,2}$/.test(v)) v = "#" + v;
    if (/^#[0-9a-f]{3}$/.test(v)) v = "#" + v[1] + v[1] + v[2] + v[2] + v[3] + v[3];
    return /^#[0-9a-f]{6}$/.test(v) ? v : fallback;
  }

  function num(v, range, fallback) {
    v = Math.round(Number(v));
    return isFinite(v) ? Math.max(range[0], Math.min(range[1], v)) : fallback;
  }

  function oneOf(v, list, fallback) { return list.indexOf(v) === -1 ? fallback : v; }

  // Any object of choices to a complete, checked one. Missing values are stock.
  function normalize(s) {
    s = s || {};
    var out = {};
    SIDES.forEach(function (side) {
      var given = s[side] || {};
      out[side] = {};
      PARTS.forEach(function (part) { out[side][part] = hex(given[part], STOCK[side][part]); });
    });
    out.width = num(s.width, RANGE.width, STOCK.width);
    out.height = num(s.height, RANGE.height, STOCK.height);
    out.size = num(s.size, RANGE.size, STOCK.size);
    out.shape = oneOf(s.shape, ["slant", "square"], STOCK.shape);
    out.fill = oneOf(s.fill, ["shaded", "flat"], STOCK.fill);
    out.ticks = s.ticks == null ? STOCK.ticks : !!s.ticks;
    out.flash = s.flash == null ? STOCK.flash : !!s.flash;
    out.number = oneOf(s.number, ["game", "always", "off"], STOCK.number);
    out.place = oneOf(s.place, ["right", "center", "left", "above"], STOCK.place);
    return out;
  }

  // A preset's full choices: stock with the preset's own on top.
  function preset(id) {
    var p = PRESETS.filter(function (x) { return x.id === id; })[0];
    if (!p) return null;
    var s = JSON.parse(JSON.stringify(STOCK));
    Object.keys(p.set).forEach(function (k) {
      if (k === "enemy" || k === "ally") Object.keys(p.set[k]).forEach(function (part) { s[k][part] = p.set[k][part]; });
      else s[k] = p.set[k];
    });
    return normalize(s);
  }

  // The preset the choices are exactly, or null.
  function presetOf(s) {
    var a = JSON.stringify(normalize(s));
    for (var i = 0; i < PRESETS.length; i++) if (JSON.stringify(preset(PRESETS[i].id)) === a) return PRESETS[i].id;
    return null;
  }

  // ---------------------------------------------------------------- the stylesheet

  function border(h) { return Math.max(1, Math.min(3, Math.round(h / 6))); }

  // Where the game draws the health number against the bar, in game pixels from the bar's left
  // end, from unit_status_v2.css: #UnitStatus is 100 px wide (wider with a wider bar), the bar is
  // centred in it with a 13 px left margin, and the label (4 px padding, margin-top 1 px) is
  // right aligned 10 px from the panel's right edge unless a position moves it. `anchor` says
  // which edge of the text `x` is; `top` is the top of the text box.
  function numberAt(s) {
    s = normalize(s);
    var w = s.width, panel = Math.max(100, w + 21), bar = (panel - w - 13) / 2 + 13;
    if (s.place === "left") return { anchor: "left", x: 17 + 4 - bar, top: 5 };
    if (s.place === "center") return { anchor: "center", x: (panel - 13) / 2 + 13 - bar, top: 5 };
    if (s.place === "above") return { anchor: "center", x: (panel - 13) / 2 + 13 - bar, top: -(s.size + 4) };
    return { anchor: "right", x: panel - 10 - 4 - bar, top: 5 };
  }

  // Rules for heroes only (.player). Every selector names the bar's own panel ids, so it outranks
  // the game's rule for the same part, which names one id.
  function rules(s) {
    s = normalize(s);
    var out = [];
    var add = function (sel, decls) { if (decls.length) out.push([sel, decls]); };
    var px = function (n) { return (Math.round(n * 10) / 10) + "px"; };
    var SIDE_CLASS = { enemy: ".enemy", ally: ".friend" };

    // The frame round the fill: 3 px at the stock height, thinner on a thin bar. The slanted
    // mask cuts the left end, so the stock bar sits 6 px in on the left and 4 px on the right.
    var b = border(s.height), square = s.shape === "square";
    if (s.width !== STOCK.width || s.height !== STOCK.height || square) {
      var w = s.width, h = s.height, left = square ? b : 6, right = square ? b : 4;
      add(".player #UnitStatus", [["width", px(Math.max(100, w + 21))], ["height", px(Math.max(40, h + 22))]]);
      add(".player #UnitHealthbarsContainer #UnitHealthbar", [["width", px(w)], ["height", px(h)]]);
      add(".player #UnitHealthbar #UnitHealthbarInner", [["width", px(w - left - right)], ["height", px(h - 2 * b)],
        ["margin-left", px(left)], ["margin-top", px(square ? b : b + 0.5)]]);
      add(".player #UnitHealthbar #UnitHealthbarLines", square
        ? [["width", px(w - 2 * b)], ["height", px(h - 2 * b)], ["margin-left", px(b)], ["margin-top", px(b)]]
        : [["width", px(w - 5)], ["height", px(h)]]);
      add(".player #UnitHealthbar #UnitHealthbarLines .line_large.line_small,.player #UnitHealthbar #UnitHealthbarLines .line_small.line_small",
        [["height", px(Math.max(2, Math.round((h - 2 * b) * 0.67)))]]);
    }
    if (square) {
      add(".player #UnitHealthbarsContainer #UnitHealthbar,.player #UnitHealthbar #UnitHealthbarInner,.player #UnitHealthbar #UnitHealthbarLines",
        [["opacity-mask", "none"]]);
    }
    if (!s.ticks) add(".player #UnitHealthbar #UnitHealthbarLines", [["visibility", "collapse"]]);

    SIDES.forEach(function (side) {
      var c = s[side], st = STOCK[side], p = ".player" + SIDE_CLASS[side];
      if (c.frame !== st.frame) add(p + " #UnitHealthbarsContainer #UnitHealthbar", [["background-color", c.frame]]);
      if (c.missing !== st.missing) add(p + " #UnitHealthbar #UnitHealthbarInner", [["background-color", c.missing]]);
      [["health", "#unit_healthbar_lagging"], ["damage", "#unit_healthbar_delta"]].forEach(function (pair) {
        var part = pair[0], sel = p + " #UnitHealthbarInner " + pair[1];
        if (s.fill === "flat") add(sel, [["background-image", "none"], ["background-color", c[part]], ["wash-color", "#ffffff"]]);
        else if (c[part] !== st[part]) add(sel, [["wash-color", c[part]]]);
      });
      if (s.ticks && c.ticks !== st.ticks) {
        add(p + " #UnitHealthbar #UnitHealthbarLines .line_large," + p + " #UnitHealthbar #UnitHealthbarLines .line_small",
          [["background-color", c.ticks], ["wash-color", "#ffffff"], ["opacity", "1"]]);
      }
    });

    var label = ".player #InfoHealthContainer #UnitHealthbarValue";
    if (s.number === "off") add(label, [["visibility", "collapse"]]);
    else {
      var d = [];
      if (s.number === "always") d.push(["visibility", "visible"], ["opacity", "1"]);
      if (s.size !== STOCK.size) d.push(["font-size", px(s.size)]);
      // The bar sits 13 px right of the panel's centre line (.player .UnitHealthbarContainer), so
      // the number's margins carry the same 13 px to centre on the bar or start inside its left end.
      if (s.place === "center") d.push(["horizontal-align", "center"], ["margin-left", "13px"], ["margin-right", "0px"]);
      else if (s.place === "left") d.push(["horizontal-align", "left"], ["margin-left", "17px"], ["margin-right", "0px"]);
      else if (s.place === "above") d.push(["horizontal-align", "center"], ["margin-left", "13px"], ["margin-right", "0px"], ["margin-top", px(-(s.size + 8))]);
      add(label, d);
    }

    if (!s.flash) {
      add(".player.health_critical #UnitHealthbarInner #unit_healthbar_lagging", [["animation-name", "none"]]);
      add(".player.enemy.health_critical #UnitStatus #UnitHealthbarsContainer", [["animation-name", "none"], ["pre-transform-scale2d", "1"]]);
    }
    return out;
  }

  // The stylesheet as its source (one declaration a line, as the game's are laid out), the text
  // the compiled file holds (whitespace dropped, as Valve's compiler writes it) and the source
  // map between them: [index in the text, source line, source column] at every selector,
  // property, value and semicolon, the same points the game's own maps mark.
  function stylesheet(list) {
    var src = ["/* Sigil HP bar: sigilmods.app/deadlock-hp-bar */", ""];
    var text = "", map = [];
    list.forEach(function (rule) {
      var head = src.length + 1;
      map.push([text.length, head, 1]);
      text += rule[0] + "{";
      src.push(rule[0], "{");
      rule[1].forEach(function (d) {
        var line = src.length + 1;
        map.push([text.length, line, 2]);
        map.push([text.length + d[0].length + 1, line, d[0].length + 3]);
        map.push([text.length + d[0].length + 2, line, d[0].length + 4]);
        text += d[0] + ": " + d[1];
        map.push([text.length, line, 2]);
        text += ";";
        src.push("\t" + d[0] + ": " + d[1] + ";");
      });
      map.push([text.length, head, 1]);
      text += "}";
      src.push("}", "");
    });
    return { source: src.join("\n"), text: text, map: map };
  }

  function css(s) { return stylesheet(rules(s)); }

  // ---------------------------------------------------------------- the layout

  // The panel tree of the game's unit_status_overlay_v2.xml: [tag, attributes, children]. The
  // game's code finds these panels by id; the one change is the second stylesheet.
  function P(tag, attrs, kids) { return [tag, attrs || [], kids || []]; }
  function id(v) { return ["id", v]; }
  function cls(v) { return ["class", v]; }
  var NO_HIT = ["hittest", "false"];
  function amount(v) { return P("Panel", [id(v), cls("HealthAmount")]); }

  var SNIPPETS = [
    ["StatusPanelSnippet", P("Panel", [cls("status_panel")], [
      P("Label", [id("status"), ["text", "{s:status}"]]),
      P("Label", [id("stacks"), ["text", "{i:stacks}"]]),
      P("Panel", [id("status_duration_bg")], [P("Panel", [id("status_duration")])])
    ])],
    ["StatusEffect", P("Panel", [cls("statusEffect")], [
      P("Panel", [cls("immuneImage")]),
      P("Label", [id("stacks"), ["text", "{i:stacks}"]]),
      P("Panel", [cls("statusEffectContainer")], [
        P("Panel", [id("StatusEffectsBorder")]),
        P("Panel", [id("StatusEffectCooldownOverlay")]),
        P("Panel", [id("StatusEffectInner")]),
        P("Panel", [cls("statusEffectImage")])
      ])
    ])],
    ["StaminaPip", P("Panel", [cls("StaminaPip")], [P("Panel", [cls("StaminaPipIcon")])])]
  ];

  var WINDOW = P("Panel", [cls("WindowRoot"), NO_HIT], [
    P("Label", [id("name"), ["text", "{s:name}"]]),
    P("Panel", [id("NeutralBounty")], [
      P("Panel", [id("TierContainer")], [P("Panel", [cls("difficulty_icon")])]),
      P("Panel", [id("BountyContainer")], [P("Panel", [cls("icon_souls")]), P("Label", [["text", "{i:neutral_bounty}"]])])
    ]),
    P("CitadelStatusEffect", [id("StatusEffects")]),
    P("Panel", [id("TargetableIndicator")]),
    P("Panel", [id("UnitStatus"), NO_HIT], [
      P("Panel", [id("InfoHealthContainer")], [
        P("Panel", [id("UnitHealthbarsContainer")], [
          P("Panel", [id("UnitHealthbar"), cls("UnitHealthbarContainer")], [
            P("Panel", [id("UnitHealthbarInner")], [
              amount("unit_healthbar_lagging"), amount("unit_healthbar_deferred"), amount("unit_healthbar_healing"),
              amount("unit_healthbar_bullet_shield"), amount("unit_healthbar_ratking_armor"), amount("unit_healthbar_delta")
            ]),
            P("Panel", [id("UnitHealthbarLines")])
          ]),
          P("Panel", [id("UnitShieldbar"), cls("UnitHealthbarContainer")], [
            P("Panel", [id("UnitHealthbarInner")], [amount("unit_healthbar_bullet_shield")])
          ])
        ]),
        P("Panel", [cls("unit_info_panel")], [P("Panel", [id("unit_info_bg")], [P("Image", [id("unit_ult_ready_icon")])])]),
        P("Label", [id("UnitHealthbarValue"), ["text", "{d:health}"]]),
        P("Label", [id("UnitShieldbarValue"), ["text", "{d:health}"]])
      ])
    ]),
    P("Panel", [id("KillStreakIndicator")], [P("Panel", [cls("KSImage")])]),
    P("Panel", [id("StaminaContainer")]),
    P("Panel", [id("RejuvenatorActive")]),
    P("Panel", [id("CriticalIndicator")], [P("Label", [["text", "#Citadel_Hud_Critical"]])]),
    P("Panel", [id("AssassinateIndicator")], [
      P("Label", [cls("AssassinateLabel"), ["text", "#Citadel_Hud_Assassinate"]]),
      P("Label", [cls("LowHealthTargetLabel"), ["text", "#Citadel_Hud_LowHealth"]])
    ]),
    P("Panel", [id("UnkillableIndicator")], [P("Label", [["text", "#Citadel_Hud_Unkillable"]])])
  ]);

  function xmlAttr(v) {
    return String(v).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
  }

  // A compiled layout node: one sub-node is `child`, more are `vecChildren`, then the source
  // line and the column of the tag name (1 based), as the game's compiled layouts have them.
  function node(type, name, kids, at) {
    var n = { eType: type };
    if (name != null && name !== "") n.name = name;
    if (kids.length === 1) n.child = kids[0];
    else if (kids.length > 1) n.vecChildren = kids;
    if (at) n.sourceLineColumn = [Int(at[0]), Int(at[1])];
    return n;
  }
  function attrNode(a) { return node("PANEL_ATTRIBUTE", a[0], [node("PANEL_ATTRIBUTE_VALUE", a[1], [])]); }

  // The layout source (tabs, as Valve's files) and its compiled tree, built together so every
  // node's line and column point into that source.
  function layout() {
    var lines = [];
    function open(depth, text) { lines.push(new Array(depth + 1).join("\t") + text); return [lines.length, depth + 2]; }
    function panel(p, depth) {
      var tag = p[0], attrs = p[1], kids = p[2];
      var head = "<" + tag + attrs.map(function (a) { return " " + a[0] + '="' + xmlAttr(a[1]) + '"'; }).join("");
      var at = open(depth, head + (kids.length ? ">" : " />"));
      var subs = kids.map(function (k) { return panel(k, depth + 1); });
      if (kids.length) open(depth, "</" + tag + ">");
      return node("PANEL", tag, attrs.map(attrNode).concat(subs), at);
    }
    function include(depth, path) {
      var at = open(depth, '<include src="s2r://' + path + '" />');
      return node("INCLUDE", null, [node("REFERENCE_COMPILED", path, [])], at);
    }
    open(0, "<root>");
    var stylesAt = open(1, "<styles>");
    var styles = node("STYLES", null, [include(2, GAME_STYLE), include(2, OUR_STYLE)], stylesAt);
    open(1, "</styles>");
    var snippetsAt = open(1, "<snippets>");
    var snippets = SNIPPETS.map(function (s) {
      var at = open(2, '<snippet name="' + s[0] + '">');
      var body = panel(s[1], 3);
      open(2, "</snippet>");
      return node("SNIPPET", s[0], [body], at);
    });
    open(1, "</snippets>");
    var snippetsNode = node("SNIPPETS", null, snippets, snippetsAt);
    var windowNode = panel(WINDOW, 1);
    open(0, "</root>");
    var rootNode = { eType: "ROOT", vecChildren: [styles, snippetsNode, windowNode], sourceLineColumn: [] };
    return { source: lines.join("\r\n") + "\r\n", tree: { m_AST: { m_pRoot: rootNode } } };
  }

  // ---------------------------------------------------------------- compiled files

  // The "generic" KV3 format GUID, as the game's compiled Panorama files stamp every block.
  var GENERIC = new Uint8Array([0x7c, 0x16, 0x12, 0x74, 0xe9, 0x06, 0x98, 0x46, 0xaf, 0xf2, 0xe6, 0x3e, 0xb5, 0x90, 0x37, 0xe7]);

  function utf8(s) { return new TextEncoder().encode(s); }

  // A number Valve's KV3 writer stores: zero as the integer zero, anything else unsigned.
  function crcValue(n) { return n ? UInt(n) : Int(0); }

  // Resource edit info as Valve's Panorama compiler writes it: the compiled file (optional, not
  // there) and its source, the compiler versions, nothing else.
  function editInfo(inputs, specials) {
    return {
      m_InputDependencies: inputs.map(function (d) {
        return { m_RelativeFilename: d[0], m_SearchPath: "citadel", m_nFileCRC: crcValue(d[1]),
                 m_bOptional: !d[1], m_bFileExists: !!d[1], m_bIsGameFile: false };
      }),
      m_AdditionalInputDependencies: [],
      m_ArgumentDependencies: [{
        m_ParameterName: "___OverrideInputData___", m_ParameterType: "BinaryBlobArg",
        m_nFingerprint: Int(0), m_nFingerprintDefault: Int(0)
      }],
      m_SpecialDependencies: specials.map(function (x) {
        return { m_String: x[0], m_CompilerIdentifier: "CompilePanorama", m_nFingerprint: crcValue(x[1]), m_nUserData: Int(0) };
      }),
      m_SpecialInputDependencies: [],
      m_AdditionalRelatedFiles: [],
      m_ChildResourceList: [],
      m_WeakReferenceList: [],
      m_SearchableUserData: { IsChildResource: Int(0) },
      m_SubassetReferences: null,
      m_SubassetDefinitions: null
    };
  }

  // A Panorama DATA block: the CRC32, no image entries, then the text.
  function panoramaData(crc, body) {
    var out = new Uint8Array(6 + body.length);
    new DataView(out.buffer).setUint32(0, crc >>> 0, true);
    out.set(body, 6);
    return out;
  }

  // The compiled stylesheet: RED2, DATA (the text), SrMa (the source map). Resource version 3.
  function vcss(sheet) {
    var text = utf8(sheet.text), source = utf8(sheet.source);
    var red2 = F.kv3(editInfo([["panorama/styles/sigil_hpbar.css", F.crc32(source)], ["panorama/styles/sigil_hpbar.vcss", 0]],
      [["Panorama Preprocessor Presence/Version", 0], ["Panorama Style Compiler Version", 9]]), GENERIC);
    var srma = F.kv3({ DBITSLC: sheet.map.map(function (m) { return [Int(m[0]), Int(m[1]), Int(m[2])]; }) }, GENERIC);
    return F.resource([["RED2", red2], ["DATA", panoramaData(F.crc32(text), text)], ["SrMa", srma]], new Uint8Array(0), 3);
  }

  // The compiled layout: RED2, DATA (the source's CRC32, no text), LaCo (the tree). Version 3.
  function vxml(lay) {
    var crc = F.crc32(utf8(lay.source));
    var red2 = F.kv3(editInfo([["panorama/layout/unit_status_overlay_v2.vxml", 0], ["panorama/layout/unit_status_overlay_v2.xml", crc]],
      [["Panorama Layout Compiler Version", 14], ["Panorama Preprocessor Presence/Version", 0]]), GENERIC);
    return F.resource([["RED2", red2], ["DATA", panoramaData(crc, new Uint8Array(0))], ["LaCo", F.kv3(lay.tree, GENERIC)]], new Uint8Array(0), 3);
  }

  // ---------------------------------------------------------------- the mod

  // Returns the VPK bytes, the game paths it holds and the stylesheet source.
  function buildMod(s) {
    var sheet = css(s);
    var entries = [{ path: LAYOUT_PATH, data: vxml(layout()) }, { path: STYLE_PATH, data: vcss(sheet) }];
    return { bytes: F.writeVpk(entries), paths: entries.map(function (e) { return e.path; }), css: sheet.source };
  }

  var api = {
    STOCK: STOCK, RANGE: RANGE, SIDES: SIDES, PARTS: PARTS, PRESETS: PRESETS,
    LAYOUT_PATH: LAYOUT_PATH, STYLE_PATH: STYLE_PATH, LAYOUT_BUILD: LAYOUT_BUILD,
    normalize: normalize, preset: preset, presetOf: presetOf, hex: hex,
    border: border, numberAt: numberAt, rules: rules, stylesheet: stylesheet, css: css, layout: layout, vcss: vcss, vxml: vxml,
    buildMod: buildMod, fileName: F.fileName
  };
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  else root.SigilHpBar = api;
})(typeof window !== "undefined" ? window : this);
