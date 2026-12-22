// The HP bar builder page (sigilmods.app/deadlock-hp-bar). Draws the controls with the config
// builder's parts (configs-ui.js), a live preview of the overhead bars, and saves the mod
// hpbar-core.js writes. Nothing leaves the page.
(function () {
  "use strict";

  var C = window.SigilHpBar, U = window.SigilUI;
  var root = document.querySelector("[data-hp]");
  if (!C || !U || !root) return;
  var h = U.esc;

  var S = C.preset("stock");
  var side = "enemy";
  var slot = 40;
  var sliders = {};

  var mount = {
    controls: root.querySelector('[data-mount="controls"]'),
    preview: root.querySelector('[data-mount="preview"]'),
    get: root.querySelector('[data-mount="get"]')
  };

  var PART_NAMES = { health: "Health", damage: "Damage", missing: "Missing health", frame: "Frame", ticks: "Tick lines" };
  var BRIGHT = ["#ffffff", "#ff3c3c", "#ff9f1c", "#ffe600", "#2bff6a", "#00e5ff", "#2d8cff", "#ff3cdc"];
  var DARK = ["#000000", "#141414", "#2a2a2a", "#10130d", "#2f0404", "#042517", "#0b2a52", "#3d2400"];
  var SIDE_NAMES = [["enemy", "Enemy"], ["ally", "Ally"]];
  // The preview hero's health, and tick lines: a long one every 1000, a short one between.
  var MAX_HP = 2400;
  var LEVELS = [[1, 0], [0.6, 0.14], [0.15, 0.1]]; // health left, damage just taken

  // ---------------------------------------------------------------- controls

  function palette(part) {
    var stock = C.STOCK[side][part];
    var base = part === "missing" || part === "frame" || part === "ticks" ? DARK : BRIGHT;
    return [stock].concat(base.filter(function (c) { return c !== stock; })).slice(0, 8);
  }

  function colourRow(part) {
    var v = S[side][part];
    return '<div class="rowx rowx--wide rowx--plain hp-col" data-part="' + part + '"><span class="rowx__txt"><span class="rowx__name">' + h(PART_NAMES[part]) + "</span></span>" +
      '<div class="swatches" role="radiogroup" aria-label="' + h(PART_NAMES[part]) + '">' + palette(part).map(function (c) {
        return '<button class="swatch" type="button" role="radio" aria-checked="' + (c === v) + '" aria-label="' + c + '" style="background:' + c + '" data-swatch="' + part + '" data-v="' + c + '"></button>';
      }).join("") + "</div>" +
      '<input class="fld fld--mono swatch-hex" value="' + h(v) + '" maxlength="7" spellcheck="false" autocomplete="off" aria-label="' + h(PART_NAMES[part]) + ', hex" data-hex="' + part + '"></div>';
  }

  function segRow(label, key, choices, wide) {
    return '<div class="rowx rowx--opt rowx--plain' + (wide ? " rowx--wide" : "") + '"><span class="rowx__txt"><span class="rowx__name">' + h(label) + "</span></span>" +
      U.seg(choices, { cls: "sg--sm", label: label, value: S[key], attrs: ' data-seg="' + key + '"' }) + "</div>";
  }

  function sliderRow(label, key, unit) {
    return '<div class="rowx rowx--wide rowx--sl rowx--plain"><span class="rowx__txt"><span class="rowx__name">' + h(label) + "</span></span>" +
      '<div data-sl="' + key + '"></div><span class="rowx__val" data-val="' + key + '">' + S[key] + "<small>" + unit + "</small></span></div>";
  }

  function switchRow(label, key) {
    return '<div class="rowx" data-on="' + (S[key] ? 1 : 0) + '"><button class="rowx__hit" type="button" role="switch" aria-checked="' + !!S[key] + '" data-switch="' + key + '">' +
      '<span class="rowx__txt"><span class="rowx__name">' + h(label) + '</span></span><span class="sw" aria-hidden="true"></span></button></div>';
  }

  function controlsHtml() {
    return '<section class="grp"><h2 class="grp__t">Preset</h2>' +
      U.seg(C.PRESETS.map(function (p) { return [p.id, p.name]; }), { cls: "hp-presets", label: "Preset", value: C.presetOf(S) || "", attrs: " data-preset" }) + "</section>" +
      '<section class="grp"><div class="hp-grp__head"><h2 class="grp__t" id="hp-colours">Colours</h2>' +
      U.seg(SIDE_NAMES, { cls: "sg--sm hp-side", label: "Bar", value: side, attrs: " data-side" }) + "</div>" +
      '<div class="rows" data-colours>' + C.PARTS.map(colourRow).join("") + "</div></section>" +
      '<section class="grp"><h2 class="grp__t">Bar</h2><div class="rows">' +
      sliderRow("Width", "width", "px") + sliderRow("Height", "height", "px") +
      segRow("Shape", "shape", [["slant", "Slanted"], ["square", "Square"]]) +
      segRow("Fill", "fill", [["shaded", "Shaded"], ["flat", "Flat"]]) +
      switchRow("Tick lines", "ticks") + switchRow("Low health flash", "flash") + "</div></section>" +
      '<section class="grp"><h2 class="grp__t">Health number</h2><div class="rows">' +
      segRow("Show", "number", [["game", "Game setting"], ["always", "Always"], ["off", "Off"]], true) +
      segRow("Position", "place", [["right", "Right"], ["center", "Centre"], ["left", "Left"], ["above", "Above"]], true) +
      sliderRow("Size", "size", "px") + "</div></section>";
  }

  function makeSliders() {
    sliders = {};
    U.$$("[data-sl]", mount.controls).forEach(function (el) {
      var key = el.getAttribute("data-sl"), r = C.RANGE[key];
      sliders[key] = new U.Slider(el, {
        min: r[0], max: r[1], step: 1, value: S[key], label: { width: "Width", height: "Height", size: "Number size" }[key],
        ends: [r[0] + " px", r[1] + " px"], marks: [{ v: C.STOCK[key], label: "Stock" }],
        onInput: function (v) { set(key, v); }
      });
    });
  }

  // After a change from outside a control (a preset, the side): every control shows S.
  function syncControls() {
    U.check(U.$("[data-preset]", mount.controls), C.presetOf(S) || "");
    U.check(U.$("[data-side]", mount.controls), side);
    U.$$("[data-seg]", mount.controls).forEach(function (g) { U.check(g, S[g.getAttribute("data-seg")]); });
    U.$$("[data-switch]", mount.controls).forEach(function (b) {
      var on = !!S[b.getAttribute("data-switch")];
      b.setAttribute("aria-checked", String(on));
      b.parentNode.setAttribute("data-on", on ? 1 : 0);
    });
    Object.keys(sliders).forEach(function (k) { sliders[k].set(S[k], false); showVal(k); });
    var colours = U.$("[data-colours]", mount.controls);
    colours.innerHTML = C.PARTS.map(colourRow).join("");
    U.placeAll(mount.controls);
  }

  function showVal(key) {
    var out = U.$('[data-val="' + key + '"]', mount.controls);
    if (out) out.innerHTML = S[key] + "<small>px</small>";
  }

  function set(key, v) {
    S[key] = v;
    S = C.normalize(S);
    if (key in sliders) showVal(key);
    U.check(U.$("[data-preset]", mount.controls), C.presetOf(S) || "");
    U.place(U.$("[data-preset]", mount.controls));
    changed();
  }

  function setColour(part, v) {
    S[side][part] = v;
    S = C.normalize(S);
    var row = U.$('[data-part="' + part + '"]', mount.controls);
    U.$$("[data-swatch]", row).forEach(function (b) { b.setAttribute("aria-checked", String(b.getAttribute("data-v") === v)); });
    var field = U.$("[data-hex]", row);
    if (field !== document.activeElement) field.value = v;
    U.check(U.$("[data-preset]", mount.controls), C.presetOf(S) || "");
    U.place(U.$("[data-preset]", mount.controls));
    changed();
  }

  function pickSide(v) {
    if (v === side) return;
    side = v;
    syncControls();
    drawPreview();
  }

  function wireControls() {
    mount.controls.addEventListener("click", function (e) {
      var b = e.target.closest("button");
      if (!b || !mount.controls.contains(b)) return;
      var group = b.parentNode;
      if (b.hasAttribute("data-swatch")) { setColour(b.getAttribute("data-swatch"), b.getAttribute("data-v")); return; }
      if (b.hasAttribute("data-switch")) { set(b.getAttribute("data-switch"), !S[b.getAttribute("data-switch")]); syncControls(); return; }
      if (!group || b.getAttribute("role") !== "radio") return;
      var v = b.getAttribute("data-v");
      if (group.hasAttribute("data-preset")) { S = C.preset(v); syncControls(); changed(); return; }
      if (group.hasAttribute("data-side")) { pickSide(v); return; }
      if (group.hasAttribute("data-seg")) { U.check(group, v); U.place(group); set(group.getAttribute("data-seg"), v); }
    });
    mount.controls.addEventListener("input", function (e) {
      var t = e.target;
      if (!t.hasAttribute("data-hex")) return;
      var v = C.hex(t.value, null);
      t.toggleAttribute("aria-invalid", !v);
      if (v) setColour(t.getAttribute("data-hex"), v);
    });
    mount.controls.addEventListener("change", function (e) {
      var t = e.target;
      if (t.hasAttribute("data-hex")) { t.value = S[side][t.getAttribute("data-hex")]; t.removeAttribute("aria-invalid"); }
    });
  }

  // ---------------------------------------------------------------- the preview

  // Game pixels to screen pixels: large enough to read, small enough that the widest bar fits.
  function scale() {
    var w = mount.preview.clientWidth || 600;
    var cols = w < 560 ? 1 : 2;
    var room = (w - 24 - (cols - 1) * 12) / cols - 24 - 36;
    return Math.max(1, Math.min(3, room / 120, room / (S.width + 8)));
  }

  function barHtml(sd, level, k) {
    var c = S[sd], hp = level[0], dmg = level[1];
    var b = C.border(S.height), square = S.shape === "square";
    var left = square ? b : 6, right = square ? b : 4;
    var ticks = "";
    if (S.ticks) {
      for (var v = 500; v < MAX_HP; v += 500) {
        ticks += '<i class="' + (v % 1000 ? "hpb__t" : "hpb__t hpb__t--l") + '" style="left:' + (v / MAX_HP * 100).toFixed(3) + '%"></i>';
      }
    }
    // With the game setting the number shows on a bar you are hitting: the 60% one here.
    var shown = S.number === "always" || (S.number === "game" && hp === 0.6);
    var at = C.numberAt(S);
    var style = "--k:" + k.toFixed(3) + ";--w:" + S.width + ";--h:" + S.height + ";--b:" + b + ";--l:" + left + ";--r:" + right +
      ";--fs:" + S.size + ";--hp:" + (hp * 100) + "%;--dmg:" + (dmg * 100) + "%" +
      ";--c-health:" + c.health + ";--c-damage:" + c.damage + ";--c-missing:" + c.missing + ";--c-frame:" + c.frame + ";--c-ticks:" + c.ticks +
      // The game draws its own tick colour see-through; a colour of yours is drawn solid.
      ";--t-op:" + (c.ticks === C.STOCK[sd].ticks ? (sd === "enemy" ? 0.6 : 0.8) : 1);
    return '<div class="hpb" data-side="' + sd + '" data-shape="' + S.shape + '" data-fill="' + S.fill + '" data-place="' + S.place + '"' +
      (hp < 0.25 && S.flash ? ' data-crit="1"' : "") + ' style="' + style + '">' +
      '<div class="hpb__frame"><div class="hpb__inner"><span class="hpb__dmg"></span><span class="hpb__fill"></span></div>' +
      '<div class="hpb__ticks">' + ticks + "</div></div>" +
      (shown ? '<span class="hpb__num" data-anchor="' + at.anchor + '" style="--nx:' + at.x + ";--ny:" + at.top + '">' + Math.round(MAX_HP * hp) + "</span>" : "") + "</div>";
  }

  function drawPreview() {
    var k = scale();
    var one = (mount.preview.clientWidth || 600) < 560;
    mount.preview.innerHTML = '<div class="hp-stage hatch' + (one ? " hp-stage--one" : "") + '">' + SIDE_NAMES.map(function (sn) {
      return '<button class="hp-stage__side" type="button" aria-pressed="' + (sn[0] === side) + '" data-stage-side="' + sn[0] + '">' +
        '<span class="hp-stage__t">' + sn[1] + "</span>" +
        LEVELS.map(function (lv) {
          return '<span class="hp-stage__row"><span class="hp-stage__pct">' + Math.round(lv[0] * 100) + "%</span>" + barHtml(sn[0], lv, k) + "</span>";
        }).join("") + "</button>";
    }).join("") + "</div>";
  }

  mount.preview.addEventListener("click", function (e) {
    var b = e.target.closest("[data-stage-side]");
    if (b) pickSide(b.getAttribute("data-stage-side"));
  });

  // ---------------------------------------------------------------- download

  var getEls = {};

  function getHtml() {
    return '<div class="hp-get__head"><h2 class="hp-get__t">Your mod</h2>' +
      '<button class="i" type="button" aria-expanded="false" aria-controls="hp-credits" data-credits>i</button></div>' +
      '<div class="pop" id="hp-credits" role="dialog" aria-label="Credits" tabindex="-1">' +
      '<p class="pop__t">Credits</p>' +
      '<p class="pop__p">Panel layout from <a href="https://github.com/SteamDatabase/GameTracking-Deadlock" target="_blank" rel="noopener">GameTracking-Deadlock</a>. ' +
      'Compiled file layout after <a href="https://github.com/ValveResourceFormat/ValveResourceFormat" target="_blank" rel="noopener">ValveResourceFormat</a> (MIT). ' +
      'Idea from deadlockconfig.com\'s HP Bar Builder.</p></div>' +
      '<div class="hp-slot"><span class="hp-slot__l" id="hp-slot-l">Load order</span><div class="hp-slot__step">' +
      '<button class="blk blk--sm" type="button" aria-label="Lower" data-step="-1">−</button>' +
      '<input class="fld fld--mono hp-slot__in" inputmode="numeric" maxlength="2" aria-labelledby="hp-slot-l" value="' + slot + '" data-slot>' +
      '<button class="blk blk--sm" type="button" aria-label="Higher" data-step="1">+</button></div></div>' +
      '<button class="dlk" type="button" data-get><span class="dlk__bar"></span><span class="dlk__t" data-get-t></span></button>' +
      '<p class="cb-note hp-get__line">Put it in <code>game/citadel/addons</code>.</p>' +
      '<p class="hp-get__meta" data-meta></p>';
  }

  function changed() {
    drawPreview();
    var mod = C.buildMod(S);
    getEls.meta.textContent = mod.paths.length + " files · " + (mod.bytes.length / 1024).toFixed(1) + " KB";
  }

  function setSlot(n) {
    slot = Math.max(1, Math.min(99, Math.round(Number(n)) || slot));
    getEls.slot.value = slot;
    getEls.t.textContent = "Download " + C.fileName(slot);
  }

  function download() {
    var btn = getEls.btn;
    var mod = C.buildMod(S);
    var url = URL.createObjectURL(new Blob([mod.bytes], { type: "application/octet-stream" }));
    var a = document.createElement("a");
    a.href = url;
    a.download = C.fileName(slot);
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(function () { URL.revokeObjectURL(url); }, 4000);
    btn.setAttribute("data-s", "busy");
    setTimeout(function () { btn.setAttribute("data-s", "done"); }, 420);
    setTimeout(function () { btn.removeAttribute("data-s"); }, 2400);
  }

  function placePop(btn, pop) {
    var r = btn.getBoundingClientRect();
    var w = pop.offsetWidth;
    var left = Math.max(12, Math.min(r.right - w, document.documentElement.clientWidth - w - 12));
    pop.style.left = (left + window.scrollX) + "px";
    pop.style.top = (r.bottom + 8 + window.scrollY) + "px";
  }

  function wireGet() {
    mount.get.innerHTML = getHtml();
    getEls = { btn: U.$("[data-get]", mount.get), t: U.$("[data-get-t]", mount.get), slot: U.$("[data-slot]", mount.get),
               meta: U.$("[data-meta]", mount.get), info: U.$("[data-credits]", mount.get), pop: U.$("#hp-credits", mount.get) };
    document.body.appendChild(getEls.pop);
    setSlot(slot);
    mount.get.addEventListener("click", function (e) {
      var b = e.target.closest("button");
      if (!b) return;
      if (b.hasAttribute("data-get")) download();
      else if (b.hasAttribute("data-step")) setSlot(slot + Number(b.getAttribute("data-step")));
      else if (b.hasAttribute("data-credits")) {
        var open = b.getAttribute("aria-expanded") !== "true";
        b.setAttribute("aria-expanded", String(open));
        getEls.pop.classList.toggle("is-open", open);
        if (open) placePop(b, getEls.pop);
      }
    });
    getEls.slot.addEventListener("change", function () { setSlot(getEls.slot.value); });
    getEls.slot.addEventListener("keydown", function (e) {
      if (e.key === "ArrowUp" || e.key === "ArrowDown") { e.preventDefault(); setSlot(slot + (e.key === "ArrowUp" ? 1 : -1)); }
    });
    document.addEventListener("click", function (e) {
      if (!getEls.pop.classList.contains("is-open") || e.target.closest("[data-credits]") || getEls.pop.contains(e.target)) return;
      getEls.info.setAttribute("aria-expanded", "false");
      getEls.pop.classList.remove("is-open");
    });
    window.addEventListener("scroll", function () {
      if (!getEls.pop.classList.contains("is-open")) return;
      getEls.info.setAttribute("aria-expanded", "false");
      getEls.pop.classList.remove("is-open");
    }, { passive: true });
    document.addEventListener("keydown", function (e) {
      if (e.key !== "Escape" || !getEls.pop.classList.contains("is-open")) return;
      getEls.info.setAttribute("aria-expanded", "false");
      getEls.pop.classList.remove("is-open");
      getEls.info.focus();
    });
  }

  // ---------------------------------------------------------------- start

  mount.controls.innerHTML = controlsHtml();
  makeSliders();
  wireControls();
  wireGet();
  U.placeAll(mount.controls);
  changed();
  root.classList.add("is-live", "is-ready");
  var lastW = 0;
  window.addEventListener("resize", function () {
    var w = mount.preview.clientWidth;
    if (w === lastW) return;
    lastW = w;
    drawPreview();
    U.placeAll(mount.controls);
  });
})();
