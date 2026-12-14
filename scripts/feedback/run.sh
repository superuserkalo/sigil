#!/bin/zsh
# The feedback factory, one pass. Run by launchd every few hours (docs/runbooks/feedback-factory.md).
#
#   1. check.py (no model): any new feedback, diagnostics or crash reports in Sigil's Worker?
#      Nothing new: stop here. Nothing is spent.
#   2. A fix agent (headless Claude Code) triages the reports and fixes what it can on a branch,
#      inside a throwaway clone, with no network, no connectors, no secrets in reach.
#   3. This script, not the agent, brings the branch into the main checkout as feedback/<run>
#      (never pushed, never merged) and sends the owner one short email built here from counts and
#      support codes only.
#
# The reports are text typed by strangers. The agent that reads them cannot push, deploy, release,
# email or reach the network; the step that emails never sees a word of the reports.
set -u
REPO="${SIGIL_REPO:-/Users/kalo/dl-harness}"
BASE="$REPO/.scratch/feedback"
CONF="$HOME/.config/sigil/feedback.json"      # {"notify_email": "..."}; never in the repository
LOCK="$BASE/run.lock"
MODEL="${SIGIL_FEEDBACK_MODEL:-opus}"
# For testing the lock-down by hand only; launchd never sets these two.
PROMPT="${SIGIL_FEEDBACK_PROMPT:-$REPO/scripts/feedback/prompt.md}"
EXTRA_TOOL="${SIGIL_FEEDBACK_EXTRA_TOOL:-Bash(true)}"
BUDGET="${SIGIL_FEEDBACK_BUDGET_USD:-25}"
unset ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN    # in -p mode a key in the environment would be used instead of the login
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin:$PATH"

say() { print -r -- "$(date '+%Y-%m-%d %H:%M:%S') $*"; }
mkdir -p "$BASE"
if ! mkdir "$LOCK" 2>/dev/null; then
  # A run that died leaves the lock; one older than 6 hours is stale.
  if [ -n "$(find "$LOCK" -maxdepth 0 -mmin +360 2>/dev/null)" ]; then rmdir "$LOCK" 2>/dev/null; mkdir "$LOCK" || exit 0
  else say "another run holds the lock"; exit 0; fi
fi
trap 'rmdir "$LOCK" 2>/dev/null' EXIT

# Reports are kept 30 days in the Worker; the copies here go after the same time.
[ -d "$BASE/inbox" ] && find "$BASE/inbox" -mindepth 1 -maxdepth 1 -mtime +30 -exec rm -rf {} + 2>/dev/null
[ -d "$BASE/work" ] && find "$BASE/work" -mindepth 1 -maxdepth 1 -mtime +30 -exec rm -rf {} + 2>/dev/null

# --- 1. anything new? ---------------------------------------------------------------------------
SELFTEST=0; [ "${1:-}" = "--selftest" ] && SELFTEST=1
if [ $SELFTEST = 1 ]; then
  RUN="selftest-$(date +%Y%m%d-%H%M%S)"; INBOX="$BASE/inbox/$RUN"; mkdir -p "$INBOX/SELFTEST"
  print -r -- "Note: this is the factory's own self test. There is nothing to fix." > "$INBOX/SELFTEST/summary.txt"; : > "$INBOX/SELFTEST/log.txt"
  print -r -- '{"run":"'$RUN'","items":[{"code":"SELFTEST","kind":"feedback","first_line":"self test","folder":"'$INBOX'/SELFTEST","screenshots":[]}],"groups":{"self test":["SELFTEST"]}}' > "$INBOX/index.json"
  CODES="SELFTEST"; NEW=1
else
  OUT="$(python3 "$REPO/scripts/feedback/check.py" 2>&1)" || { say "check failed: $OUT"; exit 1; }
  NEW="$(print -r -- "$OUT" | python3 -c 'import json,sys; print(json.loads(sys.stdin.read().strip().splitlines()[-1]).get("new",0))' 2>/dev/null || echo 0)"
  [ "$NEW" = 0 ] && exit 0
  RUN="$(print -r -- "$OUT" | python3 -c 'import json,sys; print(json.loads(sys.stdin.read().strip().splitlines()[-1])["run"])')"
  INBOX="$BASE/inbox/$RUN"
  CODES="$(print -r -- "$OUT" | python3 -c 'import json,sys,re; print(" ".join(c for c in json.loads(sys.stdin.read().strip().splitlines()[-1])["codes"] if re.fullmatch(r"[A-Za-z0-9-]{1,40}", c)))')"
fi
say "run $RUN: $NEW new report(s): $CODES"

