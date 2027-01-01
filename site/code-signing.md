# Code signing policy

> The code signing policy of Sigil: who writes, reviews and approves releases, how downloads and updates are checked, and where signed Windows builds stand.

Sigil's Windows installer is not code signed yet. The project is applying to the [SignPath Foundation](https://signpath.org), which signs open-source software.

Once the application is accepted: free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).

## Roles

The author, the reviewer of outside changes and the approver of each release is [superuserkalo](https://github.com/superuserkalo).

## How downloads are checked today

- Releases are published on [GitHub](https://github.com/superuserkalo/sigil/releases) and nowhere else.
- Every update is checked against a signed list before Sigil installs it: an Ed25519 signature, the file size and its SHA-256.
- The source is public under [GPL-3.0](https://github.com/superuserkalo/sigil/blob/main/LICENSE), and the [third-party notices](https://github.com/superuserkalo/sigil/blob/main/THIRD_PARTY_NOTICES.md) list everything built into the app.

## Privacy

The [privacy page](https://sigilmods.app/privacy) lists every host Sigil contacts, what it sends and how to turn it off.

## Uninstalling

Windows Settings, Apps, Installed apps, Sigil, Uninstall. The [questions and answers](https://sigilmods.app/faq) list what stays in the game folder.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [Privacy and safety](https://sigilmods.app/privacy): What it sends, and how it checks mods
- [Questions and answers](https://sigilmods.app/faq): Cost, safety, updates, data and more
- [About](https://sigilmods.app/about): Who makes it, the licence, data sources and credits

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
