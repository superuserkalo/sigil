// Server mode of sigilmods.app/deadlock-config: a server.cfg and the way to start a Deadlock
// server with Deadworks (deadworks.net), on Windows or with Docker. Same launch line and value
// rules as Sigil's Host tab (deadlock_core::host::config). Nothing here is in the share link:
// passwords stay on this page. RCON is off unless asked for, and then gets a strong random
// password from the browser's own generator; there is never a default one.
(function () {
  "use strict";

  var B = window.SigilBuilder;
  if (!B) return;
  var h = B.h;
  var C = B.C;

  var S = { used: false, how: "windows", name: "Deadlock server", password: "", map: "dl_midtown", port: "", rcon: false,
    rconPassword: "", address: "", rules: {} };

  var RULES = [
    ["citadel_allow_duplicate_heroes", "Allow the same hero on both teams"],
    ["sv_logfile", "Write a log file"]
  ];

  // host::config::cfg_safe: a value the cfg or the command line can carry as typed.
  var cfgSafe = B.guard.cfgSafe;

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
    var lines = ["// Built at https://sigilmods.app/deadlock-config (Server)", "// Sigil can host it for you: https://sigilmods.app",
      'hostname "' + S.name.trim() + '"', 'sv_password "' + S.password + '"'];
    if (S.rcon && S.rconPassword && S.how === "windows") lines.push('rcon_password "' + S.rconPassword + '"');
    RULES.forEach(function (r) {
      var f = B.fact(r[0]);
      if (!f || !Object.prototype.hasOwnProperty.call(S.rules, r[0])) return;
      lines.push(r[0] + " " + (S.rules[r[0]] ? "true" : "false"));
    });
    lines.push('echo "Config built at sigilmods.app/deadlock-config"');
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
      "# Built at https://sigilmods.app/deadlock-config (Server). Copy to .env beside compose.yaml.",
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

  var linesOpen = {};

  function field(id, label, control, cls) {
    return '<div class="cb-field' + (cls ? " " + cls : "") + '"><label class="cb-label" for="' + id + '">' + h(label) + "</label>" + control + "</div>";
  }

  function out(id, title, what, where, text, acts) {
    return '<section class="cb-file" aria-labelledby="' + id + '"><header class="cb-file__head"><h3 class="cb-file__name" id="' + id + '">' + h(title) +
      '</h3><p class="cb-file__what">' + what + "</p></header>" + (where ? '<p class="cb-file__where">' + where + "</p>" : "") +
      '<p class="cb-acts">' + acts + "</p>" +
      '<details class="ctl-disc cb-file__lines" data-srv-lines="' + id + '"' + (linesOpen[id] ? " open" : "") + '><summary id="' + id + '-lines"><span class="ctl-disc__label">Show lines</span><span class="ctl-disc__n">' +
      text.trim().split("\n").length + '</span></summary><div class="ctl-disc__body"><pre class="cb-pre cb-pre--lines" tabindex="0" aria-label="Lines in this file"><code>' + h(text) + "</code></pre></div></details></section>";
  }

  function line(id, title, what, text, copyKey) {
    return '<section class="cb-file" aria-labelledby="' + id + '"><header class="cb-file__head"><h3 class="cb-file__name" id="' + id + '">' + h(title) +
      '</h3><p class="cb-file__what">' + what + '</p></header><pre class="cb-pre"><code>' + h(text) + "</code></pre>" +
      '<p class="cb-acts"><button type="button" class="cb-btn" id="' + id + '-copy" data-srv-copy="' + copyKey + '">Copy</button></p></section>';
  }

  function render(mount) {
    var bad = problems();
    var rules = RULES.filter(function (r) { var f = B.fact(r[0]); return f && f.flags.indexOf("cheat") === -1; }).map(function (r) {
      var f = B.fact(r[0]);
      var on = Object.prototype.hasOwnProperty.call(S.rules, r[0]) ? S.rules[r[0]] : /^(1|true)$/i.test(f.d);
      return '<div class="cb-rule">' + C.html.check(r[1], { id: "srv-rule-" + B.domId(r[0]), checked: on, attrs: { "data-srv-rule": r[0] } }) +
        '<button type="button" class="cb-key" id="srv-rule-' + h(B.domId(r[0])) + '-tip" data-key="' + h(r[0]) + '" title="' + h(r[0]) + '">' + h(r[0]) + "</button></div>";
    }).join("");
    var connect = connectLine();
    var docker = S.how === "docker";
    var html =
      '<div class="cb-form">' +
      '<div class="cb-field cb-field--seg cb-field--wide"><span class="cb-label" id="srv-how-l">Runs on</span>' +
      C.html.seg([["windows", "Windows"], ["docker", "Linux with Docker"]], { name: "srv-how", value: S.how, labelledby: "srv-how-l", attrs: { "data-srv": "how" } }) + "</div>" +
      field("srv-name", "Server name", '<input class="ctl-input" id="srv-name" data-srv="name" maxlength="64" value="' + h(S.name) + '" autocomplete="off">') +
      field("srv-map", "Map", '<input class="ctl-input cb-mono" id="srv-map" data-srv="map" value="' + h(S.map) + '" autocomplete="off" spellcheck="false">') +
      field("srv-port", "Port", '<input class="ctl-input cb-mono" id="srv-port" data-srv="port" inputmode="numeric" placeholder="' + (docker ? "27015" : "27067") + '" value="' + h(S.port) + '">') +
      field("srv-pass", "Join password", '<span class="cb-inline"><input class="ctl-input cb-mono" id="srv-pass" data-srv="password" maxlength="64" placeholder="None" value="' + h(S.password) +
        '" autocomplete="off" spellcheck="false"><button type="button" class="cb-btn" id="srv-pass-random" data-srv-random="password">Random</button></span>') +
      field("srv-address", "Your address", '<input class="ctl-input cb-mono" id="srv-address" data-srv="address" placeholder="203.0.113.10" value="' + h(S.address) + '" autocomplete="off" spellcheck="false" aria-describedby="srv-address-note">' +
        '<span class="cb-note" id="srv-address-note">Only for the connect line.</span>') +
      "</div>" +
      '<fieldset class="cb-fs"><legend>Remote console (RCON)</legend>' +
      C.html.toggle("Allow remote console tools", { id: "srv-rcon", checked: S.rcon, attrs: { "data-srv-rcon": true } }) +
      (S.rcon ? '<p class="cb-inline"><code class="cb-secret">' + h(S.rconPassword) + '</code><button type="button" class="cb-btn" id="srv-rcon-new" data-srv-random="rcon">New password</button></p>' +
        '<p class="cb-note">24 characters, made in your browser.</p>' : '<p class="cb-note">Off: no RCON password. The console still works on the machine itself.</p>') +
      "</fieldset>" +
      (rules ? '<fieldset class="cb-fs"><legend>Game rules</legend>' + rules +
        '<p class="cb-note">Cheat-protected settings reset when the map loads: type those into the server console.</p></fieldset>' : "");
    if (bad.length) html += '<p class="cb-file__status is-bad" role="status">' + h(bad.join(" ")) + "</p>";
    else {
      html += '<div class="cb-files">' +
        out("srv-cfg", "server.cfg", h(S.name.trim()) + ", " + h(S.map) + ", port " + h(port()) + (S.rcon ? ", RCON on" : ""),
          docker ? "Goes in <code>./configs/</code> beside compose.yaml. Deadworks runs it on every start." : "Goes in <code>&lt;server folder&gt;/game/citadel/cfg/</code>.",
          serverCfg(), '<button type="button" class="btn btn--small" id="srv-dl-cfg" data-srv-dl="cfg">Download server.cfg</button>') +
        (docker
          ? out("srv-env", ".env", 'Then <code>docker compose up -d</code> with <a class="cb-link" href="https://deadworks.net" rel="noopener">Deadworks</a>\' compose.yaml.', "",
              envFile(), '<button type="button" class="cb-btn" id="srv-dl-env" data-srv-dl="env">Download .env</button>')
          : line("srv-start", "Start line", 'Run it from the <a class="cb-link" href="https://deadworks.net" rel="noopener">Deadworks</a> folder. Friends need port ' + h(port()) + " (UDP and TCP) open.", windowsLine(), "line")) +
        (connect ? line("srv-connect", "Connect line", "For friends: Deadlock's console, F7.", connect, "connect") : "") +
        "</div>";
    }
    B.redraw(function () { mount.innerHTML = html; });
  }

  function wire(mount) {
    var again = function () { render(mount); S.used = true; };
    mount.addEventListener("click", function (e) {
      var summary = e.target.closest("summary");
      var details = summary && summary.parentNode;
      if (details && details.hasAttribute("data-srv-lines")) setTimeout(function () { linesOpen[details.getAttribute("data-srv-lines")] = details.open; }, 0);
    });
    mount.addEventListener("input", function (e) {
      var t = e.target;
      if (t.hasAttribute("data-srv") && t.tagName === "INPUT" && t.type !== "radio") { S[t.getAttribute("data-srv")] = t.value; again(); }
    });
    mount.addEventListener("change", function (e) {
      var t = e.target;
      if (t.matches('[data-srv="how"]')) { S.how = t.value; again(); }
      else if (t.hasAttribute("data-srv-rcon")) {
        S.rcon = t.checked;
        if (S.rcon && !S.rconPassword) S.rconPassword = randomPassword(24);
        again();
      } else if (t.hasAttribute("data-srv-rule")) { S.rules[t.getAttribute("data-srv-rule")] = t.checked; again(); }
    });
    mount.addEventListener("click", function (e) {
      var t = e.target.closest("button");
      if (!t) return;
      var r = t.getAttribute("data-srv-random");
      if (r === "password") { S.password = randomPassword(12); again(); }
      else if (r === "rcon") { S.rconPassword = randomPassword(24); again(); }
      // Nothing is written while a value is refused.
      if (problems().length) return;
      var dl = t.getAttribute("data-srv-dl");
      if (dl === "cfg") B.download("server.cfg", serverCfg());
      else if (dl === "env") B.download(".env", envFile());
      var cp = t.getAttribute("data-srv-copy");
      if (cp === "line") B.copy(windowsLine(), t);
      else if (cp === "connect") B.copy(connectLine(), t);
    });
  }

  var wired = false;
  B.register("server", {
    render: function (mount) {
      render(mount);
      if (!wired) { wire(mount); wired = true; }
    }
  });
})();