# --- 2. the fix agent, in a throwaway clone -----------------------------------------------------
CLONE="$BASE/work/$RUN"; TARGET="$BASE/target"; BRANCH="feedback/$RUN"
mkdir -p "$BASE/work" "$TARGET"
git -C "$REPO" fetch -q origin main 2>/dev/null
# --shared: the clone reads the main repository's objects and writes only its own. Its .git is its
# own, so nothing the agent does can touch the main checkout's hooks or config.
git clone -q --shared --no-checkout "$REPO" "$CLONE" || { say "clone failed"; exit 1; }
git -C "$CLONE" fetch -q "$REPO" refs/remotes/origin/main && git -C "$CLONE" checkout -q -b "$BRANCH" FETCH_HEAD || { say "checkout failed"; exit 1; }
git -C "$CLONE" remote remove origin
# The UI toolkit the app builds against is not in git (vendor/ is ignored). The clone gets its own
# copy (copy-on-write, so it costs no disk until changed): the sandbox does not follow a link out
# of the clone, and the agent can then never alter the copy that releases are built from.
VENDOR="${SIGIL_VENDOR:-$REPO/vendor}"
if [ -d "$VENDOR/rune" ]; then
  mkdir -p "$CLONE/vendor" && cp -cR "$VENDOR/rune" "$CLONE/vendor/rune" 2>/dev/null || cp -R "$VENDOR/rune" "$CLONE/vendor/rune"
  rm -rf "$CLONE/vendor/rune/.git" "$CLONE/vendor/rune/target"
fi
BASE_SHA="$(git -C "$CLONE" rev-parse HEAD)"

SETTINGS="$BASE/work/$RUN.settings.json"
GITDIR="$(cd "$REPO" && cd "$(git rev-parse --git-common-dir)" && pwd)"
# Tests write temporary files and sockets. The system temp folder is outside the sandbox, so the
# agent gets its own (a short path: a Unix socket's path may be at most about 100 characters).
TMP="$BASE/t"; rm -rf "$TMP"; mkdir -p "$TMP"
python3 - "$CLONE" "$TARGET" "$INBOX" "$REPO" "$GITDIR" "$TMP" > "$SETTINGS" <<'PY'
import json, os, sys
clone, target, inbox, repo, gitdir, tmp = sys.argv[1:7]
home = os.path.expanduser("~")
secrets = [".config", ".ssh", ".cli-proxy-api", ".aws", ".claude", ".claude.json", ".wrangler", ".npmrc", ".netrc",
           ".gnupg", ".docker", ".kube", ".zsh_history", ".bash_history", "Library/Keychains",
           "Library/Preferences", "Library/Application Support", "Library/Cookies", "Library/Mail",
           "Library/Messages", "Documents", "Desktop", "Downloads", "Pictures", "Movies"]
print(json.dumps({
    "disableClaudeAiConnectors": True,
    "disableAllHooks": True,
    "permissions": {
        "additionalDirectories": [inbox],
        "blockReadsOutsideWorkingDirectories": True,
        "blockWritesOutsideWorkingDirectories": True,
        "deny": ["WebFetch", "WebSearch", "Agent", "mcp__*"]
                + [f"Read(~/{s}/**)" for s in secrets] + [f"Edit(~/{s}/**)" for s in secrets],
    },
    "sandbox": {
        "enabled": True, "failIfUnavailable": True, "allowUnsandboxedCommands": False,
        # No outside host at all. Tests may open a port on this machine only (some start a local server).
        "network": {"allowedDomains": [], "allowLocalBinding": True},
        "filesystem": {
            "allowWrite": [clone, target, inbox, tmp],
            # What the tools need to read and nothing else under the home folder: the main
            # repository's objects (the clone shares them) and the Rust toolchain. All read-only: none of them is in allowWrite.
            "allowRead": [clone, target, inbox, tmp, gitdir,
                          os.path.join(home, ".cargo"), os.path.join(home, ".rustup")],
            "denyRead": [os.path.join(home, s) for s in secrets],
        },
    },
}, indent=1))
PY
print -r -- '{"mcpServers":{}}' > "$BASE/work/$RUN.mcp.json"

