// The gameinfo.gi patcher for sigilmods.app/deadlock-config: a line for line port of Sigil's
// `deadlock_core::performance::apply_text` and `remove_text` (rust/crates/deadlock-core/src/
// performance.rs), so a file patched here is byte for byte the file Sigil writes, and Sigil can
// later update it or turn it off. site/test/configs-patch.test.cjs proves it against Rust's output.
// Runs in the browser (window.SigilPatch) and in Node (module.exports). Nothing leaves the page.
(function (root) {
  "use strict";

  var MARKER = "sigil-perf";
  var FOREIGN_MARKER = "grimoire-perf";
  var CONTROL = /[\u0000-\u001f\u007f-\u009f]/;
  var CONTROL_ALL = /[\u0000-\u001f\u007f-\u009f]/g;

  function utf8Length(text) {
    if (typeof TextEncoder !== "undefined") return new TextEncoder().encode(text).length;
    return unescape(encodeURIComponent(text)).length;
  }

  // as_written::plain: control characters become spaces.
  function plain(text) {
    return String(text).replace(CONTROL_ALL, " ");
  }

  function braceCount(content) {
    var n = 0;
    for (var i = 0; i < content.length; i++) {
      var c = content.charCodeAt(i);
      if (c === 123 || c === 125) n++;
    }
    return n;
  }

  function escapeRegex(value) {
    return value.replace(/[.*+?^${}()[\]\\|]/g, "\\$&");
  }

  function stripComment(line) {
    var at = line.indexOf("//");
    return at === -1 ? line : line.slice(0, at);
  }

  var sectionCache = {};
  // Locate `name { ... }` within [from, to) by balanced braces: the body range inside the braces.
  // Mentions on commented lines do not count.
  function findSection(content, name, from, to) {
    var source = sectionCache[name];
    if (!source) {
      source = "(^|[\\s}])" + escapeRegex(name) + "\\s*\\{";
      sectionCache[name] = source;
    }
    var re = new RegExp(source, "g");
    var at = from;
    for (;;) {
      re.lastIndex = at;
      var found = re.exec(content);
      if (!found) return null;
      var start = found.index;
      var end = start + found[0].length;
      if (end === start) { at = end + 1; continue; }
      if (start >= to) return null;
      at = end;
      var brace = end - 1;
      var lineStart = content.lastIndexOf("\n", start - 1);
      lineStart = start === 0 ? 0 : lineStart + 1;
      if (content.slice(lineStart, brace).indexOf("//") !== -1) continue;
      var bodyStart = brace + 1;
      var depth = 1;
      for (var i = bodyStart; i < to && i < content.length; i++) {
        var c = content.charCodeAt(i);
        if (c === 123) depth++;
        else if (c === 125) {
          depth--;
          if (depth === 0) return [bodyStart, i];
        }
      }
      return null;
    }
  }

  function findSectionByPath(content, path) {
    var range = [0, content.length];
    for (var i = 0; i < path.length; i++) {
      range = findSection(content, path[i], range[0], range[1]);
      if (!range) return null;
    }
    return range;
  }

  function detectIndent(body) {
    var lines = body.split("\n");
    for (var i = 0; i < lines.length; i++) {
      var m = /^[ \t]*/.exec(lines[i])[0];
      if (m.length && lines[i].length > m.length) return m;
    }
    return "\t\t";
  }

  function isBlank(c) { return c === " " || c === "\t"; }

  // `[ws]["]key["] ws value rest`.
  function matchEntryLine(line, key) {
    var at = 0;
    while (at < line.length && isBlank(line[at])) at++;
    if (line[at] === '"') at++;
    if (line.slice(at, at + key.length) !== key) return null;
    at += key.length;
    if (line[at] === '"') at++;
    var gap = at;
    while (at < line.length && isBlank(line[at])) at++;
    if (at === gap) return null;
    var prefix = at;
    var end = -1;
    if (line[at] === '"') {
      var close = line.indexOf('"', at + 1);
      if (close !== -1) end = close + 1;
    }
    if (end === -1) {
      var rest = line.slice(at);
      var len = rest.search(/[\s\/]/);
      if (len === -1) len = rest.length;
      if (len === 0) return null;
      end = at + len;
    }
    return { prefix: line.slice(0, prefix), value: line.slice(prefix, end), suffix: line.slice(end) };
  }

  var ENTRY_KEY = /^[ \t]*"?([A-Za-z_][A-Za-z0-9_]*)"?[ \t]+("[^"]*"|[^\s\/]+)/;
  function entryKey(line) {
    var m = ENTRY_KEY.exec(stripComment(line));
    return m ? m[1] : null;
  }

  function trimQuotes(value) {
    return String(value).replace(/^"+/, "").replace(/"+$/, "");
  }

  function quote(value) {
    return '"' + trimQuotes(value) + '"';
  }

  function trimStart(text) {
    return text.replace(/^[\s\uFEFF\xA0]+/, "");
  }

  function applyOp(content, op) {
    var range = findSectionByPath(content, op.path);
    if (!range) return null;
    var start = range[0], end = range[1];
    var lines = content.slice(start, end).split("\n");
    var edited = false;
    for (var i = 0; i < lines.length; i++) {
      var entry = matchEntryLine(lines[i], op.key);
      if (!entry) continue;
      if (op.remove) {
        var indent = /^[ \t]*/.exec(lines[i])[0];
        lines[i] = indent + "// " + MARKER + " removed: " + lines[i].trim();
      } else {
        lines[i] = entry.prefix + quote(op.value == null ? "" : op.value) + entry.suffix +
          " // " + MARKER + " was " + entry.value;
      }
      edited = true;
    }
    if (edited) return content.slice(0, start) + lines.join("\n") + content.slice(end);
    if (op.remove) return content;
    var ind = detectIndent(content.slice(start, end));
    return content.slice(0, start) + "\n" + ind + op.key + " " + quote(op.value == null ? "" : op.value) +
      " // " + MARKER + " added" + content.slice(start);
  }

  var WAS = new RegExp("^([^\\n]*?) // " + MARKER + " was (\"[^\"]*\"|\\S+)\\s*$");
  var REMOVED = new RegExp("^([ \\t]*)// " + MARKER + " removed: ([^\\n]*)$");

  function removeMarkers(content) {
    var out = [];
    var lines = content.split("\n");
    for (var i = 0; i < lines.length; i++) {
      var line = lines[i];
      if (line.indexOf("// " + MARKER + " added") !== -1 ||
          line.indexOf("[" + MARKER + "]") !== -1 ||
          line.indexOf("Sigil Performance Config BEGIN") !== -1 ||
          line.indexOf("Sigil Performance Config END") !== -1) continue;
      var was = WAS.exec(line);
      if (was) {
        var head = was[1];
        var key = entryKey(head);
        var entry = key && matchEntryLine(head, key);
        if (entry) {
          out.push(entry.prefix + was[2] + entry.suffix);
          continue;
        }
      }
      var removed = REMOVED.exec(line);
      if (removed) {
        out.push(removed[1] + removed[2]);
        continue;
      }
      out.push(line);
    }
    return out.join("\n");
  }

  // edits::is_valid_edit: a key or value that could break out of its line is never written.
  function isValidEdit(key, value) {
    var keyOk = key.length > 0 && key.length <= 128 && /^[A-Za-z0-9_.]+$/.test(key);
    var valueOk = value.length > 0 && utf8Length(value) <= 256 && !/["\n\r{}\u0000]/.test(value) &&
      !CONTROL.test(value);
    return keyOk && valueOk;
  }

  function byteCompare(a, b) { return a < b ? -1 : a > b ? 1 : 0; }

  // apply_text. `config` is a config from perf.json; `options` is { optIns: [keys], engine: bool,
  // edits: { key: value } }. Returns { text, skipped, written } or throws an Error with Sigil's
  // own message.
  function applyText(original, config, options) {
    if (original.indexOf(FOREIGN_MARKER) !== -1) {
      throw new Error("Grimoire has a performance config in this file. Turn it off there first.");
    }
    var crlf = original.indexOf("\r\n") !== -1;
    var content = crlf ? original.split("\r\n").join("\n") : original;
    var baselineBraces = braceCount(content);
    if (content.indexOf(MARKER) !== -1) content = removeMarkers(content);

    var skipped = [];
    var written = 0;
    if (options.engine) {
      (config.sectionOps || []).forEach(function (op) {
        var next = applyOp(content, op);
        if (next === null) skipped.push(op.path.join("/") + "/" + op.key);
        else { content = next; written++; }
      });
    }

    var editsIn = options.edits || {};
    var editKeys = Object.keys(editsIn).filter(function (k) { return isValidEdit(k, String(editsIn[k])); });
    editKeys.sort(byteCompare);
    var edits = {};
    editKeys.forEach(function (k) { edits[k] = String(editsIn[k]); });
    var has = function (k) { return Object.prototype.hasOwnProperty.call(edits, k); };
    var edited = function (k, v) { return has(k) ? edits[k] : v; };

    var convars = (config.convars || []).map(function (kv) { return [kv[0], edited(kv[0], kv[1])]; });
    var onSet = {};
    (options.optIns || []).forEach(function (k) { onSet[k] = true; });
    var on = (config.optIns || []).filter(function (opt) { return onSet[opt.key]; });
    on.forEach(function (opt) { convars.push([opt.key, edited(opt.key, opt.value)]); });
    var keys = {};
    convars.forEach(function (kv) { keys[kv[0]] = true; });
    editKeys.forEach(function (k) {
      if (keys[k]) return;
      keys[k] = true;
      convars.push([k, edits[k]]);
    });

    var convarsPath = ["ConVars"];
    var range = findSectionByPath(content, convarsPath);
    if (!range) {
      throw new Error("gameinfo.gi has no ConVars section. Verify the game files in Steam, then try again.");
    }
    var existing = {};
    content.slice(range[0], range[1]).split("\n").forEach(function (line) {
      var k = entryKey(line);
      if (k) existing[k] = true;
    });
    var inject = [];
    convars.forEach(function (kv) {
      if (existing[kv[0]]) {
        var next = applyOp(content, { path: convarsPath, key: kv[0], value: kv[1], remove: false });
        if (next !== null) { content = next; written++; }
      } else {
        inject.push(kv);
      }
    });
    written += inject.length;

    range = findSectionByPath(content, convarsPath);
    if (!range) throw new Error("gameinfo.gi lost its ConVars section while patching.");
    var start = range[0];
    var indent = detectIndent(content.slice(range[0], range[1]));
    var width = inject.reduce(function (m, kv) { return Math.max(m, kv[0].length); }, 0) + 1;
    var commit = String(config.commit || "").slice(0, 12);
    var onKeys = on.map(function (opt) { return opt.key; });
    var block = [
      indent + "// ==== Sigil Performance Config BEGIN (preset=" + plain(config.id) + " v" + plain(config.version) +
        " @" + commit + ") ====",
      indent + "// " + plain(config.name) + ": values from " + plain(config.credit) + " (" +
        plain(config.source.license) + ") [" + MARKER + "]",
      indent + "// " + plain(config.source.url) + " @ " + commit + " [" + MARKER + "]",
      indent + "// switches: engine=" + (options.engine ? "on" : "off") + " opt-ins=" + onKeys.join(",") +
        " [" + MARKER + "]",
      indent + "// remove or change it in Sigil > Performance [" + MARKER + "]"
    ];
    inject.forEach(function (kv) {
      var key = kv[0];
      while (key.length < width) key += " ";
      block.push(indent + key + quote(kv[1]) + " // " + MARKER + " added");
    });
    block.push(indent + "// ==== Sigil Performance Config END ====");
    var nl = content.indexOf("\n", start);
    var tail = nl !== -1 && content.slice(start, nl).trim() === "" ? nl : start;
    content = content.slice(0, tail) + "\n" + block.join("\n") + content.slice(tail);

    if (braceCount(content) !== baselineBraces) {
      throw new Error("The change would unbalance gameinfo.gi, so nothing was written.");
    }
    return { text: crlf ? content.split("\n").join("\r\n") : content, skipped: skipped, written: written };
  }

  // remove_text: every Sigil change undone. Text without markers comes back unchanged.
  function removeText(text) {
    var crlf = text.indexOf("\r\n") !== -1;
    var content = crlf ? text.split("\r\n").join("\n") : text;
    var restored = removeMarkers(content);
    return crlf ? restored.split("\n").join("\r\n") : restored;
  }

  var BEGIN = /Sigil Performance Config BEGIN \(preset=([\w-]+) v([^\n]*?)(?: @([0-9A-Za-z]{3,40}))?\) ====/;
  // applied: what a file says is on. { kind: "none" | "config" | "foreign", id, version, commit }.
  function applied(text) {
    var m = BEGIN.exec(text);
    if (m) return { kind: "config", id: m[1], version: m[2], commit: m[3] || "" };
    if (text.indexOf(FOREIGN_MARKER) !== -1) return { kind: "foreign" };
    return { kind: "none" };
  }

  // The ConVars values a file holds now (convar_values).
  function convarValues(text) {
    var content = text.split("\r\n").join("\n");
    var range = findSectionByPath(content, ["ConVars"]);
    var out = {};
    if (!range) return out;
    content.slice(range[0], range[1]).split("\n").forEach(function (line) {
      var key = entryKey(line);
      if (!key) return;
      var entry = matchEntryLine(line, key);
      if (entry) out[key] = trimQuotes(entry.value);
    });
    return out;
  }

  // Whether text looks like Deadlock's gameinfo.gi at all, before anything is patched.
  function looksLikeGameinfo(text) {
    return /(^|\n)\s*"?GameInfo"?\s*(\n\s*)?\{/.test(text) && /"?game"?\s+"?citadel"?/i.test(text);
  }

  // --- video.txt: performance::video::apply_text with no earlier Sigil record -----------------

  var SETTING = /^([ \t]*)"setting\.([A-Za-z_][A-Za-z0-9_]*)"([ \t]+)"([^"\r\n]*)"/;
  var FLOAT = /^[+-]?(?:\d+\.?\d*(?:[eE][+-]?\d+)?|\.\d+(?:[eE][+-]?\d+)?|inf|infinity|nan)$/i;

  function rustFloat(text) {
    var t = text.trim();
    if (!FLOAT.test(t)) return null;
    var lower = t.toLowerCase().replace(/^[+-]/, "");
    if (lower === "nan") return NaN;
    if (lower === "inf" || lower === "infinity") return t[0] === "-" ? -Infinity : Infinity;
    return Number(t);
  }

  // The game writes `3` back as `3.000000`; that is not the player changing it.
  function sameValue(current, value) {
    if (current == null) return false;
    if (current === value) return true;
    var a = rustFloat(current), b = rustFloat(value);
    return a !== null && b !== null && a === b;
  }

  function videoCurrent(lines) {
    var values = {};
    lines.forEach(function (line) {
      var m = SETTING.exec(line);
      if (m) values[m[2]] = m[4];
    });
    return values;
  }

  function setVideoValue(lines, key, value) {
    var found = false;
    for (var i = lines.length - 1; i >= 0; i--) {
      var m = SETTING.exec(lines[i]);
      if (!m || m[2] !== key) continue;
      found = true;
      var rest = lines[i].slice(m[0].length);
      lines[i] = m[1] + '"setting.' + key + '"' + m[3] + '"' + value + '"' + rest;
    }
    return found;
  }

  // Write `settings` ([[key, value]], keys without the `setting.` prefix) into the player's own
  // video.txt text: every occurrence set, missing keys before the closing brace in the file's own
  // format, the device lines and every other line kept. Returns { text, written }.
  function applyVideo(text, settings) {
    var crlf = text.indexOf("\r\n") !== -1;
    var lines = (crlf ? text.split("\r\n").join("\n") : text).split("\n");
    var close = -1;
    for (var i = lines.length - 1; i >= 0; i--) {
      if (lines[i].trim() !== "") { close = i; break; }
    }
    if (close === -1 || lines[close].trim() !== "}" ||
        !lines.some(function (line) { return line.indexOf("{") !== -1; })) {
      throw new Error("video.txt is not in the format Deadlock writes.");
    }
    var current = videoCurrent(lines);
    var sample = null;
    for (var j = 0; j < lines.length && !sample; j++) sample = SETTING.exec(lines[j]);
    var indent = sample ? sample[1] : "\t";
    var gap = sample ? sample[3] : "\t\t";
    var written = {};
    var missing = [];
    settings.forEach(function (kv) {
      var key = kv[0], value = kv[1];
      if (sameValue(Object.prototype.hasOwnProperty.call(current, key) ? current[key] : null, value)) return;
      written[key] = value;
      if (!setVideoValue(lines, key, value)) {
        missing.push(indent + '"setting.' + key + '"' + gap + '"' + value + '"');
      }
    });
    lines.splice.apply(lines, [close, 0].concat(missing));
    var out = lines.join("\n");
    return { text: crlf ? out.split("\n").join("\r\n") : out, written: Object.keys(written).length };
  }

  function looksLikeVideo(text) {
    return /"setting\.[A-Za-z_]/.test(text) && text.indexOf("{") !== -1;
  }

  // The SearchPaths lines a game with mods needs: a port of deadlock_core::deploy's
  // `repaired_gameinfo_text`. The addons folder and the language mounts go above `Game citadel`,
  // Mod and Write (the game does not start without them once addons is mounted) before the block
  // closes. Lines that are there already are left alone.
  var MOUNTS = [["Game_UILanguage", "citadel_*LANGUAGE*"], ["Game_LowViolence", "citadel_lv"],
    ["Mod", "citadel"], ["Write", "citadel"], ["Mod", "core"], ["Write", "core"]];
  function mountAddons(text) {
    var ending = text.indexOf("\r\n") !== -1 ? "\r\n" : "\n";
    var lines = text.split("\n");
    var code = function (l) { return stripComment(l.replace(/\r$/, "")); };
    var start = -1, end = -1, depth = 0, i;
    for (i = 0; i < lines.length && start === -1; i++) if (/^searchpaths$/i.test(code(lines[i]).trim())) start = i;
    for (i = start; start !== -1 && i < lines.length && end === -1; i++) {
      var c = code(lines[i]);
      for (var j = 0; j < c.length; j++) {
        if (c[j] === "{") depth++;
        else if (c[j] === "}" && --depth === 0) { end = i; break; }
      }
    }
    if (end === -1) throw new Error("This gameinfo.gi has no SearchPaths block.");
    var present = {};
    var citadel = -1;
    for (i = start + 1; i < end; i++) {
      var w = code(lines[i]).trim().split(/\s+/);
      if (w.length < 2) continue;
      var id = (w[0] + " " + w[1].replace(/"/g, "").replace(/\\/g, "/")).toLowerCase();
      present[id] = true;
      if (citadel === -1 && w.length === 2 && id === "game citadel") citadel = i;
    }
    if (citadel === -1) throw new Error("This gameinfo.gi has no Game citadel line.");
    var indent = /^\s*/.exec(lines[citadel])[0];
    var cr = ending === "\r\n" ? "\r" : "";
    var above = present["game citadel/addons"] ? [] : [indent + "Game citadel/addons" + cr];
    var closing = [];
    MOUNTS.forEach(function (m) {
      if (present[(m[0] + " " + m[1]).toLowerCase()]) return;
      (m[0].indexOf("Game_") === 0 ? above : closing).push(indent + m[0] + "\t\t" + m[1] + cr);
    });
    lines.splice.apply(lines, [end, 0].concat(closing));
    lines.splice.apply(lines, [citadel, 0].concat(above));
    return lines.join("\n");
  }

  var api = {
    mountAddons: mountAddons,
    applyVideo: applyVideo,
    looksLikeVideo: looksLikeVideo,
    applyText: applyText,
    removeText: removeText,
    applied: applied,
    convarValues: convarValues,
    isValidEdit: isValidEdit,
    looksLikeGameinfo: looksLikeGameinfo,
    MARKER: MARKER
  };
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  else root.SigilPatch = api;
})(typeof window !== "undefined" ? window : this);
