#!/bin/sh
# Run inside an isolated D-Bus session and X display with no real review data.
set -eu

binary=${1:?pass the path to the built Reviewer executable}
profile=$(mktemp -d)
pid=
cleanup() {
    if [ -n "$pid" ]; then
        kill "$pid" 2>/dev/null || :
        wait "$pid" 2>/dev/null || :
    fi
    rm -rf "$profile"
}
trap cleanup EXIT
export HOME="$profile" XDG_DATA_HOME="$profile/data" XDG_CONFIG_HOME="$profile/config"
export XDG_CACHE_HOME="$profile/cache" XDG_RUNTIME_DIR="$profile/run" GDK_BACKEND=x11
mkdir -m 700 "$XDG_RUNTIME_DIR"
unset GH_TOKEN GITHUB_TOKEN GH_CONFIG_DIR

"$binary" &
pid=$!
data="$XDG_DATA_HOME/dev.elph.reviewer"
for _ in $(seq 1 60); do
    kill -0 "$pid"
    if [ -s "$data/reviewer.sqlite3" ] && xdotool search --onlyvisible --name '^Reviewer$' >/dev/null; then
        break
    fi
    sleep 1
done
test -s "$data/reviewer.sqlite3"
xdotool search --onlyvisible --name '^Reviewer$'
test ! -e "$data/agents.sock"

# A second desktop launch must focus the existing process and exit.
timeout 15 "$binary"
kill -0 "$pid"
# The stdio bridge must still work while the desktop owns the instance lock.
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' |
    timeout 15 "$binary" --mcp | grep -q '"get_current_view"'
