// The hitsound builder's file formats for sigilmods.app/deadlock-hitsound: the audio clean-up,
// 16-bit PCM, the compiled Source 2 sound (.vsnd_c) and a single-file VPK v2. No page code and
// no network: hitsound.js runs it in the browser, site/test/hitsound.test.mjs in Node, and the
// test reads the VPK back with Sigil's Rust reader and sound decoder.
// Layouts: docs/research/deadlock-hitsounds.md (the sound file) and docs/research/vpk-format.md.
(function (root) {
  "use strict";

  // ---------------------------------------------------------------- the sounds a mod replaces

  // The game picks one file of a set at random, so a slot writes the player's sound over every
  // file of its set. Paths and events: soundevents/damage.vsndevts and gameplay.vsndevts.
  function set(stem, n) {
    var out = [];
    for (var i = 1; i <= n; i++) out.push("sounds/hit_indicators/" + stem + "_0" + i + ".vsnd_c");
    return out;
  }
  var SLOTS = [
    { id: "hit", name: "Hit", event: "Damage.Send", line: "Every hit you land. Also damage over time ticks.",
      files: set("damage_send_default", 6) },
    { id: "headshot", name: "Headshot", event: "Damage.Send.Crit", line: "A headshot you land. Also plays when you take one.",
      files: set("damage_send_crit", 6) },
    { id: "kill", name: "Kill", event: "Damage.Send.Lethal", line: "The hit that kills. Also your last hits on troopers.",
      files: set("damage_send_lethal", 6) },
    { id: "immune", name: "Immune hit", event: "Damage.Send.Invulnerable", line: "A hit on a target that takes no damage.",
      files: ["sounds/hit_indicators/shield/default.vsnd_c"] }
  ];

  var RATE = 44100;

  // ---------------------------------------------------------------- bytes

  function Bytes() { this.parts = []; this.length = 0; }
  Bytes.prototype.u8 = function (v) { this.raw(new Uint8Array([v & 255])); };
  Bytes.prototype.u16 = function (v) { var b = new Uint8Array(2); new DataView(b.buffer).setUint16(0, v, true); this.raw(b); };
  Bytes.prototype.u32 = function (v) { var b = new Uint8Array(4); new DataView(b.buffer).setUint32(0, v >>> 0, true); this.raw(b); };
  Bytes.prototype.i32 = function (v) { var b = new Uint8Array(4); new DataView(b.buffer).setInt32(0, v, true); this.raw(b); };
  Bytes.prototype.str = function (s) { this.raw(utf8(s)); this.u8(0); };
  Bytes.prototype.raw = function (b) { this.parts.push(b); this.length += b.length; };
  Bytes.prototype.pad = function (align) { while (this.length % align) this.u8(0); };
  Bytes.prototype.done = function () {
    var out = new Uint8Array(this.length), o = 0;
    for (var i = 0; i < this.parts.length; i++) { out.set(this.parts[i], o); o += this.parts[i].length; }
    return out;
  };

  function utf8(s) {
    if (typeof TextEncoder !== "undefined") return new TextEncoder().encode(s);
    var out = [];
    for (var i = 0; i < s.length; i++) out.push(s.charCodeAt(i) & 255);
    return new Uint8Array(out);
  }

  var CRC_TABLE = (function () {
    var t = new Uint32Array(256);
    for (var n = 0; n < 256; n++) {
      var c = n;
      for (var k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
      t[n] = c >>> 0;
    }
    return t;
  })();

  function crc32(bytes) {
    var c = 0xffffffff;
    for (var i = 0; i < bytes.length; i++) c = CRC_TABLE[(c ^ bytes[i]) & 255] ^ (c >>> 8);
    return (c ^ 0xffffffff) >>> 0;
  }

  // ---------------------------------------------------------------- VPK v2, one file

  // entries: [{ path: "sounds/x/y.vsnd_c", data: Uint8Array }]. Every file sits in the
  // directory file itself (archive index 0x7fff), so the mod is one pakNN_dir.vpk.
  function writeVpk(entries) {
    var tree = {};
    entries.forEach(function (e) {
      var path = String(e.path).replace(/\\/g, "/").toLowerCase();
      if (!/^[a-z0-9_\/.-]+$/.test(path) || path.indexOf("..") !== -1) throw new Error("Bad VPK path: " + path);
      var slash = path.lastIndexOf("/");
      var dir = slash === -1 ? " " : path.slice(0, slash);
      var file = path.slice(slash + 1);
      var dot = file.lastIndexOf(".");
      var ext = dot === -1 ? " " : file.slice(dot + 1);
      var name = dot === -1 ? file : file.slice(0, dot);
      tree[ext] = tree[ext] || {};
      tree[ext][dir] = tree[ext][dir] || [];
      if (tree[ext][dir].some(function (f) { return f.name === name; })) throw new Error("Duplicate VPK path: " + path);
      tree[ext][dir].push({ name: name, data: e.data });
    });
    var t = new Bytes(), data = new Bytes();
    // Entries given the same bytes (one sound at six paths) share one copy in the data section.
    var stored = [];
    function offsetOf(bytes) {
      for (var i = 0; i < stored.length; i++) if (stored[i][0] === bytes) return stored[i][1];
      var at = data.length;
      data.raw(bytes);
      stored.push([bytes, at]);
      return at;
    }
    Object.keys(tree).sort().forEach(function (ext) {
      t.str(ext);
      Object.keys(tree[ext]).sort().forEach(function (dir) {
        t.str(dir);
        tree[ext][dir].sort(function (a, b) { return a.name < b.name ? -1 : a.name > b.name ? 1 : 0; }).forEach(function (f) {
          t.str(f.name);
          t.u32(crc32(f.data));
          t.u16(0);            // preload bytes
          t.u16(0x7fff);       // in this file
          t.u32(offsetOf(f.data)); // offset in the data section
          t.u32(f.data.length);
          t.u16(0xffff);           // terminator
        });
        t.str("");
      });
      t.str("");
    });
    t.str("");
    var treeBytes = t.done();
    var out = new Bytes();
    out.u32(0x55aa1234);
    out.u32(2);
    out.u32(treeBytes.length);
    out.u32(data.length);
    out.u32(0); // archive MD5 section
    out.u32(0); // other MD5 section
    out.u32(0); // signature section
    out.raw(treeBytes);
    out.raw(data.done());
    return out.done();
  }

  // ---------------------------------------------------------------- KV3, binary v4, uncompressed

  // Numbers need a KV3 type: Int(n), UInt(n) and Double(n) say which. Plain JS numbers are
  // written as doubles. Objects keep their key order.
  function Int(v) { return { kv3: "int", v: v }; }
  function UInt(v) { return { kv3: "uint", v: v }; }
  function Double(v) { return { kv3: "double", v: v }; }

  var T = { NULL: 1, INT64: 3, UINT64: 4, DOUBLE: 5, STRING: 6, ARRAY: 8, OBJECT: 9,
            TRUE: 13, FALSE: 14, INT64_ZERO: 15, INT64_ONE: 16, DOUBLE_ZERO: 17, DOUBLE_ONE: 18 };

  function kv3(value, guid) {
    var strings = [], ids = {}, b4 = [0], b8 = [], types = [];
    function sid(s) {
      if (s === "") return -1;
      if (!(s in ids)) { ids[s] = strings.length; strings.push(s); }
      return ids[s];
    }
    function eight(kind, v) {
      var b = new Uint8Array(8), dv = new DataView(b.buffer);
      if (kind === "double") dv.setFloat64(0, v, true);
      else if (kind === "int") dv.setBigInt64(0, BigInt(v), true);
      else dv.setBigUint64(0, BigInt(v), true);
      b8.push(b);
    }
    function put(v) {
      if (v === null || v === undefined) { types.push(T.NULL); return; }
      if (v === true || v === false) { types.push(v ? T.TRUE : T.FALSE); return; }
      if (typeof v === "string") { types.push(T.STRING); b4.push(sid(v)); return; }
      if (typeof v === "number") v = Double(v);
      if (v.kv3 === "int") {
        if (v.v === 0) types.push(T.INT64_ZERO);
        else if (v.v === 1) types.push(T.INT64_ONE);
        else { types.push(T.INT64); eight("int", v.v); }
        return;
      }
      if (v.kv3 === "uint") { types.push(T.UINT64); eight("uint", v.v); return; }
      if (v.kv3 === "double") {
        if (v.v === 0) types.push(T.DOUBLE_ZERO);
        else if (v.v === 1) types.push(T.DOUBLE_ONE);
        else { types.push(T.DOUBLE); eight("double", v.v); }
        return;
      }
      if (Array.isArray(v)) {
        types.push(T.ARRAY); b4.push(v.length);
        v.forEach(put);
        return;
      }
      var keys = Object.keys(v);
      types.push(T.OBJECT); b4.push(keys.length);
      keys.forEach(function (k) { b4.push(sid(k)); put(v[k]); });
    }
    put(value);
    b4[0] = strings.length;

    // The body: 1-byte lane (empty), 4-byte lane, 8-byte lane at an 8 aligned offset, the
    // strings, the type bytes, then the trailer.
    var body = new Bytes();
    b4.forEach(function (n) { body.i32(n); });
    body.pad(8);
    b8.forEach(function (b) { body.raw(b); });
    var stringsStart = body.length;
    strings.forEach(function (s) { body.str(s); });
    body.raw(new Uint8Array(types));
    var countTypes = body.length - stringsStart;
    body.u32(0xffeedd00);
    var bodyBytes = body.done();

    var out = new Bytes();
    out.u32(0x4b563304);          // "\x04 3VK": binary KV3 version 4
    out.raw(guid);                // format GUID
    out.u32(0);                   // compression: none
    out.u16(0);                   // dictionary id
    out.u16(0);                   // frame size
    out.u32(0);                   // 1-byte values
    out.u32(b4.length);           // 4-byte values (the string count first)
    out.u32(b8.length);           // 8-byte values
    out.u32(countTypes);          // string bytes plus type bytes
    out.u16(0);                   // objects (read from the stream below v5)
    out.u16(0);                   // arrays
    out.u32(bodyBytes.length);    // size uncompressed
    out.u32(bodyBytes.length);    // size stored
    out.u32(0);                   // binary blobs
    out.u32(0);                   // blob bytes
    out.u32(0);                   // 2-byte values
    out.u32(0);                   // blob frame sizes
    out.raw(bodyBytes);
    return out.done();
  }

  // ---------------------------------------------------------------- the Source 2 resource

  // Header (file size, header version 12, resource version, block table offset and count), the
  // block table, each block 16 byte aligned. The file size field is the end of the last block;
  // a sound's audio follows from there.
  function resource(blocks, tail, version) {
    var tableEnd = 16 + blocks.length * 12;
    var at = align16(tableEnd), offsets = [];
    blocks.forEach(function (b, i) {
      offsets.push(at);
      at += b[1].length;
      if (i < blocks.length - 1) at = align16(at);
    });
    var size = at;
    var out = new Uint8Array(size + tail.length);
    var dv = new DataView(out.buffer);
    dv.setUint32(0, size, true);
    dv.setUint16(4, 12, true);
    dv.setUint16(6, version, true);
    dv.setUint32(8, 8, true);
    dv.setUint32(12, blocks.length, true);
    blocks.forEach(function (b, i) {
      var entry = 16 + i * 12;
      for (var k = 0; k < 4; k++) out[entry + k] = b[0].charCodeAt(k);
      dv.setUint32(entry + 4, offsets[i] - (entry + 4), true);
      dv.setUint32(entry + 8, b[1].length, true);
      out.set(b[1], offsets[i]);
    });
    out.set(tail, size);
    return out;
  }

  function align16(n) { return (n + 15) & ~15; }

  // ---------------------------------------------------------------- the sound file

  // The "generic" KV3 format GUID (7412167c-06e9-4698-aff2-e63eb59037e7) in file byte order.
  // Deadlock's own compiled sounds stamp their CTRL block with it.
  var GENERIC = new Uint8Array([0x7c, 0x16, 0x12, 0x74, 0xe9, 0x06, 0x98, 0x46, 0xaf, 0xf2, 0xe6, 0x3e, 0xb5, 0x90, 0x37, 0xe7]);

  // pcm: Int16Array, channels interleaved; name: the source the edit info names, for example
  // "hit". Returns the bytes of a .vsnd_c whose audio is that 16-bit PCM, appended after the
  // resource. Blocks as in the game's own compiled sounds: RED2 (edit info), an empty DATA,
  // CTRL (the CVoiceContainerDefault that describes the audio).
  function vsnd(pcm, rate, channels, name) {
    var frames = pcm.length / channels;
    if (frames !== Math.floor(frames) || frames < 1) throw new Error("PCM does not fill whole frames");
    var audio = new Uint8Array(pcm.length * 2);
    var dv = new DataView(audio.buffer);
    for (var i = 0; i < pcm.length; i++) dv.setInt16(i * 2, pcm[i], true);
    var ctrl = kv3(soundControl(rate, channels, frames, frames / rate, audio.length), GENERIC);
    var red2 = kv3(editInfo("sounds/sigil_hitsound/" + (name || "sound") + ".wav", crc32(audio)), GENERIC);
    return resource([["RED2", red2], ["DATA", new Uint8Array(0)], ["CTRL", ctrl]], audio, 5);
  }

  // Key order and types as the game's compiled sounds have them.
  function soundControl(rate, channels, frames, duration, bytes) {
    return {
      _class: "CVoiceContainerDefault",
      m_vSound: {
        m_Sentences: [],
        m_nRate: Int(rate),
        m_nFormat: "PCM16",
        m_nChannels: UInt(channels),
        m_nLoopStart: Int(-1),
        m_nSampleCount: UInt(frames),
        m_flDuration: Double(duration),
        m_nStreamingSize: UInt(bytes),
        m_nLoopEnd: Int(0)
      },
      m_pEnvelopeAnalyzer: null
    };
  }

  // Resource edit info: what the sound was compiled from. The engine does not compile it again;
  // the block is here so the file has the same shape as a compiled one.
  function editInfo(source, crc) {
    return {
      m_InputDependencies: [{
        m_RelativeFilename: source, m_SearchPath: "citadel", m_nFileCRC: UInt(crc),
        m_bOptional: false, m_bFileExists: true, m_bIsGameFile: false
      }],
      m_AdditionalInputDependencies: [],
      m_ArgumentDependencies: [],
      m_SpecialDependencies: [{
        m_String: "Sound Compiler Version", m_CompilerIdentifier: "CompileSound",
        m_nFingerprint: Int(1), m_nUserData: Int(0)
      }],
      m_SpecialInputDependencies: [],
      m_AdditionalRelatedFiles: [],
      m_ChildResourceList: [],
      m_WeakReferenceList: [],
      m_SearchableUserData: { IsChildResource: Int(0) },
      m_SubassetReferences: null,
      m_SubassetDefinitions: null
    };
  }

  // ---------------------------------------------------------------- audio

  // channels: [Float32Array] at `rate`. Options: mono, trim (silence at both ends), cutMs (keep
  // at most this long), normalize (peak to -1 dBFS), gainDb. Returns { channels, rate, peak }.
  function prepare(channels, rate, opts) {
    opts = opts || {};
    var ch = channels.map(function (c) { return c; });
    if (rate !== RATE) ch = ch.map(function (c) { return resample(c, rate, RATE); });
    if (opts.mono !== false && ch.length > 1) {
      var m = new Float32Array(ch[0].length);
      for (var i = 0; i < m.length; i++) {
        var s = 0;
        for (var k = 0; k < ch.length; k++) s += ch[k][i];
        m[i] = s / ch.length;
      }
      ch = [m];
    } else if (ch.length > 2) {
      ch = ch.slice(0, 2);
    }
    var len = ch[0].length, start = 0, end = len;
    if (opts.trim) {
      var floor = Math.pow(10, -50 / 20);
      while (start < end && !loud(ch, start, floor)) start++;
      while (end > start && !loud(ch, end - 1, floor)) end--;
      start = Math.max(0, start - Math.round(RATE * 0.002));
    }
    if (opts.cutMs > 0) end = Math.min(end, start + Math.round(RATE * opts.cutMs / 1000));
    if (end <= start) end = Math.min(len, start + 1);
    ch = ch.map(function (c) { return c.slice(start, end); });
    var peak = 0;
    ch.forEach(function (c) { for (var i = 0; i < c.length; i++) peak = Math.max(peak, Math.abs(c[i])); });
    var gain = Math.pow(10, (opts.gainDb || 0) / 20);
    if (opts.normalize && peak > 0) gain *= Math.pow(10, -1 / 20) / peak;
    var fade = end < len ? Math.min(Math.round(RATE * 0.005), ch[0].length) : 0;
    ch.forEach(function (c) {
      for (var i = 0; i < c.length; i++) {
        var v = c[i] * gain;
        if (fade && i >= c.length - fade) v *= (c.length - 1 - i) / fade;
        c[i] = v > 1 ? 1 : v < -1 ? -1 : v;
      }
    });
    return { channels: ch, rate: RATE, peak: peak * gain };
  }

  function loud(ch, i, floor) {
    for (var k = 0; k < ch.length; k++) if (Math.abs(ch[k][i]) > floor) return true;
    return false;
  }

  // Linear resampling. Browsers already decode to 44.1 kHz on a 44.1 kHz context; this is the
  // fallback for one that does not.
  function resample(c, from, to) {
    var n = Math.max(1, Math.round(c.length * to / from));
    var out = new Float32Array(n), step = from / to;
    for (var i = 0; i < n; i++) {
      var x = i * step, j = Math.floor(x), f = x - j;
      var a = c[Math.min(j, c.length - 1)], b = c[Math.min(j + 1, c.length - 1)];
      out[i] = a + (b - a) * f;
    }
    return out;
  }

  // Float channels to interleaved 16-bit PCM.
  function pcm16(channels) {
    var n = channels[0].length, k = channels.length;
    var out = new Int16Array(n * k);
    for (var i = 0; i < n; i++) {
      for (var c = 0; c < k; c++) {
        var v = channels[c][i];
        out[i * k + c] = v < 0 ? Math.max(-32768, Math.round(v * 32768)) : Math.min(32767, Math.round(v * 32767));
      }
    }
    return out;
  }

  // A plain WAV of the same PCM, for the page's preview player.
  function wav(pcm, rate, channels) {
    var b = new Bytes();
    b.raw(utf8("RIFF")); b.u32(36 + pcm.length * 2); b.raw(utf8("WAVEfmt "));
    b.u32(16); b.u16(1); b.u16(channels); b.u32(rate); b.u32(rate * channels * 2); b.u16(channels * 2); b.u16(16);
    b.raw(utf8("data")); b.u32(pcm.length * 2);
    var data = new Uint8Array(pcm.length * 2), dv = new DataView(data.buffer);
    for (var i = 0; i < pcm.length; i++) dv.setInt16(i * 2, pcm[i], true);
    b.raw(data);
    return b.done();
  }

  // ---------------------------------------------------------------- the mod

  // sounds: { slotId: { pcm: Int16Array, rate, channels } }. Returns the VPK bytes and the
  // list of game paths it replaces.
  function buildMod(sounds) {
    var entries = [];
    SLOTS.forEach(function (slot) {
      var s = sounds[slot.id];
      if (!s) return;
      var file = vsnd(s.pcm, s.rate, s.channels, slot.id);
      slot.files.forEach(function (path) { entries.push({ path: path, data: file }); });
    });
    if (!entries.length) throw new Error("Pick at least one sound.");
    return { bytes: writeVpk(entries), paths: entries.map(function (e) { return e.path; }) };
  }

  // pakNN_dir.vpk with NN from 01 to 99.
  function fileName(slot) {
    var n = Math.max(1, Math.min(99, Math.round(Number(slot) || 0)));
    return "pak" + (n < 10 ? "0" : "") + n + "_dir.vpk";
  }

  var api = {
    SLOTS: SLOTS, RATE: RATE,
    crc32: crc32, writeVpk: writeVpk, kv3: kv3, Int: Int, UInt: UInt, Double: Double,
    resource: resource, vsnd: vsnd, prepare: prepare, resample: resample, pcm16: pcm16, wav: wav,
    buildMod: buildMod, fileName: fileName
  };
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  else root.SigilHitsound = api;
})(typeof window !== "undefined" ? window : this);
