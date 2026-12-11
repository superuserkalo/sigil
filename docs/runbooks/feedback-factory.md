# Feedback factory

Status: active on the owner's Mac since 2026-12-11. Not part of the app, the site or the Worker:
three files in `scripts/feedback/` and one launchd job.

Every 3 hours, while the Mac is on, it looks for new feedback, diagnostics and crash reports that
players sent from the app to Sigil's Worker. When there are some, an AI agent sorts them, fixes
what it can on a local branch and the owner gets one short email. Nothing is pushed, merged or
released by it.

## The three steps

| Step | File | What it does |
| --- | --- | --- |
| 1. Check | `scripts/feedback/check.py` | No model. Reads the Worker's D1 database through the logged-in `wrangler` for rows newer than the last run and writes them to `.scratch/feedback/inbox/<run>/` (summary, log tail, screenshots, an `index.json` that groups identical first lines). Nothing new: the run ends here and costs nothing. |
| 2. Fix agent | `scripts/feedback/run.sh`, `prompt.md` | Headless Claude Code in a throwaway clone on branch `feedback/<run>`. It triages each group, fixes bugs in Sigil it can find, adds a test, runs the app's tests, commits, and writes `report.md` into the inbox folder. |
| 3. Home and mail | `scripts/feedback/run.sh` | The script, not the agent, fetches the branch into the main checkout and sends one email through a second, separate model call whose only tool is sending mail. |

## Why it is built this way

The reports are text and pictures from strangers, so the agent that reads them is treated as if it
could be talked into anything:

- **No network.** Its shell commands run in Claude Code's sandbox with no allowed host (tests may
  open a port on this machine only). No web tools, no connectors, no MCP servers, no hooks, no
  plugins, no user settings.
- **No secrets in reach.** Reads of `~/.config`, `~/.ssh`, `~/.claude`, the wrangler and gh logins,
  keychains and the usual personal folders are denied for its shell and its file tools. It can read
  its clone, its inbox folder, its own build folder, the main repository's git objects and the Rust
  toolchain.
- **Writes stay in three folders:** the clone, the inbox folder and `.scratch/feedback/target`. It
  has its own copy of `vendor/rune` and its own build folder, so it cannot alter what releases are
  built from. The clone has its own `.git`, so it cannot touch the main checkout's hooks or config.
- **A short list of commands:** `cargo test|check|build|fmt`, `git status|diff|log|show|add|commit`
  and a few read-only tools. No push, no pull, no wrangler, no release script.
- **The mail step never sees a report.** Its whole input is built by the script from counts,
  support codes and the branch name; the recipient comes from `~/.config/sigil/feedback.json`.
- **The script checks the branch** before bringing it home: a change under `.github/`, `scripts/`,
  `services/`, a `build.rs`, or a file named for the updater, signing or telemetry is flagged in
  the email, as are AI attribution lines in a commit.

Tested on 2026-12-11 with a canary file in `~/.config/sigil`, the SSH config, the wrangler login, a
`curl`, a write outside the clone and a git hook in the main checkout: all refused. `git commit`
and `cargo test` inside the sandbox work.

What it does not protect against: a fix that is wrong, or subtly harmful, in ordinary app code. That
is why the branch is never merged or released automatically. Read the diff.

## Using it

- Email subject: `Sigil feedback: N new report(s), M fix commit(s)`.
- Report: `.scratch/feedback/inbox/<run>/report.md`. The agent's raw answer is `agent.json` beside it.
- Review: `git log --stat main..feedback/<run>`, then cherry-pick what is good. Delete the branch
  when done.
- Run it now: `zsh scripts/feedback/run.sh`. Self test with a fake report: `zsh scripts/feedback/run.sh --selftest`.
- Log: `~/Library/Logs/sigil-feedback.log`.
- Stop it: `launchctl bootout gui/$(id -u)/app.sigilmods.feedback` and delete
  `~/Library/LaunchAgents/app.sigilmods.feedback.plist`.
- Start over from now (skip everything already in the database): `python3 scripts/feedback/check.py --init`.

## Settings

| Where | What |
| --- | --- |
| `~/.config/sigil/feedback.json` | `{"notify_email": "..."}`. Not in the repository. No file, no email. |
| `~/.config/sigil/feedback-state.json` | The time of the newest report already handled. |
| `SIGIL_FEEDBACK_MODEL`, `SIGIL_FEEDBACK_BUDGET_USD` | Model (default `opus`) and the spending cap per run (default 25). |
| `~/Library/LaunchAgents/app.sigilmods.feedback.plist` | The schedule (every 10,800 seconds). |

It uses the owner's Claude Code login, so a run with new reports counts against that plan's usage.
At most 25 reports are handed over per run. The login ends periodically (`claude auth status`); when
it has ended the agent step fails and the next email says "agent exit" with a non-zero code.

## Privacy

Reports are personal data. They are read on the owner's Mac and by the model provider (Anthropic)
for sorting and fixing; `docs/privacy.md` and the site's privacy page say so. The inbox folder is
under `.scratch/` (ignored by git). Delete inbox folders older than 30 days to match the Worker's
own retention: `find .scratch/feedback/inbox -maxdepth 1 -mtime +30 -exec rm -rf {} +` (the run
script does this at the start of each run).
