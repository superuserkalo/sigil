// A small zip writer for sigilmods.app/deadlock-config: the whole build as one download, made in
// the browser. Text is stored; a file that comes deflated already (a mod) goes in as it is. UTF-8
// names, no directories. Nothing is uploaded. Runs in the browser (window.SigilZip) and in Node
// (module.exports) for site/test/configs-showcase.test.cjs.
(function (root) {
  "use strict";

  var TABLE = (function () {
    var t = new Uint32Array(256);
    for (var n = 0; n < 256; n++) {
      var c = n;
      for (var k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
      t[n] = c >>> 0;
    }
    return t;
  })();

  // `from`: the CRC of the bytes before these, for a file read in pieces.
  function crc32(bytes, from) {
    var c = ((from || 0) ^ 0xffffffff) >>> 0;
    for (var i = 0; i < bytes.length; i++) c = TABLE[(c ^ bytes[i]) & 0xff] ^ (c >>> 8);
    return (c ^ 0xffffffff) >>> 0;
  }

  function utf8(text) { return new TextEncoder().encode(text); }

  // MS-DOS time and date of `when` (local time, as zip tools read it).
  function dos(when) {
    var year = Math.max(1980, when.getFullYear());
    return {
      time: (when.getHours() << 11) | (when.getMinutes() << 5) | (when.getSeconds() >> 1),
      date: ((year - 1980) << 9) | ((when.getMonth() + 1) << 5) | when.getDate()
    };
  }

  // files: [{ name, data, run }] with data a string or Uint8Array, run for a script Linux may start.
  // A file deflated already is { name, data, packed: { size, crc } }, of what it holds. Returns the
  // zip in pieces, for a Blob; zip() joins them.
  function pieces(files, when) {
    var stamp = dos(when || new Date());
    var parts = [], central = [], offset = 0;
    files.forEach(function (f) {
      // A plain name, or folders of them with "/" between.
      if (f.name.length > 120 || f.name.split("/").some(function (n) { return !/^[^\\:*?"<>|\u0000-\u001f]+$/.test(n) || n === "." || n === ".."; })) throw new Error("Bad file name in the zip: " + f.name);
      var name = utf8(f.name);
      var data = typeof f.data === "string" ? utf8(f.data) : f.data;
      var crc = f.packed ? f.packed.crc : crc32(data), full = f.packed ? f.packed.size : data.length, method = f.packed ? 8 : 0;
      var local = new DataView(new ArrayBuffer(30));
      local.setUint32(0, 0x04034b50, true);
      local.setUint16(4, 20, true);          // version needed
      local.setUint16(6, 0x0800, true);      // UTF-8 names
      local.setUint16(8, method, true);      // stored or deflated
      local.setUint16(10, stamp.time, true);
      local.setUint16(12, stamp.date, true);
      local.setUint32(14, crc, true);
      local.setUint32(18, data.length, true);
      local.setUint32(22, full, true);
      local.setUint16(26, name.length, true);
      local.setUint16(28, 0, true);
      var cen = new DataView(new ArrayBuffer(46));
      cen.setUint32(0, 0x02014b50, true);
      cen.setUint16(4, f.run ? 0x0314 : 20, true); // made by (Unix for a file with its run bit)
      cen.setUint16(6, 20, true);
      cen.setUint16(8, 0x0800, true);
      cen.setUint16(10, method, true);
      cen.setUint16(12, stamp.time, true);
      cen.setUint16(14, stamp.date, true);
      cen.setUint32(16, crc, true);
      cen.setUint32(20, data.length, true);
      cen.setUint32(24, full, true);
      cen.setUint16(28, name.length, true);
      if (f.run) cen.setUint32(38, (0x81ed << 16) >>> 0, true); // -rwxr-xr-x
      cen.setUint32(42, offset, true);       // the rest (extra, comment, disk, attributes) is 0
      parts.push(new Uint8Array(local.buffer), name, data);
      central.push(new Uint8Array(cen.buffer), name);
      offset += 30 + name.length + data.length;
    });
    var cenSize = central.reduce(function (n, p) { return n + p.length; }, 0);
    var end = new DataView(new ArrayBuffer(22));
    end.setUint32(0, 0x06054b50, true);
    end.setUint16(8, files.length, true);
    end.setUint16(10, files.length, true);
    end.setUint32(12, cenSize, true);
    end.setUint32(16, offset, true);
    return parts.concat(central, [new Uint8Array(end.buffer)]);
  }
  function zip(files, when) {
    var all = pieces(files, when);
    var out = new Uint8Array(all.reduce(function (n, p) { return n + p.length; }, 0));
    var at = 0;
    all.forEach(function (p) { out.set(p, at); at += p.length; });
    return out;
  }

  // The size zip() returns for these files, without building it.
  function size(files) {
    return files.reduce(function (n, f) {
      var name = utf8(f.name).length;
      var data = typeof f.data === "string" ? utf8(f.data).length : f.data.length;
      return n + 30 + 46 + 2 * name + data;
    }, 22);
  }

  var api = { zip: zip, pieces: pieces, size: size, crc32: crc32 };
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  else root.SigilZip = api;
})(typeof window !== "undefined" ? window : this);
