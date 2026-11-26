#!/system/bin/sh
BASE=/tmp/storageos-v02
trap 'rmdir "$BASE/lock" 2>/dev/null || true' EXIT
trap '' HUP
"$BASE/storageos" ram-test "$@"
rc=$?
echo "SESSION_EXIT=$rc"
exit "$rc"
