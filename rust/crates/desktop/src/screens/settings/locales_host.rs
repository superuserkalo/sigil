//! German for the Host tab (Servers > Host, ADR 0015). Kept apart from the other tables so no two
//! agents edit one file; declared in `screens/servers_host/mod.rs` and chained into `i18n`'s
//! maps. The duplicate and routed-file checks for these strings live in this file's tests.

pub const DE: &[(&str, &str)] = &[
    // BEGIN TABLE
    ("Joins when the downloads finish.", "Tritt bei, wenn die Downloads fertig sind."),
    ("Checking the files with GameBanana", "Prüfe die Dateien bei GameBanana"),
    ("Waiting for your game to host the map", "Warte, bis dein Spiel die Karte hostet"),
    ("No plugins in the in-game host.", "Keine Plugins im Host im Spiel."),
    ("Finish setup", "Einrichtung abschließen"),
    ("Sigil's pinned release is {}.", "Sigils festgelegte Version ist {}."),
    ("Deadworks was not installed by Sigil", "Deadworks wurde nicht von Sigil installiert"),
    ("Deadworks {} is in the server folder", "Deadworks {} liegt im Serverordner"),
    ("Server build {}, game build {}. Friends on the new build cannot join.", "Server-Build {}, Spiel-Build {}. Freunde mit dem neuen Build können nicht beitreten."),
    ("Server files are older than the game", "Die Serverdateien sind älter als das Spiel"),
    ("Host", "Hosten"),
    ("Check again", "Erneut prüfen"),
    ("Windows 10 or 11, 64-bit", "Windows 10 oder 11, 64 Bit"),
    (
        "About 35 GB of free space for the server files",
        "Etwa 35 GB freier Speicher für die Serverdateien",
    ),
    (
        "The .NET 10 runtime (x64) from Microsoft",
        "Die .NET-10-Laufzeit (x64) von Microsoft",
    ),
    (
        "A Steam account that owns Deadlock, signed in inside SteamCMD's own window",
        "Ein Steam-Konto, das Deadlock besitzt, angemeldet in SteamCMDs eigenem Fenster",
    ),
    ("Hosting needs Windows", "Hosten braucht Windows"),
    ("What hosting needs", "Was Hosten braucht"),
    ("Open the Deadworks guide", "Deadworks-Anleitung öffnen"),
    (
        "The page could not be opened: {}",
        "Die Seite konnte nicht geöffnet werden: {}",
    ),
    ("Checking this PC", "Dieser PC wird geprüft"),
    ("{} of {} done", "{} von {} erledigt"),
    ("{} free · needs {}", "{} frei · braucht {}"),
    (
        "Only {} free here. The server files need about {}: pick a folder on a drive with more room.",
        "Nur {} frei. Die Serverdateien brauchen etwa {}: wähle einen Ordner auf einem Laufwerk mit mehr Platz.",
    ),
    (
        "Free space could not be read.",
        "Der freie Speicher konnte nicht gelesen werden.",
    ),
    ("Server folder", "Serverordner"),
    (".NET 10 runtime", ".NET-10-Laufzeit"),
    ("Found {}.", "{} gefunden."),
    ("Get .NET 10", ".NET 10 holen"),
    ("SteamCMD", "SteamCMD"),
    (
        "Downloading SteamCMD from Valve...",
        "SteamCMD wird von Valve geladen...",
    ),
    ("4 MB", "4 MB"),
    ("Install SteamCMD", "SteamCMD installieren"),
    ("Sign in in the SteamCMD window. Close it when the download is done.", "Melde dich im SteamCMD-Fenster an. Schließe es, wenn der Download fertig ist."),
    ("Server files", "Serverdateien"),
    ("Build {}, app 1422450.", "Build {}, App 1422450."),
    ("Needs SteamCMD", "Braucht SteamCMD"),
    ("Not downloaded · 35 GB", "Nicht heruntergeladen · 35 GB"),
    ("Deadworks", "Deadworks"),
    (
        "Downloading Deadworks {} from GitHub and checking its hash...",
        "Deadworks {} wird von GitHub geladen und sein Hash geprüft...",
    ),
    (
        "Version {}, the plugin framework the server runs.",
        "Version {}, das Plugin-Framework, mit dem der Server läuft.",
    ),
    ("Needs the server files", "Braucht die Serverdateien"),
    ("Plugin framework (MIT)", "Plugin-Framework (MIT)"),
    ("Stopped", "Gestoppt"),
    ("Starting", "Startet"),
    ("Stopping", "Stoppt"),
    ("Did not start", "Nicht gestartet"),
    ("Running on port {}", "Läuft auf Port {}"),
    ("Stop", "Stoppen"),
    ("Start server", "Server starten"),
    ("Server", "Server"),
    ("Server name", "Servername"),
    ("My Deadlock server", "Mein Deadlock-Server"),
    ("Map", "Karte"),
    ("Port", "Port"),
    ("Max players", "Max. Spieler"),
    ("None: anyone can join", "Keins: jeder kann beitreten"),
    ("Extra launch options", "Zusätzliche Startoptionen"),
    (
        "The server stopped on its own. Its last lines are in the console below.",
        "Der Server hat sich selbst beendet. Seine letzten Zeilen stehen unten in der Konsole.",
    ),
    (
        "The server stopped on its own: {}",
        "Der Server hat sich selbst beendet: {}",
    ),
    (
        "Stop the server to change its settings.",
        "Stoppe den Server, um seine Einstellungen zu ändern.",
    ),
    ("Console", "Konsole"),
    ("{} lines", "{} Zeilen"),
    ("Copy the console", "Konsole kopieren"),
    ("Console copied.", "Konsole kopiert."),
    (
        "The server's output shows here once it starts.",
        "Die Ausgabe des Servers erscheint hier, sobald er startet.",
    ),
    (
        "Checking Windows Firewall...",
        "Windows-Firewall wird geprüft...",
    ),
    ("Firewall open: {} and {}", "Firewall offen: {} und {}"),
    (
        "Only some of the rules are there. Add them again to open TCP and UDP port {} and TCP port {} for map downloads.",
        "Nur ein Teil der Regeln ist da. Füge sie erneut hinzu, um TCP und UDP auf Port {} und TCP auf Port {} für Karten-Downloads zu öffnen.",
    ),
    (
        "No rules for ports {} and {} yet. Other PCs cannot reach the server or its map downloads until there are.",
        "Noch keine Regeln für die Ports {} und {}. Andere PCs erreichen den Server und seine Karten-Downloads erst, wenn es sie gibt.",
    ),
    ("Firewall", "Firewall"),
    ("Add firewall rule", "Firewall-Regel hinzufügen"),
    ("Remove rule", "Regel entfernen"),
    (
        "No local network address found. Is this PC connected?",
        "Keine Adresse im lokalen Netzwerk gefunden. Ist dieser PC verbunden?",
    ),
    ("Copy the connect line", "Verbindungszeile kopieren"),
    ("Connect line copied.", "Verbindungszeile kopiert."),
    ("Join from this PC", "Von diesem PC beitreten"),
    ("Same network", "Selbes Netzwerk"),
    ("this PC", "diesen PC"),
    (
        "Forward TCP and UDP port {} and TCP port {} (map downloads) to {}.",
        "Leite TCP- und UDP-Port {} und TCP-Port {} (Karten-Downloads) an {} weiter.",
    ),
    ("connect <public IP>:{}", "connect <öffentliche IP>:{}"),
    (
        "Friends outside your network",
        "Freunde außerhalb deines Netzwerks",
    ),
    (
        "Your router has to pass both ports on to this PC. Sigil does not change router settings or look up your public IP.",
        "Dein Router muss beide Ports an diesen PC weiterleiten. Sigil ändert keine Router-Einstellungen und fragt deine öffentliche IP nicht ab.",
    ),
    ("Let friends join", "Freunde beitreten lassen"),
    ("Plugins", "Plugins"),
    ("Plugins run with the server's rights. Applies on next start.", "Plugins laufen mit den Rechten des Servers. Gilt ab dem nächsten Start."),
    (
        "Plugins show here once Deadworks is installed.",
        "Plugins erscheinen hier, sobald Deadworks installiert ist.",
    ),
    (
        "No plugins in the server's plugins folder.",
        "Keine Plugins im Plugin-Ordner des Servers.",
    ),
    ("Turn {} on or off", "{} ein- oder ausschalten"),
    ("Update the server files", "Serverdateien aktualisieren"),
    ("Download the server files", "Serverdateien laden"),
    ("Updates the server in:", "Aktualisiert den Server in:"),
    ("Downloads the server (35 GB) into:", "Lädt den Server (35 GB) herunter nach:"),
    ("Sign in to Steam in the SteamCMD window.", "Melde dich im SteamCMD-Fenster bei Steam an."),
    ("Steam account name", "Steam-Kontoname"),
    (
        "The name you sign in with, not your profile name",
        "Der Name zum Anmelden, nicht dein Profilname",
    ),
    (
        "Run it again after every Deadlock patch so friends on the new build can join.",
        "Führe es nach jedem Deadlock-Patch erneut aus, damit Freunde mit dem neuen Build beitreten können.",
    ),
    ("Open SteamCMD", "SteamCMD öffnen"),
    ("Allows TCP and UDP {} and TCP {} in Windows Firewall.", "Erlaubt TCP und UDP {} sowie TCP {} in der Windows-Firewall."),
    ("Windows will ask for permission.", "Windows fragt nach der Berechtigung."),
    ("Add rule", "Regel hinzufügen"),
    ("Add a firewall rule", "Eine Firewall-Regel hinzufügen"),
    (
        "The port must be a number from 1024 to 65535.",
        "Der Port muss eine Zahl von 1024 bis 65535 sein.",
    ),
    (
        "The map is a console name like dl_midtown: letters, digits and _ only.",
        "Die Karte ist ein Konsolenname wie dl_midtown: nur Buchstaben, Ziffern und _.",
    ),
    (
        "Choose a folder for the server files",
        "Ordner für die Serverdateien wählen",
    ),
    (
        "Type the Steam account name you sign in with.",
        "Gib den Steam-Kontonamen ein, mit dem du dich anmeldest.",
    ),
    (
        "Deadworks {} is installed.",
        "Deadworks {} ist installiert.",
    ),
    ("SteamCMD is installed.", "SteamCMD ist installiert."),
    ("Console command", "Konsolenbefehl"),
    ("Copied in at Start", "Wird beim Start kopiert"),
    (
        "Custom map {}: Start copies {} into the server folder first, then loads it.",
        "Eigene Karte {}: Starten kopiert zuerst {} in den Serverordner und lädt sie dann.",
    ),
    ("Deadlock's maps", "Deadlocks Karten"),
    (
        "Installed outside Sigil. The plugin framework the server runs.",
        "Außerhalb von Sigil installiert. Das Plugin-Framework, mit dem der Server läuft.",
    ),
    (
        "Max players must be a number from 1 to 64, or empty for the server's default.",
        "Max. Spieler muss eine Zahl von 1 bis 64 sein oder leer für den Standard des Servers.",
    ),
    (
        "None installed. Get maps on the Maps tab.",
        "Keine installiert. Karten gibt es im Tab Karten.",
    ),
    ("Pick a map", "Karte wählen"),
    ("Server default", "Standard des Servers"),
    (
        "SteamCMD closed with an error ({}). Its window showed what went wrong; try again.",
        "SteamCMD wurde mit einem Fehler beendet ({}). Sein Fenster hat gezeigt, was schiefging; versuche es erneut.",
    ),
    ("Custom map {}. Friends without Sigil install it first.", "Eigene Karte {}. Freunde ohne Sigil installieren sie zuerst."),
    (
        "Type a console command, like status",
        "Gib einen Konsolenbefehl ein, etwa status",
    ),
    (
        "Type status to list the players on the server.",
        "Gib status ein, um die Spieler auf dem Server aufzulisten.",
    ),
    (
        "Valve's command-line Steam client, kept in Sigil's app data.",
        "Valves Steam-Client für die Kommandozeile, in Sigils App-Daten.",
    ),
    ("Your custom maps", "Deine eigenen Karten"),
    ("Deadworks does not support this build yet.", "Deadworks unterstützt diesen Build noch nicht."),
    ("On the server", "Auf dem Server"),
    (
        "Friends using Sigil download your custom maps from this PC on port {}.",
        "Freunde mit Sigil laden deine eigenen Karten auf Port {} von diesem PC herunter.",
    ),
    (
        "The host's copy of {} does not match what the server advertises, so Sigil refused it. Ask the host to restart the server in Sigil, then join again.",
        "Die Kopie von {} beim Host passt nicht zu dem, was der Server angibt, daher hat Sigil sie abgelehnt. Bitte den Host, den Server in Sigil neu zu starten, und tritt dann erneut bei.",
    ),
    // END TABLE
    // Hosting without port forwarding (ADR 0015, second amendment).
    ("A fixed address on the server list. Needs forwarded ports or UPnP.", "Eine feste Adresse in der Serverliste. Braucht weitergeleitete Ports oder UPnP."),
    ("Opens {} and {} while the server runs.", "Öffnet {} und {}, solange der Server läuft."),
    ("Opens {} while the server runs.", "Öffnet {}, solange der Server läuft."),
    ("Console line (F7 in Deadlock)", "Konsolenzeile (F7 in Deadlock)"),
    ("Continue", "Weiter"),
    ("Direct (address and port)", "Direkt (Adresse und Port)"),
    ("Paste in Deadlock's console (F7)", "In Deadlocks Konsole (F7) einfügen"),
    ("Friends join with a code. No router setup.", "Freunde treten mit einem Code bei. Keine Router-Einrichtung."),
    ("GameBanana mod {}", "GameBanana-Mod {}"),
    ("How friends connect", "Wie Freunde sich verbinden"),
    ("Install and join", "Installieren und beitreten"),
    ("Installed (pak{})", "Installiert (pak{})"),
    ("Off (pak{}): turns on", "Aus (pak{}): wird eingeschaltet"),
    ("Invite", "Einladung"),
    ("Join", "Beitreten"),
    ("Join with invite", "Mit Einladung beitreten"),
    ("Joins {} through Steam (no address needed).", "Tritt {} über Steam bei (keine Adresse nötig)."),
    ("Joins {}.", "Tritt {} bei."),
    ("Mod {}, file {}", "Mod {}, Datei {}"),
    ("No address for an invite yet. Is this PC connected?", "Noch keine Adresse für eine Einladung. Ist dieser PC verbunden?"),
    ("No code found. Type status in the console (F7).", "Kein Code gefunden. Tippe status in die Konsole (F7)."),
    ("Not installed: {}", "Nicht installiert: {}"),
    ("Served from this PC: {}", "Von diesem PC geladen: {}"),
    ("Open ports on my router (UPnP)", "Ports an meinem Router öffnen (UPnP)"),
    ("Paste the invite a friend copied from Sigil. It starts with sigil-invite:.", "Füge die Einladung ein, die ein Freund aus Sigil kopiert hat. Sie beginnt mit sigil-invite:."),
    ("Play with friends, no setup", "Mit Freunden spielen, ohne Einrichtung"),
    ("Play with friends", "Mit Freunden spielen"),
    ("How it works", "So funktioniert es"),
    ("Friends join by code. Not listed.", "Freunde treten per Code bei. Nicht gelistet."),
    ("Sigil added -condebug to Deadlock's launch options.", "Sigil hat -condebug zu den Startoptionen von Deadlock hinzugefügt."),
    ("Adds -condebug to the launch options.", "Fügt -condebug zu den Startoptionen hinzu."),
    ("Could not add -condebug ({}). Type status in the console (F7).", "-condebug konnte nicht hinzugefügt werden ({}). Tippe status in die Konsole (F7)."),
    ("Downloads and turns on", "Wird heruntergeladen und eingeschaltet"),
    ("Sigil invite (friends paste it in Servers > Join with invite)", "Sigil-Einladung (Freunde fügen sie unter Server > Mit Einladung beitreten ein)"),
    ("Some files failed. Not joined.", "Einige Dateien sind fehlgeschlagen. Nicht beigetreten."),
    ("Steam is still connecting to its relays. Friends can try the code now.", "Steam verbindet sich noch mit seinen Relays. Freunde können den Code schon versuchen."),
    ("Steam relay (no port forwarding)", "Steam-Relay (ohne Portweiterleitung)"),
    ("Custom content needs TCP {} or UPnP.", "Eigene Inhalte brauchen TCP {} oder UPnP."),
    ("Steam's settings file was not found", "Die Einstellungsdatei von Steam wurde nicht gefunden"),
    ("New code on every start.", "Neuer Code bei jedem Start."),
    ("In the invite: {}", "In der Einladung: {}"),
    ("The next Start asks the router.", "Der nächste Start fragt den Router."),
    ("The router's public address: {}.", "Die öffentliche Adresse des Routers: {}."),
    ("The server asks for a password. Ask your friend for it.", "Der Server verlangt ein Passwort. Frag deinen Freund danach."),
    ("The server uses no content from GameBanana.", "Der Server nutzt keine Inhalte von GameBanana."),
    ("Installs and turns on:", "Installiert und schaltet ein:"),
    ("Local address. Use your public IP for friends outside.", "Lokale Adresse. Für Freunde außerhalb deine öffentliche IP nutzen."),
    ("Replaces your version with the host's", "Ersetzt deine Version durch die des Hosts"),
    ("Your game is hosting. Send friends one of these:", "Dein Spiel hostet. Schicke Freunden eins davon:"),
    ("Forward both ports to this PC, or use UPnP.", "Leite beide Ports an diesen PC weiter oder nutze UPnP."),
    ("{}: open", "{}: offen"),
    ("{}: {}", "{}: {}"),
    ("Not part of that GameBanana mod.", "Nicht Teil dieses GameBanana-Mods."),
    ("GameBanana could not confirm this file: {}", "GameBanana konnte diese Datei nicht bestätigen: {}"),
    ("Mod {}, file {} ({})", "Mod {}, Datei {} ({})"),
    ("Invite failed a file check. Ask for a new one.", "Die Einladung hat eine Dateiprüfung nicht bestanden. Bitte um eine neue."),
];

