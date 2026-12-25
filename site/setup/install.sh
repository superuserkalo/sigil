#!/bin/sh
# Installs the config into Deadlock on Linux. ./install.sh --uninstall takes it out.
exec python3 "$(dirname "$0")/setup/setup.py" "$@"
