# 0021 GPL-3.0, and credit for Deadlock Mod Manager

Status: accepted
Date: 2026-12-26

## Context

Sigil was published under MIT, with a rule that Deadlock Mod Manager (GPL-3.0) was studied for
behaviour only. On 2026-12-23 its developer listed parts of Sigil that are very close to its code
([issue 18](https://github.com/superuserkalo/sigil/issues/18)). A comparison of every file confirmed
them and found more. They came in between 2026-11-17 and 2026-11-21, while agents worked with its source open.

Code adapted from a GPL-3.0 project can only be distributed under GPL-3.0. Several people wrote the
parts, so no single one of them can allow another licence for all of it.

## Decision

- Sigil is licensed under GPL-3.0-only from 0.2.1.
- `THIRD_PARTY_NOTICES.md` lists each adapted part, its source, its authors and what changed. The files
  that carry adapted code or text say so at the top.
- UnRAR, which opens `.rar` mods, has a licence term the GPL does not allow. Sigil's own code carries an
  additional permission for it (GPL section 7). Deadlock Mod Manager links the same library; its
  authors were told that Sigil keeps it (issue 18, 2026-12-26).
- New features are written from a description of the behaviour, by someone who has not opened Deadlock
  Mod Manager's source, and are compared with it before they are committed.

## Consequences

- MIT and Apache-2.0 code (Rune, Grimoire, vpkmerge and the crates) can stay: both allow use in a
  GPL-3.0 program.
- Releases up to 0.2.0 were published as MIT without this credit. Their adapted parts are GPL-3.0.
- Sigil can return to MIT once every adapted part is removed or written again from scratch.
