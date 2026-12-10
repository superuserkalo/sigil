// The Server tab of sigilmods.app/deadlock-config: a server.cfg and the way to start a Deadlock
// server with Deadworks (deadworks.net), on Windows or with Docker. Same launch line and value
// rules as Sigil's Host tab (deadlock_core::host::config). Nothing here is in the share link:
// passwords stay on this page. RCON is off unless asked for, and then gets a strong random
// password from the browser's own generator; there is never a default one.
(function () {
  "use strict";

  var B = window.SigilBuilder;
  if (!B) return;
  var h = B.h;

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
    var lines = ["// Built at https://sigilmods.app/deadlock-config (Server tab)", "// Sigil can host it for you: https://sigilmods.app",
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
      "# Built at https://sigilmods.app/deadlock-config (Server tab). Copy to .env beside compose.yaml.",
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

  function render(mount) {
    var bad = problems();
    var rules = RULES.filter(function (r) { var f = B.fact(r[0]); return f && f.flags.indexOf("cheat") === -1; }).map(function (r) {
      var f = B.fact(r[0]);
      var on = Object.prototype.hasOwnProperty.call(S.rules, r[0]) ? S.rules[r[0]] : /^(1|true)$/i.test(f.d);
      return '<label class="cb-switch cb-switch--block"><input type="checkbox" data-srv-rule="' + h(r[0]) + '"' + (on ? " checked" : "") + "> " + h(r[1]) +
        ' <button type="button" class="cb-key" data-key="' + h(r[0]) + '">' + h(r[0]) + "</button></label>";
    }).join("");
    var connect = connectLine();
    mount.innerHTML =
      '<p class="cb-file__fine cb-set-note">Deadlock servers run on <a class="textlink" href="https://deadworks.net" rel="noopener">Deadworks</a>. Sigil\'s Host tab installs it, the server files and the firewall rules, and lets friends join through Steam without port forwarding.</p>' +
      '<div class="cb-srv">' +
      '<label class="cb-field"><span>Runs on</span><select class="cb-input" data-srv="how"><option value="windows"' + (S.how === "windows" ? " selected" : "") + '>Windows (deadworks.exe)</option><option value="docker"' + (S.how === "docker" ? " selected" : "") + ">Linux with Docker</option></select></label>" +
      '<label class="cb-field"><span>Server name</span><input class="cb-input" data-srv="name" maxlength="64" value="' + h(S.name) + '" autocomplete="off"></label>' +
      '<label class="cb-field"><span>Map</span><input class="cb-input" data-srv="map" value="' + h(S.map) + '" autocomplete="off" spellcheck="false"></label>' +
      '<label class="cb-field"><span>Port</span><input class="cb-input" data-srv="port" inputmode="numeric" placeholder="' + (S.how === "docker" ? "27015" : "27067") + '" value="' + h(S.port) + '"></label>' +
      '<div class="cb-field"><label for="srv-pass">Join password (empty for none)</label><span class="cb-srv__pw"><input id="srv-pass" class="cb-input cb-input--val" data-srv="password" maxlength="64" value="' + h(S.password) + '" autocomplete="off" spellcheck="false">' +
      '<button type="button" class="cb-link" data-srv-random="password">Random</button></span></div>' +
      '<label class="cb-field"><span>Your address (connect line only)</span><input class="cb-input" data-srv="address" placeholder="203.0.113.10" value="' + h(S.address) + '" autocomplete="off" spellcheck="false"></label>' +
      "</div>" +
      '<fieldset class="cb-fs cb-fs--set"><legend>Remote console (RCON)</legend>' +
      '<label class="cb-switch cb-switch--block"><input type="checkbox" data-srv-rcon' + (S.rcon ? " checked" : "") + "> Allow remote console tools</label>" +
      (S.rcon ? '<p class="cb-srv__pw"><code>' + h(S.rconPassword) + '</code><button type="button" class="cb-link" data-srv-random="rcon">New password</button></p>' +
        '<p class="cb-file__fine">A 24-character password made in your browser. Off, the server has no RCON password and its console still works on the machine itself.</p>' : "") +
      "</fieldset>" +
      (rules ? '<fieldset class="cb-fs cb-fs--set"><legend>Game rules</legend>' + rules +
        '<p class="cb-file__fine">Cheat-protected settings (sv_cheats and the like) are reset when the map loads, so type them into the server console instead.</p></fieldset>' : "") +
      (bad.length ? '<p class="cb-file__status is-bad">' + h(bad.join(" ")) + "</p>" :
        '<div class="cb-srv__out">' +
        '<h3 class="cb-sub">server.cfg</h3><pre class="cb-pre"><code>' + h(serverCfg()) + "</code></pre>" +
        '<p class="cb-acts"><button type="button" class="btn btn--small" data-srv-dl="cfg">Download server.cfg</button></p>' +
        '<p class="cb-file__where">' + (S.how === "docker" ? "Put it in <code>./configs/server.cfg</code> beside compose.yaml; Deadworks runs it on every start." :
          "Put it in <code>&lt;server folder&gt;/game/citadel/cfg/server.cfg</code>.") + "</p>" +
        (S.how === "docker"
          ? '<h3 class="cb-sub">.env</h3><pre class="cb-pre"><code>' + h(envFile()) + '</code></pre><p class="cb-acts"><button type="button" class="btn btn--small cb-btn2" data-srv-dl="env">Download .env</button></p>' +
            '<p class="cb-file__where">Then <code>docker compose up -d</code> with Deadworks\' compose.yaml.</p>'
          : '<h3 class="cb-sub">Start it</h3><pre class="cb-pre"><code>' + h(windowsLine()) + '</code></pre><p class="cb-acts"><button type="button" class="cb-link" data-srv-copy="line">Copy</button></p>' +
            '<p class="cb-file__where">Run it from Deadworks\' folder. Friends need ports ' + h(port()) + " (UDP and TCP) open to reach it.</p>") +
        (connect ? '<h3 class="cb-sub">Connect line for friends</h3><pre class="cb-pre"><code>' + h(connect) + '</code></pre><p class="cb-acts"><button type="button" class="cb-link" data-srv-copy="connect">Copy</button></p>' : "") +
        "</div>");
  }

  function wire(mount) {
    var again = function () {
      var id = document.activeElement && document.activeElement.getAttribute && document.activeElement.getAttribute("data-srv");
      var pos = id && document.activeElement.selectionStart;
      render(mount);
      if (id) {
        var el = B.$('[data-srv="' + id + '"]', mount);
        if (el) { el.focus(); try { el.setSelectionRange(pos, pos); } catch (_) { /* a select has no caret */ } }
      }
      S.used = true;
      B.refreshBuild();
    };
    mount.addEventListener("input", function (e) {
      var t = e.target;
      if (t.hasAttribute("data-srv") && t.tagName === "INPUT") { S[t.getAttribute("data-srv")] = t.value; again(); }
    });
    mount.addEventListener("change", function (e) {
      var t = e.target;
      if (t.matches('select[data-srv]')) { S[t.getAttribute("data-srv")] = t.value; again(); }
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
  B.addFile(function () {
    if (!S.used || problems().length) return "";
    return '<section class="cb-file" aria-labelledby="f-srv"><h3 id="f-srv" class="cb-file__name">server.cfg' + (S.how === "docker" ? " and .env" : "") + "</h3>" +
      '<p class="cb-file__what">' + h(S.name.trim()) + ", " + h(S.map) + ", port " + h(port()) + (S.rcon ? ", RCON on" : "") + "</p>" +
      '<p class="cb-file__where">On the Server tab.</p></section>';
  });
})();
