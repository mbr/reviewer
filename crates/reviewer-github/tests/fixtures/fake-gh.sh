#!/bin/sh
set -eu

# Each test links this script into its own request and response directory.
cd "${0%/*}"
n=$(cat counter 2>/dev/null || echo 0)
n=$((n + 1))
echo "$n" > counter
printf '%s\n' "$@" > "req-$n.args"
cat > "req-$n.stdin"
if [ ! -f "resp-$n.exit" ]; then
    echo "fake gh: no response queued for call $n" >&2
    exit 99
fi
if [ -f "resp-$n.sleep" ]; then sleep "$(cat "resp-$n.sleep")"; fi
if [ -f "resp-$n.stdout" ]; then cat "resp-$n.stdout"; fi
if [ -f "resp-$n.stderr" ]; then cat "resp-$n.stderr" >&2; fi
exit "$(cat "resp-$n.exit")"
