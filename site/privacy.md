# Privacy and mod safety in Sigil

> What Sigil sends and when, the switches that keep it off until you agree, and how it checks mods for programs and scripts before they run.

Sigil has no account and no third-party analytics. It talks only to the services a feature needs, and anything that would send data about you is off until you agree.

![Settings, Privacy: one switch per kind of data, with What Sigil sends, What Sigil shared and Delete my data.](https://sigilmods.app/img/privacy-v2.webp)

## What Sigil talks to

- **GameBanana**: browsing, mod pages, files and updates.
- **GitHub**: Sigil updates, performance configs and the contributor list.
- **Steam**: the official Deadlock patch notes and Valve's relay list.
- **deadlock-api**: Stats when Player stats is on, match data sharing you turn on, and crosshair values.
- **Sigil's own service**: the community crosshair library, the search index and the opt-ins below.

Offline mode in Settings, Network stops Sigil's own catalog, download and service requests.

## Switches, all off until you agree

Settings, Privacy has one switch per kind of data: match data sharing, player stats, usage events, crash reports and unknown-mod lookup.

- **Usage events** carry no mod names, search text or file names.
- **Crash reports and diagnostics** have your user name, paths, keys, emails and Steam ids removed on your PC before sending. Diagnostics go only when you press Send after a preview. The developer reads them with the help of an AI assistant (Claude, by Anthropic) that sorts reports and prepares fixes, so what you send is also processed by Anthropic for that purpose.

### Help build Sigil

Setup asks once, with Share and Not now. With Share, Sigil sends:

- which GameBanana mods you install or turn on,
- your Browse filters and short search text,
- your most played heroes and rank tier,
- benchmark frame rates with your GPU and CPU model,
- which pages you use.

It never sends your Steam id, files or paths, local mods, keys or IP address. What Sigil shared lists the last records sent, and Delete my data removes them. The [privacy notes](https://github.com/superuserkalo/sigil/blob/main/docs/privacy.md) list every field.

## Mod safety

Before an install, Sigil lists the files in the archive and checks what it is about to write. A mod that contains programs, loose scripts or script code that reaches the network is flagged, and waits switched off until you review it. Installed, More, Mod safety lists every flagged mod with its reasons and files. Sigil never switches off a mod you approved without asking.

![A mod safety note: 3 of 214 files are worth a look, including a program and a script that reaches the network.](https://sigilmods.app/img/safety-v2.webp)

Deadlock never runs a program shipped inside a mod, so a mod has no reason to include one. The warning is a prompt to look, not a block.

## This website

sigilmods.app sets no cookies. It counts page views with Vercel Web Analytics, which keeps no visitor id. When you press a Download button, Sigil's own service adds one to a counter for that day, your system (Windows or Linux), which button it was (Sigil or a config pack), the page and your country. It stores no address and nothing that identifies you. The Rate Sigil row asks the same service for the current ratings, a request that carries nothing about you. A rating is sent only when you press a star, and it is only the number of stars. The service stores the stars, the day, the day the rating was first counted and a keyed code made from the first part of your network address (never the address itself), so for 30 days a second rating from the same network replaces the first instead of adding one. After 30 days the code is deleted; the stars and the day stay and keep counting. Your browser remembers which star you pressed so the page can show it. To send nothing, do not press a star. The heroes you pick under My heroes on the patch pages stay in your browser and are sent nowhere.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [Questions and answers](https://sigilmods.app/faq): Cost, safety, updates, data and more
- [Installed mods](https://sigilmods.app/installed): On and off, load order and overlaps
- [Browse and search](https://sigilmods.app/browse): Find and install mods from GameBanana

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
