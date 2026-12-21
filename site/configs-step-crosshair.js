// The Crosshair step of sigilmods.app/deadlock-config: start from one of Sigil's crosshairs or a
// community one, then change any value. The preview draws it with Sigil's own geometry
// (configs-crosshair.js layout) at one crosshair pixel per screen pixel, over the in-game capture
// once the owner has put it in site/img/config/. The values go into autoexec.cfg.
(function () {
  "use strict";

  var B = window.SigilBuilder, U = window.SigilUI, X = window.SigilCrosshair;
  if (!B || !U || !X) return;
  var h = U.esc;

  var ROWS = [
    ["Lines", [["pipGap", "Gap"], ["pipHeight", "Length"], ["pipWidth", "Thickness"], ["pipOpacity", "Opacity"], ["pipGapStatic", "Fixed gap"]]],
    ["Dot", [["dotSize", "Size"], ["dotOpacity", "Opacity"]]],
    ["Outline", [["pipOutlineBorder", "Line outline"], ["pipOutlineGap", "Line outline gap"], ["pipOutlineOpacity", "Line outline opacity"],
      ["dotOutlineBorder", "Dot outline"], ["dotOutlineGap", "Dot outline gap"], ["dotOutlineOpacity", "Dot outline opacity"]]],
    ["Heroes", [["disableHeroSpecificCrosshairs", "Same crosshair on every hero"]]]
  ];
  // Slider ends where the game's own range is far wider than anyone uses.
  var SHOWN = { pipGap: 30, pipHeight: 40, pipWidth: 12, dotSize: 16, pipOutlineBorder: 6, pipOutlineGap: 6, dotOutlineBorder: 6, dotOutlineGap: 6 };
  var COLOURS = ["#ffffff", "#ff3c3c", "#ffbe00", "#ffff00", "#00ff00", "#00ffff", "#3c8cff", "#ff3cdc"];
  var OUTLINES = ["#000000", "#ffffff"];

  var mountEl = null;
  var scale = 1, zoom = 3;
  var from = null;   // the crosshair picked last: its values are marked on the sliders

  function field(name) { return X.FIELDS.filter(function (f) { return f[0] === name; })[0]; }
  function hex(r, g, b) { return "#" + [r, g, b].map(function (v) { var s = Math.round(v).toString(16); return s.length === 1 ? "0" + s : s; }).join(""); }
  function same(a, b) { return X.FIELDS.every(function (f) { return f[0] === "disableHeroSpecificCrosshairs" || a[f[0]] === b[f[0]]; }); }
  function changedNow() { return X.FIELDS.some(function (f) { return B.S.xh[f[0]] !== X.DEFAULTS[f[0]]; }); }

  function presets() {
    return X.presets().map(function (p) { return { id: "b:" + p.id, name: p.name, c: X.clamp(X.normalize(p.settings)) }; })
      .concat(B.D.crosshairs.map(function (p, i) { return { id: "c:" + i, name: p.name, c: X.clamp(X.normalize(p.config)) }; }));
  }

  function paint(canvas, c, sc, zm, bg) {
    var size = canvas.width, ctx = canvas.getContext("2d");
    var lay = X.layout(c, sc);
    ctx.imageSmoothingEnabled = false;
    ctx.clearRect(0, 0, size, size);
    if (bg) { ctx.fillStyle = bg; ctx.fillRect(0, 0, size, size); }
    ctx.save();
    ctx.translate(Math.floor(size / 2), Math.floor(size / 2));
    ctx.scale(zm, zm);
    var rgb = function (r, g, b, a) { return "rgba(" + r + "," + g + "," + b + "," + a + ")"; };
    var outline = function (r, border, a) {
      if (border <= 0 || a <= 0) return;
      ctx.fillStyle = rgb(c.outlineColorR, c.outlineColorG, c.outlineColorB, a);
      ctx.fillRect(r.x, r.y, r.w, border);
      ctx.fillRect(r.x, r.y + r.h - border, r.w, border);
      ctx.fillRect(r.x, r.y + border, border, r.h - 2 * border);
      ctx.fillRect(r.x + r.w - border, r.y + border, border, r.h - 2 * border);
    };
    if (c.pipWidth > 0 && c.pipHeight > 0) {
      lay.pipOutlines.forEach(function (r) { outline(r, lay.pipOutlineBorder, c.pipOutlineOpacity); });
      ctx.fillStyle = rgb(c.colorR, c.colorG, c.colorB, c.pipOpacity);
      lay.pips.forEach(function (r) { ctx.fillRect(r.x, r.y, r.w, r.h); });
    }
    if (c.dotSize > 0) {
      outline(lay.dotOutline, lay.dotOutlineBorder, c.dotOutlineOpacity);
      ctx.fillStyle = rgb(c.colorR, c.colorG, c.colorB, c.dotOpacity);
      ctx.fillRect(lay.dot.x, lay.dot.y, lay.dot.w, lay.dot.h);
    }
    ctx.restore();
  }
  function drawStage() {
    var canvas = mountEl && mountEl.querySelector("[data-xh-canvas]");
    if (!canvas || !canvas.clientWidth) return;
    var ratio = window.devicePixelRatio || 1;
    canvas.width = canvas.height = Math.round(canvas.clientWidth * ratio);
    paint(canvas, B.S.xh, scale * ratio, zoom, null);
  }

  function colourRow(prop, label, list) {
    var value = hex(B.S.xh[prop + "R"], B.S.xh[prop + "G"], B.S.xh[prop + "B"]);
    return '<div class="rowx rowx--wide rowx--plain"><span class="rowx__txt"><span class="rowx__name">' + h(label) + "</span></span>" +
      '<div class="swatches" role="radiogroup" aria-label="' + h(label) + '">' + list.map(function (c) {
        return '<button class="swatch" type="button" role="radio" aria-checked="' + (c === value) + '" aria-label="' + c + '" style="background:' + c + '" data-xh-colour="' + prop + '" data-v="' + c + '"></button>';
      }).join("") + '<input class="fld fld--mono swatch-hex" value="' + value + '" maxlength="7" spellcheck="false" autocomplete="off" aria-label="' + h(label) + ', hex" data-xh-hex="' + prop + '"></div></div>';
  }
  function control(name, label) {
    var f = field(name), v = B.S.xh[name];
    if (f[2] === "bool") {
      return '<div class="rowx" data-on="' + (v ? 1 : 0) + '"><button class="rowx__hit" type="button" role="switch" aria-checked="' + !!v + '" data-xh-bool="' + name + '"><span class="rowx__txt"><span class="rowx__name">' + h(label) + '</span></span><span class="sw" aria-hidden="true"></span></button></div>';
    }
    var fmt = f[2] === "opacity" ? function (x) { return Math.round(x * 100) + "%"; } : function (x) { return String(x); };
    return '<div class="rowx rowx--wide rowx--sl rowx--plain"><span class="rowx__txt"><span class="rowx__name">' + h(label) + '</span></span><div data-xh-sl="' + name + '"></div><span class="rowx__val" data-val>' + h(fmt(v)) + "</span></div>";
  }

  function render() {
    if (!mountEl) return;
    var all = presets();
    var tile = function (p) {
      return '<button class="sg__b xhr__b" type="button" role="radio" aria-checked="' + same(p.c, B.S.xh) + '" data-v="' + h(p.id) + '"><canvas width="52" height="52" data-mini="' + h(p.id) + '" aria-hidden="true"></canvas><span>' + h(p.name) + "</span></button>";
    };
    var back = B.shot("view-wide");
    mountEl.innerHTML = '<div class="xhr">' +
      '<div class="xhr__view"><div class="xhr__stage' + (back ? "" : " hatch") + '">' + (back ? '<img src="' + h(back) + '" alt="">' : "<span>Capture slot</span>") +
        '<canvas data-xh-canvas role="img" aria-label="Crosshair preview"></canvas></div>' +
        U.seg([["1", "1080p"], ["1.3333333", "1440p"], ["2", "4K"]], { cls: "sg--sm", label: "Screen", value: scale === 1 ? "1" : scale === 2 ? "2" : "1.3333333", attrs: " data-xh-scale" }) +
        U.seg([["1", "1x"], ["2", "2x"], ["3", "3x"], ["4", "4x"]], { cls: "sg--sm", label: "Zoom", value: String(zoom), attrs: " data-xh-zoom" }) +
      "</div>" +
      '<div class="xhr__side">' +
        '<div class="sg sg--grid" role="radiogroup" aria-label="Crosshair" data-xh-presets><span class="sg__knob" aria-hidden="true"></span>' + all.slice(0, 8).map(tile).join("") + "</div>" +
        (all.length > 8 ? '<section class="grp"><h3 class="grp__t">Community</h3><div class="sg sg--grid" role="radiogroup" aria-label="Community crosshairs" data-xh-presets><span class="sg__knob" aria-hidden="true"></span>' + all.slice(8).map(tile).join("") + "</div></section>" : "") +
        '<section class="grp"><h3 class="grp__t">Colour</h3><div class="rows rows--1">' + colourRow("color", "Crosshair", COLOURS) + colourRow("outlineColor", "Outline", OUTLINES) + "</div></section>" +
        ROWS.map(function (g) { return '<section class="grp"><h3 class="grp__t">' + h(g[0]) + '</h3><div class="rows rows--1">' + g[1].map(function (r) { return control(r[0], r[1]); }).join("") + "</div></section>"; }).join("") +
      "</div></div>";
    B.$$("[data-xh-sl]", mountEl).forEach(function (el) {
      var name = el.getAttribute("data-xh-sl"), f = field(name);
      var opacity = f[2] === "opacity";
      var fmt = opacity ? function (x) { return Math.round(x * 100) + "%"; } : function (x) { return String(x); };
      var max = SHOWN[name] != null ? Math.max(SHOWN[name], B.S.xh[name]) : f[4];
      var val = B.$("[data-val]", el.parentNode);
      new U.Slider(el, {
        min: f[3], max: max, step: opacity ? 0.05 : 1, value: B.S.xh[name], fmt: fmt, ends: [fmt(f[3]), fmt(max)], label: B.$(".rowx__name", el.parentNode).textContent,
        marks: from ? [{ v: from[name], label: "Preset" }] : [],
        onInput: function (v) {
          val.textContent = fmt(v);
          set(name, v);
        }
      });
    });
    B.$$("[data-mini]", mountEl).forEach(function (canvas) {
      var p = all.filter(function (x) { return x.id === canvas.getAttribute("data-mini"); })[0];
      if (p) paint(canvas, p.c, 1, 1, null);
    });
    U.placeAll(mountEl);
    drawStage();
    var acts = B.acts("crosshair");
    if (acts && !acts.querySelector("[data-xh-copy]")) acts.insertAdjacentHTML("afterbegin", '<button class="blk" type="button" data-xh-copy>Copy console line</button>');
  }

  function set(name, value) {
    var next = Object.assign({}, B.S.xh);
    next[name] = field(name)[2] === "bool" ? !!value : Number(value);
    B.S.xh = X.clamp(next);
    drawStage();
    B.$$("[data-xh-presets] > .sg__b", mountEl).forEach(function (b) { b.setAttribute("aria-checked", "false"); });
    B.$$("[data-xh-presets]", mountEl).forEach(function (s) { U.place(s); });
    B.changed();
  }

  function wire(el) {
    el.addEventListener("click", function (e) {
      var t = e.target.closest("button");
      if (!t) return;
      if (t.matches("[data-xh-presets] > .sg__b")) {
        var p = presets().filter(function (x) { return x.id === t.getAttribute("data-v"); })[0];
        if (!p) return;
        B.S.xh = X.clamp(Object.assign({}, p.c, { disableHeroSpecificCrosshairs: B.S.xh.disableHeroSpecificCrosshairs }));
        from = p.c;
        render();
        B.changed();
        B.say(p.name + " loaded.");
      } else if (t.hasAttribute("data-xh-bool")) { set(t.getAttribute("data-xh-bool"), !B.S.xh[t.getAttribute("data-xh-bool")]); render(); }
      else if (t.hasAttribute("data-xh-colour")) {
        var prop = t.getAttribute("data-xh-colour"), c = t.getAttribute("data-v");
        var next = Object.assign({}, B.S.xh);
        next[prop + "R"] = parseInt(c.slice(1, 3), 16); next[prop + "G"] = parseInt(c.slice(3, 5), 16); next[prop + "B"] = parseInt(c.slice(5, 7), 16);
        B.S.xh = X.clamp(next);
        render();
        B.changed();
      } else if (t.matches("[data-xh-scale] > .sg__b")) { scale = Number(t.getAttribute("data-v")); U.check(t.parentNode, t.getAttribute("data-v")); U.place(t.parentNode); drawStage(); }
      else if (t.matches("[data-xh-zoom] > .sg__b")) { zoom = Number(t.getAttribute("data-v")); U.check(t.parentNode, t.getAttribute("data-v")); U.place(t.parentNode); drawStage(); }
    });
    el.addEventListener("change", function (e) {
      var prop = e.target.getAttribute("data-xh-hex");
      var v = e.target.value.trim().replace(/^#/, "");
      if (!prop || !/^[0-9a-f]{6}$/i.test(v)) return;
      var next = Object.assign({}, B.S.xh);
      next[prop + "R"] = parseInt(v.slice(0, 2), 16); next[prop + "G"] = parseInt(v.slice(2, 4), 16); next[prop + "B"] = parseInt(v.slice(4, 6), 16);
      B.S.xh = X.clamp(next);
      render();
      B.changed();
    });
  }
  document.addEventListener("click", function (e) {
    var t = e.target.closest && e.target.closest("[data-xh-copy]");
    if (t) B.copy(X.consoleLine(B.S.xh), t);
  });
  window.addEventListener("resize", function () { drawStage(); });

  B.register("crosshair", {
    render: function (mount) {
      if (mountEl !== mount) { mountEl = mount; wire(mount); }
      render();
    },
    count: function () { return changedNow() ? 1 : 0; },
    reset: function () { B.S.xh = X.normalize(X.DEFAULTS); from = null; render(); },
    shown: function () { U.placeAll(mountEl); drawStage(); }
  });
})();
