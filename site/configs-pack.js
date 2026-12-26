// The pack of sigilmods.app/deadlock-config: the pure part. Turns the page's rows
// (site/data/configs/pack.json) and CompLock's rows (complock.json) into one gameinfo.gi config,
// tells each row's state, estimates the frame rate gain from CompLock's own measurements, and
// reads and writes the share link's pack. No DOM: configs.js draws it,
// site/test/configs-pack.test.cjs checks it in Node.
//
// A pack is a base gameinfo.gi (CompLock's or a community config) and rows. A row owns some
// convars. A community row ("tweak") is on with one of its variants, each the values one config
// writes for the row's convars, or off: then none of them is written and the game keeps its own.
// A CompLock row is on or off; on, it writes its lines (and its mod, if it has one, comes from
// deadlockconfig.com). Where the base itself writes a row's convars, the row starts as the base
// has it ("base"), so a pack nobody touched writes exactly the base.
(function (root) {
  "use strict";

  var PACK_ID = "sigil-pack";
  var SITE = "https://sigilmods.app/deadlock-config";

  function has(o, k) { return Object.prototype.hasOwnProperty.call(o, k); }

  // ------------------------------------------------------------------ the rows

  // pack.json and complock.json as one ordered list of rows.
  // A row: { id, group, kind: "tweak" | "complock", title, text, note, ...}
  function rowsOf(pack, complock) {
    var cl = {};
    ((complock && complock.rows) || []).forEach(function (r) { cl[r.id] = r; });
    var out = [];
    (pack.rows || []).forEach(function (r) {
      if (r.complock) {
        var c = cl[r.complock];
        if (!c) return;
        out.push({
          id: "cl-" + c.id,
          cid: c.id,
          group: c.group === "hud" ? "camera" : c.group,
          kind: "complock",
          title: c.title,
          text: c.text,
          note: c.warn || "",
          how: c.how || "",
          by: c.by,
          mod: !!c.mod,
          pak: c.pak || null,
          bench: c.avg || c.low ? { avg: c.avg, low: c.low, estAvg: c.estAvg, estLow: c.estLow } : null,
          lines: c.gameinfo || [],
          choiceLabel: c.choiceLabel || "",
          choice: (c.choice || []).map(function (x) {
            return { id: x.id, label: x.title, text: x.text, lines: x.gameinfo || [], pak: x.pak || null, bench: x.avg || x.low ? { avg: x.avg, low: x.low } : null, isDefault: x.default };
          }),
          // CompLock's own defaults: HUD++ is always in its pack.
          on: c.id === "hud" ? true : !!c.on,
          updated: c.updated || "",
          changelog: c.changelog || ""
        });
        return;
      }
      out.push(Object.assign({}, r, { pattern: r.keys ? new RegExp(r.keys, "i") : null }));
    });
    return out;
  }

  function exactPattern(r) { return !!r.keys && /^\^[\w.]+\$$/.test(r.keys); }

  // key -> row id. CompLock's rows own their exact keys, then rows that name one exact key, then
  // the patterns in page order: the first that matches.
  function owners(rows, keys) {
    var own = Object.create(null);
    rows.forEach(function (r) {
      if (r.kind !== "complock") return;
      r.lines.concat.apply(r.lines, r.choice.map(function (c) { return c.lines; })).forEach(function (kv) { own[kv[0]] = r.id; });
    });
    var order = rows.filter(function (r) { return r.kind === "tweak" && exactPattern(r); })
      .concat(rows.filter(function (r) { return r.kind === "tweak" && !exactPattern(r); }));
    keys.forEach(function (k) {
      if (own[k]) return;
      for (var i = 0; i < order.length; i++) if (order[i].pattern.test(k)) { own[k] = order[i].id; return; }
    });
    return own;
  }

  // What a config writes, key -> value, in file order: its convars and the switches on by default.
  function valuesOf(config) {
    var out = [], seen = {};
    (config.convars || []).forEach(function (kv) { if (!seen[kv[0]]) { seen[kv[0]] = 1; out.push([kv[0], String(kv[1])]); } });
    (config.optIns || []).forEach(function (o) { if (o.on && !seen[o.key]) { seen[o.key] = 1; out.push([o.key, String(o.value)]); } });
    return out;
  }

  // ------------------------------------------------------------------ the model

  // ctx: { rows, configs: [perf configs], complock }. Built once per data load.
  function model(pack, complock, configs) {
    var rows = rowsOf(pack, complock);
    var byId = {};
    configs.forEach(function (c) { byId[c.id] = c; });
    var keys = [], seen = {};
    configs.forEach(function (c) { valuesOf(c).forEach(function (kv) { if (!seen[kv[0]]) { seen[kv[0]] = 1; keys.push(kv[0]); } }); });
    var own = owners(rows, keys);
    // A tweak row's variants as lines: what its config writes for the row's keys.
    rows.forEach(function (r) {
      if (r.kind !== "tweak") return;
      r.variants = (r.variants || []).map(function (v) {
        var src = v.from ? byId[v.from] : null;
        // A variant either takes what its config writes for the row's keys, or names its lines.
        var lines = v.lines ? v.lines.map(function (kv) { return [String(kv[0]), String(kv[1])]; })
          : src ? valuesOf(src).filter(function (kv) { return own[kv[0]] === r.id; }) : [];
        return { id: v.id, label: v.label || "", from: v.from || "", source: src ? sourceOf(src) : null, lines: lines };
      }).filter(function (v) { return v.lines.length; });
    });
    var groups = (pack.groups || []).slice();
    return {
      rows: rows.filter(function (r) { return r.kind !== "tweak" || r.variants.length; }),
      groups: groups,
      owners: own,
      configs: byId,
      base: pack.base,
      complock: complock || null
    };
  }

  function sourceOf(c) {
    return { id: c.id, name: c.name, author: c.author, license: c.source.license, link: c.link };
  }

  function rowById(m, id) {
    for (var i = 0; i < m.rows.length; i++) if (m.rows[i].id === id) return m.rows[i];
    return null;
  }

  // The base's own lines for a row.
  function baseLines(m, base, row) {
    return valuesOf(base).filter(function (kv) { return m.owners[kv[0]] === row.id; });
  }

  function sameLines(a, b) {
    if (a.length !== b.length) return false;
    var x = {};
    a.forEach(function (kv) { x[kv[0]] = kv[1]; });
    return b.every(function (kv) { return has(x, kv[0]) && sameValue(x[kv[0]], kv[1]); });
  }
  function sameValue(a, b) {
    var x = String(a).trim().replace(/^"|"$/g, "").toLowerCase(), y = String(b).trim().replace(/^"|"$/g, "").toLowerCase();
    if (x === y) return true;
    var bool = { "true": "1", "false": "0" };
    if (bool[x]) x = bool[x];
    if (bool[y]) y = bool[y];
    return x !== "" && y !== "" && !isNaN(Number(x)) && !isNaN(Number(y)) && Number(x) === Number(y);
  }

  // A row's state when the visitor has not touched it: "base" where the base writes its convars
  // (or the variant that is the same lines), "0" (off) otherwise. CompLock rows: CompLock's default.
  function defaultState(m, base, row) {
    if (row.kind === "complock") {
      if (!row.on) return "0";
      var d = row.choice.filter(function (c) { return c.isDefault; })[0];
      return d ? d.id : "1";
    }
    var own = baseLines(m, base, row);
    if (!own.length) return "0";
    for (var i = 0; i < row.variants.length; i++) if (sameLines(row.variants[i].lines, own)) return row.variants[i].id;
    return "base";
  }

  // The state a pack gives a row, or its default. Unknown states fall back to the default.
  function stateOf(m, pack, row) {
    var base = m.configs[pack.base];
    var d = defaultState(m, base, row);
    if (!pack.rows || !has(pack.rows, row.id)) return d;
    var v = String(pack.rows[row.id]);
    return valid(m, base, row, v) ? v : d;
  }

  // A slider row's exact value: "=N" with N inside the row's range, on its step. Returns N or null.
  function exact(row, v) {
    var r = row && row.range;
    if (!r || typeof v !== "string" || v.charAt(0) !== "=" || !/^=\d+(\.\d+)?$/.test(v)) return null;
    var n = Number(v.slice(1));
    if (!isFinite(n) || n < r.min - 1e-9 || n > r.max + 1e-9) return null;
    var k = (n - r.min) / r.step;
    return Math.abs(k - Math.round(k)) < 1e-6 ? n : null;
  }
  // The state for a value a slider writes: "=N", N rounded to the row's step.
  function exactState(row, n) {
    var r = row.range;
    var v = r.min + Math.round((n - r.min) / r.step) * r.step;
    var dec = (String(r.step).split(".")[1] || "").length;
    return "=" + Number(v.toFixed(dec));
  }
  // What a slider row writes at N: the lines of the variant (or the base's own lines) whose value
  // for the range's key is nearest N, with that key set to N.
  function exactLines(m, base, row, n) {
    var key = row.range.key;
    var cands = row.variants.map(function (x) { return x.lines; });
    var own = baseLines(m, base, row);
    if (own.length) cands.unshift(own);
    var best = null, gap = Infinity;
    cands.forEach(function (lines) {
      var kv = lines.filter(function (x) { return x[0] === key; })[0];
      var d = kv ? Math.abs(Number(kv[1]) - n) : Infinity;
      if (d < gap) { gap = d; best = lines; }
    });
    var text = String(n);
    if (!best) return [[key, text]];
    var out = best.map(function (kv) { return kv[0] === key ? [key, text] : [kv[0], kv[1]]; });
    if (!out.some(function (kv) { return kv[0] === key; })) out.push([key, text]);
    return out;
  }

  function valid(m, base, row, v) {
    if (v === "0") return true;
    if (exact(row, v) !== null) return true;
    if (row.kind === "complock") return row.choice.length ? row.choice.some(function (c) { return c.id === v; }) : v === "1";
    if (row.kind === "tweak") {
      if (v === "base") return baseLines(m, base, row).length > 0;
      return row.variants.some(function (x) { return x.id === v; });
    }
    return false;
  }

  // The lines a row writes in its state, or null where it leaves the base's lines as they are.
  function rowLines(m, base, row, state) {
    if (row.kind === "complock") {
      if (state === "0") return null;
      var c = row.choice.filter(function (x) { return x.id === state; })[0];
      return row.lines.concat(c ? c.lines : []);
    }
    if (row.kind !== "tweak" || state === "base") return null;
    if (state === "0") return [];
    var n = exact(row, state);
    if (n !== null) return exactLines(m, base, row, n);
    var v = row.variants.filter(function (x) { return x.id === state; })[0];
    return v ? v.lines : null;
  }

  // Whether a row's lines change what the base writes for the row's convars. A community row
  // replaces them all; a CompLock row adds its lines.
  function changes(row, lines, own) {
    if (row.kind === "tweak") return !sameLines(lines, own);
    return !lines.every(function (kv) { return own.some(function (b) { return b[0] === kv[0] && sameValue(b[1], kv[1]); }); });
  }

  // ------------------------------------------------------------------ the pack's gameinfo.gi

  // The config the pack writes. When every row is as the base has it, the base itself (so Sigil
  // and the page know it by name); otherwise a config of its own ("sigil-pack") that names every
  // source it took lines from. pack.skip(key), when given, says which of the base's settings the
  // pack leaves out. Returns { config, pristine, rows: [{ row, state, lines }], sources }.
  function compose(m, pack) {
    var base = m.configs[pack.base] || m.configs[m.base.default];
    var states = {};
    var replaced = {};   // row id -> lines, for rows that change the base
    m.rows.forEach(function (r) {
      var st = stateOf(m, { base: base.id, rows: pack.rows }, r);
      states[r.id] = st;
      var lines = rowLines(m, base, r, st);
      if (lines && changes(r, lines, baseLines(m, base, r))) replaced[r.id] = lines;
    });
    var used = m.rows.map(function (r) { return { row: r, state: states[r.id], lines: has(replaced, r.id) ? replaced[r.id] : null }; });
    var skip = pack.skip || function () { return false; };
    var pristine = Object.keys(replaced).length === 0 && !valuesOf(base).some(function (kv) { return skip(kv[0]); });
    if (pristine) return { config: base, base: base, pristine: true, rows: used, sources: [sourceOf(base)] };

    // The base's lines, without those of the rows that replace them, then each row's lines.
    var convars = [];
    var seen = {};
    valuesOf(base).forEach(function (kv) {
      var owner = m.owners[kv[0]];
      if ((owner && has(replaced, owner)) || skip(kv[0])) return;
      seen[kv[0]] = 1;
      convars.push(kv);
    });
    var sources = [sourceOf(base)];
    var addSource = function (s) { if (s && !sources.some(function (x) { return x.id === s.id; })) sources.push(s); };
    used.forEach(function (u) {
      if (!u.lines) return;
      u.lines.forEach(function (kv) {
        if (seen[kv[0]]) {
          // A row's value wins over the base's.
          convars = convars.map(function (x) { return x[0] === kv[0] ? [kv[0], kv[1]] : x; });
          return;
        }
        seen[kv[0]] = 1;
        convars.push([kv[0], kv[1]]);
      });
      if (u.row.kind === "tweak" && u.lines.length) {
        var v = u.row.variants.filter(function (x) { return x.id === u.state; })[0];
        if (!v && exact(u.row, u.state) !== null) {
          // An exact value: the lines came from the variant nearest it, or from the base.
          var key = u.row.range.key;
          v = u.row.variants.filter(function (x) {
            return x.lines.length === u.lines.length && x.lines.every(function (kv) {
              return kv[0] === key || u.lines.some(function (l) { return l[0] === kv[0] && sameValue(l[1], kv[1]); });
            });
          })[0];
        }
        if (v) addSource(v.source);
      }
      if (u.row.kind === "complock" && m.complock) addSource(sourceOf(m.complock.config));
    });
    var licences = [];
    sources.forEach(function (s) { if (licences.indexOf(s.license) === -1) licences.push(s.license); });
    var names = sources.map(function (s) { return s.name + " by " + s.author; });
    var config = {
      id: PACK_ID,
      name: "Sigil pack",
      author: "you",
      note: "Built in Pack mode from " + listText(sources.map(function (s) { return s.name; })) + ".",
      testing: false,
      source: { name: "Sigil pack", url: SITE, license: listText(licences) },
      credit: listText(names),
      link: SITE,
      version: "1",
      commit: hash(JSON.stringify(convars) + "|" + base.id),
      date: "",
      group: base.group,
      quality: base.quality,
      convars: convars,
      optIns: [],
      sectionOps: base.sectionOps || [],
      held: [],
      ignored: [],
      unknown: [],
      video: base.video || [],
      featured: false,
      pack: true
    };
    return { config: config, base: base, pristine: false, rows: used, sources: sources };
  }

  function listText(items) {
    if (items.length <= 1) return items.join("");
    return items.slice(0, -1).join(", ") + " and " + items[items.length - 1];
  }

  // A short, stable hex name for a pack (the gameinfo.gi marker's file part): FNV-1a, 32 bits.
  function hash(text) {
    var h = 0x811c9dc5;
    for (var i = 0; i < text.length; i++) {
      h ^= text.charCodeAt(i);
      h = Math.imul(h, 0x01000193) >>> 0;
    }
    return ("0000000" + h.toString(16)).slice(-8);
  }

  // ------------------------------------------------------------------ the estimate

  function pct(v) {
    var m = /^([+−-]?)(\d+(?:\.\d+)?)%$/.exec(String(v || "").replace(/^±/, ""));
    return m ? (m[1] && m[1] !== "+" ? -1 : 1) * Number(m[2]) / 100 : 0;
  }
  function measured(v) { return v != null && /\d/.test(String(v)); }

  // The frame rate gain over the game without mods, as CompLock's own Pack Builder estimates it
  // from its measurements: its gameinfo.gi and HUD++ (each over the stock one) times every option
  // that is on (each measured over those two), with the options' part raised towards CompLock's
  // scale the more of them are on, because they overlap. Only for a pack on CompLock's
  // gameinfo.gi with HUD++: CompLock measured nothing else. Rows without a measurement are listed
  // as not counted. Returns { avg, low, counted: [row], left: [row] } or { none: reason }.
  function estimate(m, pack) {
    var cl = m.complock;
    if (!cl || !cl.bench) return { none: "nodata" };
    if (pack.base !== cl.config.id) return { none: "base" };
    var hud = rowById(m, "cl-hud");
    var res = compose(m, pack);
    var stateOfRow = {};
    res.rows.forEach(function (u) { stateOfRow[u.row.id] = u.state; });
    if (!hud || stateOfRow[hud.id] === "0") return { none: "hud" };
    var base = { avg: 1, low: 1 }, more = { avg: 1, low: 1 };
    var count = 0;
    var times = function (into, b, by) {
      var changed = false;
      ["avg", "low"].forEach(function (k) {
        var est = b["est" + k.charAt(0).toUpperCase() + k.slice(1)];
        var f = (1 + pct(est != null ? est : b[k])) / (by ? 1 + pct(by[k]) : 1);
        into[k] *= f;
        changed = changed || f !== 1;
      });
      return changed;
    };
    times(base, cl.bench.gameinfo);
    times(base, hud.bench);
    var counted = [hud], left = [];
    // The damage numbers picked, against HUD++'s default.
    var dflt = hud.choice.filter(function (c) { return c.isDefault; })[0];
    var pick = hud.choice.filter(function (c) { return c.id === stateOfRow[hud.id]; })[0] || dflt;
    // CompLock measured the damage numbers against vanilla's: a choice without a number is that
    // baseline, so it counts as no gain.
    var zero = { avg: "+0%", low: "+0%" };
    if (pick && dflt && times(more, pick.bench || zero, dflt.bench || zero)) count++;
    res.rows.forEach(function (u) {
      var r = u.row;
      if (r === hud) return;
      if (r.kind === "complock") {
        if (u.state === "0") return;
        var c = r.choice.filter(function (x) { return x.id === u.state; })[0];
        var b = c && c.bench ? c.bench : r.bench;
        if (!b || !(measured(b.avg) || measured(b.low))) { left.push(r); return; }
        if (c && c.bench) b = { avg: c.bench.avg, low: c.bench.low };
        if (times(more, b)) count++;
        counted.push(r);
        return;
      }
      // A community row that changes CompLock's gameinfo.gi: nobody measured it.
      if (u.lines) left.push(r);
    });
    var s = cl.bench.scale;
    var t = s && s.n > 1 ? Math.min(1, Math.max(0, count - 1) / (s.n - 1)) : 0;
    var pow = function (k) { return s ? 1 + (s[k] - 1) * t : 1; };
    return {
      avg: base.avg * Math.pow(more.avg, pow("avg")) - 1,
      low: base.low * Math.pow(more.low, pow("low")) - 1,
      counted: counted,
      left: left
    };
  }

  // The gain for any pack. A pack CompLock measured (its gameinfo.gi, HUD++ and only measured
  // rows) gets CompLock's own figure (estimate above, est: false). Any other pack is estimated from
  // the same measurements (est: true): the share of CompLock's gameinfo.gi settings the pack also
  // writes scales the gameinfo.gi gain, and every measured CompLock row that is on (or whose lines
  // the config already writes) multiplies in as on CompLock's builder. Settings CompLock never
  // measured add nothing. Returns { avg, low, est, shared, total } or { none } without CompLock.
  function gain(m, pack) {
    var cl = m.complock;
    if (!cl || !cl.bench || !cl.config) return { none: "nodata" };
    var keys = valuesOf(cl.config).map(function (kv) { return kv[0]; });
    var exactGain = estimate(m, pack);
    if (!pack.skip && !exactGain.none && !exactGain.left.length) return { avg: exactGain.avg, low: exactGain.low, est: false, shared: keys.length, total: keys.length };
    var res = compose(m, pack), have = {};
    valuesOf(res.config).forEach(function (kv) { have[kv[0]] = kv[1]; });
    var shared = keys.filter(function (k) { return has(have, k); }).length;
    var share = keys.length ? shared / keys.length : 0;
    var gi = cl.bench.gameinfo;
    var base = { avg: 1 + pct(gi.avg) * share, low: 1 + pct(gi.low) * share }, more = { avg: 1, low: 1 }, count = 0;
    var num = function (b, k) { var e = b["est" + k.charAt(0).toUpperCase() + k.slice(1)]; return 1 + pct(e != null ? e : b[k]); };
    var zero = { avg: "+0%", low: "+0%" };
    res.rows.forEach(function (u) {
      var r = u.row;
      if (r.kind !== "complock") return;
      var on = u.state !== "0" || (r.lines.length > 0 && r.lines.every(function (kv) { return has(have, kv[0]) && sameValue(have[kv[0]], kv[1]); }));
      if (!on || !r.bench) return;
      var c = r.choice.filter(function (x) { return x.id === u.state; })[0];
      if (r.cid === "hud") {
        base.avg *= num(r.bench, "avg");
        base.low *= num(r.bench, "low");
        var d = r.choice.filter(function (x) { return x.isDefault; })[0];
        var pick = c || d;
        var fa = num((pick && pick.bench) || zero, "avg") / num((d && d.bench) || zero, "avg");
        var fl = num((pick && pick.bench) || zero, "low") / num((d && d.bench) || zero, "low");
        more.avg *= fa;
        more.low *= fl;
        if (fa !== 1 || fl !== 1) count++;
        return;
      }
      var b = c && c.bench ? c.bench : r.bench, a = num(b, "avg"), lo = num(b, "low");
      more.avg *= a;
      more.low *= lo;
      if (a !== 1 || lo !== 1) count++;
    });
    var s = cl.bench.scale;
    var t = s && s.n > 1 ? Math.min(1, Math.max(0, count - 1) / (s.n - 1)) : 0;
    var pow = function (k) { return s ? 1 + (s[k] - 1) * t : 1; };
    return { avg: base.avg * Math.pow(more.avg, pow("avg")) - 1, low: base.low * Math.pow(more.low, pow("low")) - 1, est: true, shared: shared, total: keys.length };
  }

  // The most a pack on CompLock's gameinfo.gi can reach (every CompLock row on, its last choice):
  // the full width of the page's meter.
  function maxGain(m) {
    if (!m.complock) return 0;
    var all = {};
    m.rows.forEach(function (r) { if (r.kind === "complock") all[r.id] = r.choice.length ? r.choice[r.choice.length - 1].id : "1"; });
    var g = gain(m, { base: m.complock.config.id, rows: all });
    return g.none ? 0 : g.avg;
  }

  function signed(x) { return (x < 0 ? "−" : "+") + (Math.abs(x) * 100).toFixed(1) + "%"; }

  // ------------------------------------------------------------------ the share link

  // The part of a pack a link carries: { b: base id unless the default, r: { row: state } for rows
  // that differ from their default }. Empty object for the default pack.
  function encode(m, pack) {
    var o = {};
    var base = m.configs[pack.base] ? pack.base : m.base.default;
    if (base !== m.base.default) o.b = base;
    var r = {};
    m.rows.forEach(function (row) {
      var st = stateOf(m, { base: base, rows: pack.rows }, row);
      if (st !== defaultState(m, m.configs[base], row)) r[row.id] = st;
    });
    if (Object.keys(r).length) o.r = r;
    return o;
  }

  // A link's pack, from someone else's text: only a base the page has and states the rows offer
  // are taken. Returns { pack, dropped: [text] }.
  function decode(m, o) {
    var dropped = [];
    var pack = { base: m.base.default, rows: {} };
    if (!o || typeof o !== "object") return { pack: pack, dropped: dropped };
    if (typeof o.b === "string") {
      if (has(m.configs, o.b)) pack.base = o.b;
      else dropped.push("pack: gameinfo.gi " + String(o.b).slice(0, 40));
    }
    var base = m.configs[pack.base];
    if (o.r && typeof o.r === "object") {
      Object.keys(o.r).forEach(function (id) {
        var row = rowById(m, id);
        var v = String(o.r[id]);
        if (row && valid(m, base, row, v)) pack.rows[id] = v;
        else dropped.push("pack: " + String(id).slice(0, 40));
      });
    }
    return { pack: pack, dropped: dropped };
  }

  // ------------------------------------------------------------------ the summary

  // What the pack holds, for "Your pack": { on: [{ row, state, label }], mods: [{ row, label, pak }], lines,
  // settings }. `label` is the variant's or choice's name, "" for a plain row.
  function summary(m, pack) {
    var res = compose(m, pack);
    var on = [], mods = [];
    res.rows.forEach(function (u) {
      var r = u.row;
      if (u.state === "0") return;
      var label = "";
      if (r.kind === "complock") {
        var c = r.choice.filter(function (x) { return x.id === u.state; })[0];
        label = c ? c.label : "";
        // pak: { file, size }, CompLock's name for the download and its size.
        if (r.mod) mods.push({ row: r, label: label, pak: (c && c.pak) || r.pak });
      } else if (u.state === "base") label = "As " + res.base.name + " has it";
      else if (exact(r, u.state) !== null) label = u.state.slice(1);
      else {
        var v = r.variants.filter(function (x) { return x.id === u.state; })[0];
        label = v && v.label ? v.label : "";
      }
      on.push({ row: r, state: u.state, label: label });
    });
    return { on: on, mods: mods, settings: valuesOf(res.config).length, config: res.config, base: res.base, pristine: res.pristine, sources: res.sources };
  }

  var api = {
    PACK_ID: PACK_ID,
    model: model,
    rowsOf: rowsOf,
    owners: owners,
    valuesOf: valuesOf,
    defaultState: defaultState,
    stateOf: stateOf,
    compose: compose,
    estimate: estimate,
    gain: gain,
    maxGain: maxGain,
    exact: exact,
    exactState: exactState,
    signed: signed,
    pct: pct,
    encode: encode,
    decode: decode,
    summary: summary,
    rowById: rowById,
    baseLines: baseLines,
    hash: hash
  };
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  else root.SigilPack = api;
})(typeof window !== "undefined" ? window : this);
