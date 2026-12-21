// sigilmods.app/server-hosting: a server.cfg and the way to start a Deadlock server with Deadworks
// (deadworks.net), on Windows or with Docker. It was the Server mode of /deadlock-config. Same launch line and value
// rules as Sigil's Host tab (deadlock_core::host::config). Nothing here is in the share link:
// passwords stay on this page. RCON is off unless asked for, and then gets a strong random
// password from the browser's own generator; there is never a default one.
(function () {
  "use strict";

  var U = window.SigilUI, G = window.SigilGuard;
  var mount = document.querySelector('[data-mount="server"]');
  if (!U || !G || !mount) return;
  var h = U.esc;
  var convars = {};
  function fact(key) {
    var f = convars[key];
    return f ? { d: f[0], flags: f[4] ? f[4].split(" ") : [] } : null;
  }
  function download(name, text) {
    var url = URL.createObjectURL(new Blob([text], { type: "application/octet-stream" }));
    var a = document.createElement("a");
    a.href = url;
    a.download = name;
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(function () { URL.revokeObjectURL(url); }, 60000);
  }
  function copy(text, button) {
    var done = function () { var l = button.textContent; button.textContent = "Copied"; setTimeout(function () { button.textContent = l; }, 1400); };
    if (navigator.clipboard && window.isSecureContext) navigator.clipboard.writeText(text).then(done, function () {});
  }

  var S = { used: false, how: "windows", name: "Deadlock server", password: "", map: "dl_midtown", port: "", rcon: false,
    rconPassword: "", address: "", rules: {} };

  var RULES = [
    ["citadel_allow_duplicate_heroes", "Allow the same hero on both teams"],
    ["sv_logfile", "Write a log file"]
  ];

  // host::config::cfg_safe: a value the cfg or the command line can carry as typed.
  var cfgSafe = G.cfgSafe;

  function randomPassword(n) {
    var alphabet = "ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789";
    var out = "";
    var bytes = new Uint8Array(n * 2);
    while (out.length < n) {
      crypto.getRandomValues(bytes);
      for (var i = 0; i < bytes.length && out.length < n; i++) {
        // Rejection sampling keeps every character equally likely.
        if (bytes[i] < 256 - (256 % alphabet.length)) out += alphabet[bytes[i] % alphabet.length];
      }
    }
    return out;
  }

  function port() { return S.port || (S.how === "docker" ? "27015" : "27067"); }

  function problems() {
    var out = [];
    var name = S.name.trim();
    if (!name || name.length > 64 || !cfgSafe(name)) out.push("Give the server a name of 1 to 64 characters, without quotes or semicolons.");
    if (!/^[A-Za-z0-9_]{1,64}$/.test(S.map)) out.push("A map name is letters, digits and underscores, like dl_midtown.");
    var p = Number(port());
    if (!/^\d+$/.test(port()) || p < 1024 || p > 65534) out.push("Pick a port from 1024 to 65534.");
    if (S.password.length > 64 || !cfgSafe(S.password) || / /.test(S.password)) out.push("The join password can have up to 64 characters, without spaces, quotes or semicolons.");
    return out;
  }

  function serverCfg() {
    var lines = ["// Built at https://sigilmods.app/server-hosting", "// Sigil can host it for you: https://sigilmods.app",
      'hostname "' + S.name.trim() + '"', 'sv_password "' + S.password + '"'];
    if (S.rcon && S.rconPassword && S.how === "windows") lines.push('rcon_password "' + S.rconPassword + '"');
    RULES.forEach(function (r) {
      var f = fact(r[0]);
      if (!f || !Object.prototype.hasOwnProperty.call(S.rules, r[0])) return;
      lines.push(r[0] + " " + (S.rules[r[0]] ? "true" : "false"));
    });
    lines.push('echo "Config built at sigilmods.app/server-hosting"');
    return lines.join("\n") + "\n";
  }

  // host::config::launch_args in direct mode (friends connect to your address and port).
  function windowsLine() {
    return "deadworks.exe -dedicated -console -dev -insecure -allow_no_lobby_connect +tv_citadel_auto_record 0 " +
      "+spec_replay_enable 0 +tv_enable 0 +citadel_upload_replay_enabled 0 +hostport " + port() + " +exec server.cfg +map " + S.map;
  }

  function envFile() {
    var q = function (v) { return /[\s#]/.test(v) ? '"' + v + '"' : v; };
    return [
      "# Built at https://sigilmods.app/server-hosting. Copy to .env beside compose.yaml.",
      "# A Steam account with Deadlock in its library downloads the game files. Leave the password",
      "# empty and run `docker compose run --rm deadworks login` once to sign in there instead.",
      "STEAM_USERNAME=",
      "STEAM_PASSWORD=",
      "SERVER_NAME=" + q(S.name.trim()),
      "SERVER_PORT=" + port(),
      "SERVER_MAP=" + S.map,
      "SERVER_PASSWORD=" + S.password,
      "# Empty: Deadworks makes a random one and `docker compose exec deadworks console` works without it.",
      "RCON_PASSWORD=" + (S.rcon ? S.rconPassword : ""),
      "EXTRA_ARGS=",
      ""
    ].join("\n");
  }

  function connectLine() {
    var addr = S.address.trim();
    if (!addr || !/^[A-Za-z0-9.:\-\[\]]{1,80}$/.test(addr)) return "";
    var line = "connect " + addr + ":" + port();
    if (S.password) line += "; password " + S.password;
    return line;
  }

  function field(id, label, input) {
    return '<label class="srv__f" for="' + id + '"><span class="srv__l">' + h(label) + "</span>" + input + "</label>";
  }
  function out(name, what, text, acts) {
    return '<div class="srv__out"><div class="srv__out-head">' + (/\./.test(name) ? "<code>" + h(name) + "</code>" : "<b>" + h(name) + "</b>") + "<span>" + what + "</span>" + acts + "</div><pre tabindex=\"0\">" + h(text) + "</pre></div>";
  }

  // Inputs keep their focus and caret: only the parts under them are drawn again.
  function render() {
    var docker = S.how === "docker";
    var rules = RULES.filter(function (r) { var f = fact(r[0]); return f && f.flags.indexOf("cheat") === -1; }).map(function (r) {
      var f = fact(r[0]);
      var on = Object.prototype.hasOwnProperty.call(S.rules, r[0]) ? S.rules[r[0]] : /^(1|true)$/i.test(f.d);
      return '<div class="rowx" data-on="' + (on ? 1 : 0) + '"><button class="rowx__hit" type="button" role="switch" aria-checked="' + on + '" data-srv-rule="' + h(r[0]) + '"><span class="rowx__txt"><span class="rowx__name">' + h(r[1]) +
        '</span><span class="rowx__line"><code>' + h(r[0]) + '</code></span></span><span class="sw" aria-hidden="true"></span></button></div>';
    }).join("");
    mount.innerHTML = '<div class="srv">' +
      U.seg([["windows", "Windows"], ["docker", "Linux with Docker"]], { label: "Runs on", value: S.how, attrs: " data-srv-how" }) +
      '<div class="srv__grid">' +
      field("srv-name", "Server name", '<input class="fld" id="srv-name" data-srv="name" maxlength="64" value="' + h(S.name) + '" autocomplete="off">') +
      field("srv-map", "Map", '<input class="fld fld--mono" id="srv-map" data-srv="map" value="' + h(S.map) + '" autocomplete="off" spellcheck="false">') +
      field("srv-port", "Port", '<input class="fld fld--mono" id="srv-port" data-srv="port" inputmode="numeric" placeholder="' + (docker ? "27015" : "27067") + '" value="' + h(S.port) + '">') +
      '<div class="srv__f"><label class="srv__l" for="srv-pass">Join password</label><span class="srv__inline"><input class="fld fld--mono" id="srv-pass" data-srv="password" maxlength="64" placeholder="None" value="' + h(S.password) +
        '" autocomplete="off" spellcheck="false"><button class="blk" type="button" data-srv-random="password">Random</button></span></div>' +
      field("srv-address", "Your address, for the connect line", '<input class="fld fld--mono" id="srv-address" data-srv="address" placeholder="203.0.113.10" value="' + h(S.address) + '" autocomplete="off" spellcheck="false">') +
      "</div>" +
      '<div class="rows">' +
      '<div class="rowx" data-on="' + (S.rcon ? 1 : 0) + '"><button class="rowx__hit" type="button" role="switch" aria-checked="' + S.rcon + '" data-srv-rcon><span class="rowx__txt"><span class="rowx__name">Remote console (RCON)</span></span><span class="sw" aria-hidden="true"></span></button></div>' +
      rules + "</div>" +
      '<div class="srv" data-srv-out aria-live="polite"></div></div>';
    renderOut();
  }
  function renderOut() {
    var box = mount.querySelector("[data-srv-out]");
    if (!box) return;
    var bad = problems();
    if (bad.length) { box.innerHTML = '<p class="file__status is-bad" role="status">' + h(bad.join(" ")) + "</p>"; return; }
    var docker = S.how === "docker";
    var connect = connectLine();
    box.innerHTML =
      (S.rcon ? '<div class="srv__out"><div class="srv__out-head"><code>rcon_password</code><span>24 random characters</span><button class="blk blk--sm" type="button" data-srv-random="rcon">New</button></div><pre>' + h(S.rconPassword) + "</pre></div>" : "") +
      out("server.cfg", docker ? "In <code>./configs/</code> beside compose.yaml" : "In <code>game/citadel/cfg/</code> of the server", serverCfg(), '<button class="blk blk--sm" type="button" data-srv-dl="cfg">Download</button>') +
      (docker
        ? out(".env", 'Beside <a href="https://deadworks.net" target="_blank" rel="noopener">Deadworks</a>\' compose.yaml, then <code>docker compose up -d</code>', envFile(), '<button class="blk blk--sm" type="button" data-srv-dl="env">Download</button>')
        : out("Start line", 'From the <a href="https://deadworks.net" target="_blank" rel="noopener">Deadworks</a> folder. Port ' + h(port()) + " UDP and TCP open", windowsLine(), '<button class="blk blk--sm" type="button" data-srv-copy="line">Copy</button>')) +
      (connect ? out("Connect line", "Deadlock's console, F7", connect, '<button class="blk blk--sm" type="button" data-srv-copy="connect">Copy</button>') : "");
  }

  mount.addEventListener("input", function (e) {
    var t = e.target;
    if (t.hasAttribute("data-srv")) { S[t.getAttribute("data-srv")] = t.value; renderOut(); }
  });
  mount.addEventListener("click", function (e) {
    var t = e.target.closest("button");
    if (!t) return;
    if (t.matches("[data-srv-how] > .sg__b")) { S.how = t.getAttribute("data-v"); render(); return; }
    if (t.hasAttribute("data-srv-rcon")) {
      S.rcon = !S.rcon;
      if (S.rcon && !S.rconPassword) S.rconPassword = randomPassword(24);
      render();
      return;
    }
    if (t.hasAttribute("data-srv-rule")) {
      var k = t.getAttribute("data-srv-rule"), f = fact(k);
      var on = Object.prototype.hasOwnProperty.call(S.rules, k) ? S.rules[k] : /^(1|true)$/i.test(f.d);
      S.rules[k] = !on;
      render();
      return;
    }
    var r = t.getAttribute("data-srv-random");
    if (r === "password") { S.password = randomPassword(12); render(); return; }
    if (r === "rcon") { S.rconPassword = randomPassword(24); renderOut(); return; }
    // Nothing is written while a value is refused.
    if (problems().length) return;
    var dl = t.getAttribute("data-srv-dl");
    if (dl === "cfg") download("server.cfg", serverCfg());
    else if (dl === "env") download(".env", envFile());
    var cp = t.getAttribute("data-srv-copy");
    if (cp === "line") copy(windowsLine(), t);
    else if (cp === "connect") copy(connectLine(), t);
  });

  render();
  fetch("/data/configs/convars.json", { credentials: "omit" }).then(function (r) { return r.json(); })
    .then(function (d) { convars = d.convars || {}; render(); }).catch(function () {});
})();
