#!/usr/bin/env bash
set -euo pipefail

# Refresh the data behind sigilmods.app/deadlock-config from Sigil's own engine, so the page and
# the app agree:
#   site/data/configs/perf.json        the community performance configs (GPL ones with their
#                                      settings, GameBanana ones as links), groups, versions
#   site/data/configs/convars.json     Valve's facts for every convar a retail game has
#   site/data/configs/crosshairs.json  a snapshot of the community crosshair library (most used)
#   site/data/configs/crosshair-codes.json  the game's DL. share code for each of those crosshairs
#   site/data/configs/commands.json    Valve's console commands a retail client runs (for binds)
#   site/data/configs/hud-mods.json    the most downloaded Deadlock HUD mods on GameBanana (names
#                                      and links; mods with content ratings are left out)
# Network: GitHub (the configs and Valve's lists, as the app fetches them), Sigil's own Worker (the
# public crosshair list), api.deadlock-api.com (share codes, crosshair values only) and
# GameBanana's public API. Run it by hand, then review and commit.
#
# CARGO_TARGET_DIR is honoured; set it to keep this build away from another checkout's target.

cd "$(dirname "${BASH_SOURCE[0]}")/.."

OUT="site/data/configs"
mkdir -p "$OUT"

(
  cd rust
  DAH_SITE_OUT="$PWD/../$OUT" \
    cargo test -q -p deadlock-core --test site_export -- --ignored export_site_configs --exact
)

WORKER="https://sigil-telemetry.gantchevkaloyan.workers.dev"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' rust/Cargo.toml | head -n 1)"
curl -fsS -H "x-sigil-client: 1" -H "x-sigil-version: ${VERSION:-0.1.0}" \
  "$WORKER/v1/crosshairs?sort=used" | python3 -I scripts/site-export-data.py crosshairs > "$OUT/crosshairs.json"
# The game's DL. share code for each of them (api.deadlock-api.com, crosshair values only).
python3 -I scripts/site-crosshair-codes.py

curl -fsS "https://raw.githubusercontent.com/SteamTracking/GameTracking-Deadlock/master/DumpSource2/commands.txt" |
  python3 -I scripts/site-export-data.py commands > "$OUT/commands.json"

curl -fsS "https://gamebanana.com/apiv11/Mod/Index?_nPerpage=40&_aFilters%5BGeneric_Category%5D=31713&_sSort=Generic_MostDownloaded" |
  python3 -I scripts/site-export-data.py hudmods > "$OUT/hud-mods.json"

echo "Wrote perf.json, convars.json, crosshairs.json, crosshair-codes.json, commands.json and hud-mods.json in $OUT"
