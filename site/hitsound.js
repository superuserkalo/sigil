// The hitsound builder page (sigilmods.app/deadlock-hitsound). Reads the player's sound files with
// the browser's own decoder (Web Audio at 44.1 kHz), cleans them up with hitsound-core.js, plays
// the exact samples the mod will hold, and saves the VPK. Nothing leaves the page.
(function () {
  "use strict";

  var H = window.SigilHitsound;
  var root = document.querySelector("[data-hs]");
  if (!H || !root) return;

  var MAX_BYTES = 50 * 1024 * 1024; // the file the player drops
  var MAX_SECONDS = 15;             // longer sounds are cut here
  var clips = {};                   // slot id -> { name, raw: [Float32Array], rate, pcm, channels, url, error }
  var player = new Audio();
  var playing = null;
  var decoder = null;

  var sum = root.querySelector('[data-mount="sum"]');
  var get = root.querySelector("[data-get]");
  var slotPick = root.querySelector('[data-opt="slot"]');
  var gain = root.querySelector('[data-opt="gain"]');
  var gainOut = root.querySelector('[data-out="gain"]');

  root.classList.add("is-live");
  if (window.SigilControls) window.SigilControls.watch(root);

  function esc(s) {
    return String(s).replace(/[&<>"']/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c];
    });
  }

  function options() {
    var on = function (name) { var el = root.querySelector('[data-opt="' + name + '"]'); return !!(el && el.checked); };
    return {
      trim: on("trim"),
      normalize: on("normalize"),
      mono: !on("stereo"),
      gainDb: Number(gain.value) || 0,
      cutMs: Number(root.querySelector('[data-opt="cut"]').value) || MAX_SECONDS * 1000
    };
  }

  function slotOf(id) { return H.SLOTS.filter(function (s) { return s.id === id; })[0]; }

  // ---------------------------------------------------------------- reading a file

  function decode(bytes) {
    var Ctx = window.OfflineAudioContext || window.webkitOfflineAudioContext;
    if (!Ctx) return Promise.reject(new Error("This browser cannot read audio files."));
    // A 44.1 kHz context decodes straight to 44.1 kHz.
    if (!decoder) decoder = new Ctx(1, 1, H.RATE);
    return new Promise(function (resolve, reject) {
      var p = decoder.decodeAudioData(bytes, resolve, reject);
      if (p && p.then) p.then(resolve, reject);
    });
  }

  function load(id, file) {
    if (!file) return;
    stop();
    if (file.size > MAX_BYTES) { fail(id, file.name, "That file is over 50 MB. Use a short clip."); return; }
    clips[id] = { name: file.name, busy: true };
    render(id);
    file.arrayBuffer().then(decode).then(function (buffer) {
      if (!clips[id] || clips[id].name !== file.name) return;
      var raw = [];
      for (var c = 0; c < buffer.numberOfChannels; c++) raw.push(new Float32Array(buffer.getChannelData(c)));
      clips[id] = { name: file.name, raw: raw, rate: buffer.sampleRate };
      prepare(id);
      render(id);
      update();
    }).catch(function () {
      fail(id, file.name, "This file could not be read. Try a WAV or MP3.");
    });
  }

  function fail(id, name, message) {
    clips[id] = { name: name, error: message };
    render(id);
    update();
  }

  function prepare(id) {
    var c = clips[id];
    if (!c || !c.raw) return;
    var o = options();
    var out = H.prepare(c.raw, c.rate, { trim: o.trim, normalize: o.normalize, mono: o.mono, gainDb: o.gainDb, cutMs: Math.min(o.cutMs, MAX_SECONDS * 1000) });
    c.channels = out.channels.length;
    c.frames = out.channels[0].length;
    c.pcm = H.pcm16(out.channels);
    c.peaks = peaks(out.channels, 160);
    c.cut = (c.raw[0].length / c.rate) > MAX_SECONDS && o.cutMs >= MAX_SECONDS * 1000;
    if (c.url) URL.revokeObjectURL(c.url);
    c.url = URL.createObjectURL(new Blob([H.wav(c.pcm, H.RATE, c.channels)], { type: "audio/wav" }));
  }

  function peaks(channels, n) {
    var len = channels[0].length, out = [];
    for (var i = 0; i < n; i++) {
      var a = Math.floor(i * len / n), b = Math.max(a + 1, Math.floor((i + 1) * len / n)), m = 0;
      for (var k = 0; k < channels.length; k++) for (var j = a; j < b && j < len; j++) m = Math.max(m, Math.abs(channels[k][j]));
      out.push(m);
    }
    return out;
  }

  // ---------------------------------------------------------------- drawing a slot

  function render(id) {
    var mount = root.querySelector('[data-mount="' + id + '"]');
    var drop = mount.querySelector(".hs-drop");
    var old = mount.querySelector(".hs-clip, .hs-slot__err");
    if (old) old.remove();
    var c = clips[id];
    drop.hidden = !!(c && !c.error);
    if (!c) return;
    if (c.error) {
      var err = document.createElement("p");
      err.className = "hs-slot__err";
      err.setAttribute("role", "alert");
      err.textContent = c.name + ": " + c.error;
      mount.appendChild(err);
      return;
    }
    var name = slotOf(id).name;
    var box = document.createElement("div");
    box.className = "hs-clip";
    var secs = c.frames ? (c.frames / H.RATE) : 0;
    var info = c.busy ? "Reading" :
      secs.toFixed(secs < 1 ? 2 : 1) + " s, " + (c.channels === 2 ? "stereo" : "mono") +
      (c.cut ? ", cut at " + MAX_SECONDS + " s" : "") + (secs > 1.5 && id !== "kill" ? ". Long for a hit sound" : "");
    box.innerHTML =
      '<button type="button" class="hs-play" data-play="' + id + '" aria-label="Play ' + esc(name) + '"' + (c.busy ? " disabled" : "") + '>' +
      '<span class="hs-play__icon" aria-hidden="true"></span></button>' +
      '<div class="hs-clip__body"><canvas class="hs-wave" aria-hidden="true"></canvas>' +
      '<p class="hs-clip__meta"><span class="hs-clip__name">' + esc(c.name) + '</span><span class="hs-clip__info">' + esc(info) + '</span></p></div>' +
      '<div class="hs-clip__act"><button type="button" class="linkbtn" data-replace="' + id + '">Replace</button>' +
      '<button type="button" class="linkbtn" data-remove="' + id + '">Remove</button></div>';
    mount.appendChild(box);
    if (c.peaks) draw(box.querySelector("canvas"), c.peaks);
  }

  function draw(canvas, values) {
    var ratio = window.devicePixelRatio || 1;
    var w = canvas.clientWidth || 240, h = canvas.clientHeight || 32;
    canvas.width = Math.round(w * ratio);
    canvas.height = Math.round(h * ratio);
    var g = canvas.getContext("2d");
    if (!g) return;
    g.scale(ratio, ratio);
    g.fillStyle = getComputedStyle(canvas).color;
    var bars = Math.max(8, Math.floor(w / 3));
    for (var i = 0; i < bars; i++) {
      var v = values[Math.floor(i * values.length / bars)] || 0;
      var bh = Math.max(1, Math.round(v * (h - 2)));
      g.fillRect(i * 3, Math.round((h - bh) / 2), 2, bh);
    }
  }

  // ---------------------------------------------------------------- playing

  function stop() {
    player.pause();
    if (playing) {
      var btn = root.querySelector('[data-play="' + playing + '"]');
      if (btn) { btn.classList.remove("is-playing"); btn.setAttribute("aria-label", "Play " + slotOf(playing).name); }
    }
    playing = null;
  }

  function play(id) {
    var was = playing;
    stop();
    if (was === id || !clips[id] || !clips[id].url) return;
    player.src = clips[id].url;
    player.currentTime = 0;
    var p = player.play();
    if (p && p.catch) p.catch(function () {});
    playing = id;
    var btn = root.querySelector('[data-play="' + id + '"]');
    if (btn) { btn.classList.add("is-playing"); btn.setAttribute("aria-label", "Stop " + slotOf(id).name); }
  }
  player.addEventListener("ended", stop);

  // ---------------------------------------------------------------- the mod

  function ready() {
    return H.SLOTS.filter(function (s) { return clips[s.id] && clips[s.id].pcm; });
  }

  function update() {
    var n = Number(slotPick.value) || 90;
    var file = H.fileName(n);
    var list = ready();
    get.textContent = "Download " + file;
    get.disabled = !list.length;
    if (!list.length) { sum.textContent = "Add a sound to start."; return; }
    var bytes = 0, files = 0;
    list.forEach(function (s) { bytes += clips[s.id].pcm.length * 2; files += s.files.length; });
    sum.textContent = list.map(function (s) { return s.name; }).join(", ") + ". " + files +
      (files === 1 ? " game file, " : " game files, ") + kb(bytes) + ".";
  }

  function kb(bytes) { return bytes < 1024 * 1024 ? Math.max(1, Math.round(bytes / 1024)) + " KB" : (bytes / 1048576).toFixed(1) + " MB"; }

  function download() {
    var sounds = {};
    ready().forEach(function (s) { sounds[s.id] = { pcm: clips[s.id].pcm, rate: H.RATE, channels: clips[s.id].channels }; });
    try {
      var mod = H.buildMod(sounds);
      var url = URL.createObjectURL(new Blob([mod.bytes], { type: "application/octet-stream" }));
      var a = document.createElement("a");
      a.href = url;
      a.download = H.fileName(slotPick.value);
      document.body.appendChild(a);
      a.click();
      a.remove();
      setTimeout(function () { URL.revokeObjectURL(url); }, 10000);
    } catch (e) {
      sum.textContent = "The mod could not be made: " + (e && e.message || e);
    }
  }

  // ---------------------------------------------------------------- events

  root.addEventListener("change", function (e) {
    var t = e.target;
    if (t.matches("[data-file]")) { load(t.getAttribute("data-file"), t.files && t.files[0]); t.value = ""; return; }
    if (t.matches('[data-opt="slot"]')) { update(); return; }
    if (t.matches("[data-opt]")) refresh();
  });
  gain.addEventListener("input", function () {
    var v = Number(gain.value);
    gainOut.textContent = (v > 0 ? "+" : "") + v + " dB";
  });

  var timer = 0;
  function refresh() {
    clearTimeout(timer);
    timer = setTimeout(function () {
      stop();
      Object.keys(clips).forEach(function (id) { if (clips[id].raw) { prepare(id); render(id); } });
      update();
    }, 60);
  }

  root.addEventListener("click", function (e) {
    var t = e.target.closest("button");
    if (!t) return;
    if (t.hasAttribute("data-play")) play(t.getAttribute("data-play"));
    else if (t.hasAttribute("data-replace")) root.querySelector('[data-file="' + t.getAttribute("data-replace") + '"]').click();
    else if (t.hasAttribute("data-remove")) {
      var id = t.getAttribute("data-remove");
      stop();
      if (clips[id] && clips[id].url) URL.revokeObjectURL(clips[id].url);
      delete clips[id];
      render(id);
      update();
      var input = root.querySelector('[data-file="' + id + '"]');
      if (input) input.focus();
    } else if (t.hasAttribute("data-get")) download();
  });

  // A file can be dropped anywhere on its row, also over a loaded sound to replace it.
  Array.prototype.forEach.call(root.querySelectorAll(".hs-slot"), function (row) {
    var id = row.getAttribute("data-slot");
    var depth = 0;
    row.addEventListener("dragenter", function (e) { e.preventDefault(); depth++; row.classList.add("is-over"); });
    row.addEventListener("dragover", function (e) { e.preventDefault(); if (e.dataTransfer) e.dataTransfer.dropEffect = "copy"; });
    row.addEventListener("dragleave", function () { if (--depth <= 0) { depth = 0; row.classList.remove("is-over"); } });
    row.addEventListener("drop", function (e) {
      e.preventDefault();
      depth = 0;
      row.classList.remove("is-over");
      var f = e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0];
      if (f) load(id, f);
    });
  });

  var resizeTimer = 0;
  window.addEventListener("resize", function () {
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(function () { Object.keys(clips).forEach(function (id) { if (clips[id].peaks) render(id); }); }, 120);
  });

  update();
})();
