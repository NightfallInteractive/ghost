#!/bin/bash
# Run from the repository root. Requires D-Bus, gdbus, and GNOME Keyring.
set -euo pipefail

for tool in cargo dbus-run-session gdbus gnome-keyring-daemon; do
    command -v "$tool" >/dev/null || { printf 'Missing required tool: %s\n' "$tool" >&2; exit 1; }
done

session=$(mktemp -d /tmp/ghost-profile.XXXXXXXX)
trap 'rm -rf -- "$session"' EXIT
mkdir -m 700 "$session"/{home,data,config,cache,runtime,control}

# No service directories or includes. Only our explicit provider can start on this bus.
cat > "$session/bus.conf" <<EOF
<busconfig>
  <type>session</type>
  <listen>unix:path=$session/bus</listen>
  <auth>EXTERNAL</auth>
  <policy context="default">
    <allow send_destination="*"/>
    <allow receive_sender="*"/>
    <allow own="*"/>
  </policy>
</busconfig>
EOF

GHOST_PROFILE_TEST_SESSION="$session" dbus-run-session --config-file "$session/bus.conf" -- bash -euo pipefail -c '
    session=$GHOST_PROFILE_TEST_SESSION
    printf %s ghost-disposable-test-keyring | env -i PATH="$PATH" \
        DBUS_SESSION_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS" \
        HOME="$session/home" XDG_DATA_HOME="$session/data" XDG_CONFIG_HOME="$session/config" \
        XDG_CACHE_HOME="$session/cache" XDG_RUNTIME_DIR="$session/runtime" \
        gnome-keyring-daemon --foreground --components=secrets --unlock --control-directory="$session/control" &
    daemon=$!
    trap '\''kill "$daemon" 2>/dev/null || true; wait "$daemon" 2>/dev/null || true'\'' EXIT
    gdbus wait --session --timeout 10 org.freedesktop.secrets
    cargo test --locked -p ghost-identity --test linux_profile -- --ignored
'
