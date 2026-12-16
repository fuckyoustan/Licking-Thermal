#!/system/bin/sh
# Licking Thermal service wrapper.
# All logic lives inside the compiled binary; this script only keeps the
# module entry point alive so the WebUI can find it via pgrep.

MODPATH=/data/adb/modules/LickingT
BIN=/system/bin/licking-thermal

[ -x "$BIN" ] || BIN="$MODPATH/system/bin/licking-thermal"
[ -x "$BIN" ] || exit 1

"$BIN" daemon
