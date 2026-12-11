#!/bin/sh
# Local stand-in for codex exec. The two processes must overlap to finish.
set -eu
state=$(dirname "$0")
mode=style
peer=reverse
report=
while [ "$#" -gt 0 ]; do
    case "$1" in
        --search) mode=reverse; peer=style ;;
        -o) shift; report=$1 ;;
    esac
    shift
done
cat > "$state/$mode.input"
pwd > "$state/$mode.cwd"
touch "$state/$mode.started"
tries=0
until [ -f "$state/$peer.started" ]; do
    tries=$((tries + 1))
    [ "$tries" -lt 100 ] || exit 20
    sleep 0.05
done
awk 'BEGIN { for (i = 0; i < 512; i++) print "BACKEND_STDOUT", i }'
echo "BACKEND_STDERR" >&2
echo "COMPLETE_REPORT_$mode" > "$report"
if [ -f "$state/empty-$mode" ]; then : > "$report"; fi
if [ -f "$state/fail-$mode" ]; then exit 9; fi