LOG="$BASE/inbox/$RUN/agent.json"
# The agent's git reads no personal git config (that folder is out of its reach): the identity
# comes from the main repository, and an empty config folder stands in for ~/.config.
mkdir -p "$BASE/xdg"
export GIT_AUTHOR_NAME="$(git -C "$REPO" config user.name)" GIT_AUTHOR_EMAIL="$(git -C "$REPO" config user.email)"
export GIT_COMMITTER_NAME="$GIT_AUTHOR_NAME" GIT_COMMITTER_EMAIL="$GIT_AUTHOR_EMAIL"
( cd "$CLONE" && TMPDIR="$TMP" XDG_CONFIG_HOME="$BASE/xdg" GIT_CONFIG_GLOBAL=/dev/null CARGO_TARGET_DIR="$TARGET" CARGO_NET_OFFLINE=true CLAUDE_CODE_DISABLE_AUTO_MEMORY=1 \
  nice -n 10 claude -p "$(cat "$PROMPT")

Inbox folder: $INBOX" \
    --model "$MODEL" --effort medium --max-budget-usd "$BUDGET" \
    --permission-mode dontAsk --permission-prompts none \
    --setting-sources project --settings "$SETTINGS" \
    --strict-mcp-config --mcp-config "$BASE/work/$RUN.mcp.json" --disable-slash-commands \
    --add-dir "$INBOX" \
    --allowedTools Read Edit Write Grep Glob \
      "Bash(cargo test:*)" "Bash(cargo check:*)" "Bash(cargo build:*)" "Bash(cargo fmt:*)" \
      "Bash(git status:*)" "Bash(git diff:*)" "Bash(git log:*)" "Bash(git show:*)" "Bash(git add:*)" "Bash(git commit:*)" \
      "Bash(ls:*)" "Bash(rg:*)" "Bash(grep:*)" "Bash(find:*)" "Bash(cat:*)" "Bash(head:*)" "Bash(tail:*)" "Bash(wc:*)" \
      "$EXTRA_TOOL" \
    --no-session-persistence --output-format json < /dev/null > "$LOG" 2> "$BASE/inbox/$RUN/agent.err" )
AGENT_EXIT=$?
say "agent exit $AGENT_EXIT"

# --- 3. bring the branch home (this script, not the agent) and tell the owner --------------------
COMMITS="$(git -C "$CLONE" rev-list --count "$BASE_SHA"..HEAD 2>/dev/null || echo 0)"
FLAGS=""
if [ "$COMMITS" != 0 ]; then
  # Refuse a branch that touches what the agent was told to leave alone, or carries AI trailers.
  TOUCHED="$(git -C "$CLONE" diff --name-only "$BASE_SHA"..HEAD)"
  if print -r -- "$TOUCHED" | grep -q -E '^(\.github/|scripts/|services/|site/vercel\.json|rust/crates/[^/]+/build\.rs|.*\.plist$|.*(update|sign|telemetry)[^/]*\.rs$)'; then FLAGS="$FLAGS protected-files"; fi
  if git -C "$CLONE" log --format=%B "$BASE_SHA"..HEAD | grep -q -i -E 'co-authored-by|claude-session|generated with'; then FLAGS="$FLAGS trailers"; fi
  git -C "$REPO" fetch -q "$CLONE" "$BRANCH:$BRANCH" 2>/dev/null && say "branch $BRANCH is in the main checkout ($COMMITS commit(s))$FLAGS" || { say "could not fetch the branch"; FLAGS="$FLAGS fetch-failed"; }
fi
REPORT="$INBOX/report.md"; [ -f "$REPORT" ] || FLAGS="$FLAGS no-report"

EMAIL="$(python3 -c 'import json,sys,re; a=json.load(open(sys.argv[1])).get("notify_email",""); print(a if re.fullmatch(r"[^@\s<>\"]+@[^@\s<>\"]+\.[A-Za-z]{2,}", a) else "")' "$CONF" 2>/dev/null)"
if [ -n "$EMAIL" ] && [ $SELFTEST = 0 -o "${SIGIL_FEEDBACK_SELFTEST_EMAIL:-0}" = 1 ]; then
  SUBJECT="Sigil feedback: $NEW new report(s), $COMMITS fix commit(s)"
  BODY="Run $RUN
New reports: $NEW ($CODES)
Fix commits: $COMMITS on branch $BRANCH (local only, not pushed, not released)
Agent exit code: $AGENT_EXIT${FLAGS:+
Needs a look before merging:$FLAGS}
Report: $REPORT
To review: git -C $REPO log --stat main..$BRANCH"
  # A second, separate model call whose only tool is sending mail. Its whole input is the text
  # above, built by this script from numbers and support codes: no report text reaches it.
  ( cd "$BASE" && claude -p "Send exactly one email with the Gmail send tool, then reply with the single word sent. Recipient: $EMAIL
Subject: $SUBJECT
Body, verbatim, plain text:
$BODY" \
      --model haiku --max-budget-usd 1 --permission-mode dontAsk --permission-prompts none \
      --setting-sources project --settings '{"disableAllHooks": true}' --disable-slash-commands --tools "" \
      --allowedTools "mcp__claude_ai_Gmail__send_message" \
      --no-session-persistence --output-format json < /dev/null > "$BASE/inbox/$RUN/mail.json" 2> "$BASE/inbox/$RUN/mail.err" )
  say "mail exit $?"
fi
# The clone has served its purpose once the branch is home; keep it only when something went wrong.
[ -z "$FLAGS" ] && rm -rf "$CLONE" "$SETTINGS" "$BASE/work/$RUN.mcp.json"
say "run $RUN done"
