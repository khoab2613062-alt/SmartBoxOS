#!/system/bin/sh
set -eu
BASE=/tmp/storageos-v02
[ "$#" = 3 ]
command -v nohup >/dev/null
mkdir "$BASE/lock" || { echo 'Another session or stale lock; reboot recovery'; exit 1; }
nohup sh "$BASE/session.sh" "$@" </dev/null >"$BASE/session.log" 2>&1 &
echo "Detached test PID $!; ADB may disconnect."