/// Literals in the routed files that read as words but are not UI text.
#[cfg(test)]
const NOT_TEXT: &[&str] = &[];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    /// Every English key in Sigil's other German tables, read from their source so private
    /// tables count too.
    fn others() -> HashSet<String> {
        let sources = [
            include_str!("locales.rs"),
            include_str!("locales_parity.rs"),
            include_str!("locales_wave.rs"),
            include_str!("locales_w4a.rs"),
            include_str!("locales_w4b.rs"),
            include_str!("locales_w4c.rs"),
            include_str!("locales_smalls.rs"),
        ];
        let mut keys = HashSet::new();
        for source in sources {
            for line in source.lines().filter(|l| l.trim_start().starts_with("(\"")) {
                keys.extend(literals(line).into_iter().step_by(2));
            }
        }
        keys
    }

    #[test]
    #[cfg_attr(not(feature = "languages"), ignore = "translations are parked: --features languages")]
    fn the_table_has_no_duplicates_and_keeps_holes() {
        let others = others();
        let mut seen = HashSet::new();
        for (en, de) in super::DE {
            assert!(seen.insert(*en), "duplicate key {en:?}");
            assert!(!others.contains(*en), "{en:?} is already in another table");
            assert_eq!(
                en.matches("{}").count(),
                de.matches("{}").count(),
                "holes in {en:?}"
            );
            assert!(
                !de.contains('\u{2014}') && !en.contains('\u{2014}'),
                "em dash in {en:?}"
            );
        }
    }

    /// Every UI literal in the Host files has German here or in another table. Same rule as
    /// `i18n::every_routed_string_is_translated`: a literal that starts with a capital and has a
    /// lowercase letter.
    #[test]
    #[cfg_attr(not(feature = "languages"), ignore = "translations are parked: --features languages")]
    fn every_string_on_the_host_tab_is_translated() {
        let sources = [
            include_str!("../servers_host/mod.rs"),
            include_str!("../servers_host/view.rs"),
            include_str!("../servers_host/bridge.rs"),
            include_str!("../servers_host/listen.rs"),
            include_str!("../servers_invite.rs"),
        ];
        let mut table = others();
        table.extend(super::DE.iter().map(|(en, _)| en.to_string()));
        let mut missing = Vec::new();
        for source in sources {
            let code = source.split("#[cfg(test)]").next().unwrap_or(source);
            for literal in literals(code) {
                let ui = literal
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_uppercase())
                    && literal.chars().any(|c| c.is_ascii_lowercase())
                    && !(literal.contains('{') && !literal.contains("{}"))
                    && !literal.contains("://");
                if ui && !table.contains(&literal) && !super::NOT_TEXT.contains(&literal.as_str()) {
                    missing.push(literal);
                }
            }
        }
        missing.sort();
        missing.dedup();
        assert!(missing.is_empty(), "untranslated: {missing:#?}");
    }

    /// Plain string literals, skipping comments, raw strings and char literals.
    fn literals(source: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut chars = source.chars().peekable();
        let mut prev = ' ';
        while let Some(c) = chars.next() {
            if c == '/' && chars.peek() == Some(&'/') {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
                prev = '\n';
                continue;
            }
            if c == '\'' && prev != 'b' {
                let rest: String = chars.clone().take(3).collect();
                if rest.len() >= 2 && rest.chars().nth(1) == Some('\'') {
                    chars.next();
                    chars.next();
                } else if rest.starts_with('\\') {
                    chars.next();
                    chars.next();
                    chars.next();
                }
                prev = c;
                continue;
            }
            if c == '"' && prev != 'r' && prev != '#' {
                let mut literal = String::new();
                let mut escaped = false;
                for c in chars.by_ref() {
                    if escaped {
                        literal.push(c);
                        escaped = false;
                    } else if c == '\\' {
                        escaped = true;
                    } else if c == '"' {
                        break;
                    } else {
                        literal.push(c);
                    }
                }
                out.push(literal);
                prev = '"';
                continue;
            }
            prev = c;
        }
        out
    }
}
