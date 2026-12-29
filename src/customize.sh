#!/system/bin/sh

ui_print "======================================"
ui_print "           MODULE INFORMATION          "
ui_print "======================================"
ui_print " Name       : $(grep_prop name "${TMPDIR}/module.prop")"
sleep 0.1
ui_print " Version    : $(grep_prop version "${TMPDIR}/module.prop")"
sleep 0.1
ui_print " Author     : $(grep_prop author "${TMPDIR}/module.prop")"
sleep 0.2
ui_print ""
ui_print "======================================"
ui_print "           DEVICE INFORMATION          "
ui_print "======================================"
ui_print " Model      : $(getprop ro.product.model)"
sleep 0.1
ui_print " Brand      : $(getprop ro.product.manufacturer)"
sleep 0.1
ui_print " Board      : $(getprop ro.product.board)"
sleep 0.1
ui_print " Android    : $(getprop ro.build.version.release)"
sleep 0.1
ui_print " Kernel     : $(uname -r)"
sleep 0.1
ui_print " CPU        : $(getprop ro.hardware)"
sleep 0.1
ui_print " RAM        : $(free | awk '/Mem:/ {print $2}') kB"
sleep 0.2
ui_print ""
ui_print "======================================"
ui_print "           ROOT ENVIRONMENT            "
ui_print "======================================"
if [ "$APATCH" ]; then
    ROOT_METHOD="APatch"
    ROOT_VERSION="$APATCH_VER ($APATCH_VER_CODE)"
elif [ "$KSU" ]; then
    if [ "$KSU_NEXT" ]; then
        ROOT_METHOD="KernelSU Next"
        ROOT_VERSION="$KSU_KERNEL_VER_CODE ($KSU_VER_CODE)"
    else
        ROOT_METHOD="KernelSU"
        ROOT_VERSION="$KSU_KERNEL_VER_CODE ($KSU_VER_CODE)"
    fi
elif [ "$MAGISK_VER_CODE" ]; then
    ROOT_METHOD="Magisk"
    ROOT_VERSION="$MAGISK_VER ($MAGISK_VER_CODE)"
else
    ROOT_METHOD="Unknown"
    ROOT_VERSION="N/A"
fi
ui_print " Method     : ${ROOT_METHOD}"
ui_print " Version    : ${ROOT_VERSION}"
sleep 0.3
ui_print ""
ui_print "======================================"
ui_print "           PACKAGE FILTER              "
ui_print "======================================"
ui_print " Scanning game installed..."
sleep 0.3
FILTER_FILE="$MODPATH/PornArchive/PornCategories.txt"
FILTERED_PKGS=""
if [ -s "$FILTER_FILE" ]; then
    FILTERED_PKGS="$(cmd package list packages --user 0 | sed 's/^package://' | grep -Fxf "$FILTER_FILE")"
fi
GAME_PKGS="$(cmd package query-activities --brief -a android.intent.action.MAIN -c android.intent.category.GAME 2>/dev/null | sed -n 's#^[[:space:]]*\([^/[:space:]]\+\)/.*#\1#p' | sort -u)"
if [ -z "$GAME_PKGS" ]; then
    GAME_PKGS="$(cmd package query-activities --brief -a android.intent.action.MAIN --category android.intent.category.GAME 2>/dev/null | sed -n 's#^[[:space:]]*\([^/[:space:]]\+\)/.*#\1#p' | sort -u)"
fi
ALL_PKGS="$(printf '%s\n%s\n' "$FILTERED_PKGS" "$GAME_PKGS" | sed '/^[[:space:]]*$/d' | sort -u)"
if [ -n "$ALL_PKGS" ]; then
    ui_print " game installed:"
    echo "$ALL_PKGS" | while read -r pkg; do
        ui_print "  - $pkg"
    done
else
    ui_print " No game detected"
    ui_print " Add game list manually in webui!"
fi
printf '%s\n' "$ALL_PKGS" > "$FILTER_FILE"
sleep 0.3
ui_print ""
ui_print "======================================"
ui_print "              BINARY SETUP             "
ui_print "======================================"
case "$ARCH" in
    arm64) BIN_NAME="LickT-arm64" ;;
    arm)   BIN_NAME="LickT-arm" ;;
    *)     abort "! Unsupported architecture: $ARCH" ;;
esac
ui_print " Architecture : $ARCH"
BIN_PATH="$MODPATH/system/bin/$BIN_NAME"
BIN_SHA="$BIN_PATH.sha256"
if [ ! -f "$BIN_PATH" ]; then
    abort "! Binary not found: $BIN_NAME"
fi
if [ -f "$BIN_SHA" ]; then
    EXPECTED="$(awk '{print $1}' "$BIN_SHA")"
    ACTUAL="$(sha256sum "$BIN_PATH" | awk '{print $1}')"
    if [ -n "$EXPECTED" ] && [ "$ACTUAL" = "$EXPECTED" ]; then
        ui_print " SHA256       : verified"
    else
        ui_print "! SHA256 mismatch for $BIN_NAME"
        ui_print "! The module may be corrupted. Re-download and retry."
        abort "! Checksum verification failed"
    fi
else
    ui_print " SHA256       : not present, skipped"
fi
mv -f "$BIN_PATH" "$MODPATH/system/bin/LickT" || abort "! Failed to install $BIN_NAME"
rm -f "$MODPATH/system/bin/LickT-arm" "$MODPATH/system/bin/LickT-arm64" \
      "$MODPATH/system/bin/LickT-arm.sha256" "$MODPATH/system/bin/LickT-arm64.sha256"
set_perm "$MODPATH/system/bin/LickT" 0 0 0755 || abort "! Failed to set binary permissions"
ui_print " Installed    : /system/bin/LickT"
sleep 0.3
ui_print ""
ui_print "======================================"
ui_print "             FINALIZATION              "
ui_print "======================================"
previous=/data/adb/modules/LickingT
if [ -d "$previous" ] && [ "$(cd "$previous" && pwd -P)" != "$(cd "$MODPATH" && pwd -P)" ]; then
    (
        umask 077
        preserve() {
            src="$previous/$1"
            dst="$MODPATH/$1"
            [ ! -L "$src" ] && [ ! -L "$dst" ] || exit 1
            [ -e "$src" ] || return 0
            [ -f "$src" ] && [ ! -e "$dst" ] && cp "$src" "$dst" && cmp -s "$src" "$dst" || exit 1
        }
        if [ -e "$previous/.recovery" ] || [ -L "$previous/.recovery" ]; then
            [ -d "$previous/.recovery" ] && [ ! -L "$previous/.recovery" ] && mkdir "$MODPATH/.recovery" || exit 1
            for name in baseline supplement extended initialized profile charge boot queue policy profile.expired charge.expired legacy.review legacy.boot legacy.archive; do
                preserve ".recovery/$name"
            done
        fi
        for name in CurrentState CurrentZoneState CurrentAggHalState HalMountFallback chargebackup.txt thermal.conf zpolicy AppConfigs.txt; do
            preserve "$name"
        done
    ) || abort "! Failed to preserve recovery data. Retry the update in Balance mode."
fi
touch "$MODPATH/skip_mountify"
if [ "$KSU" = "true" ] || [ "$APATCH" = "true" ]; then
    ui_print " Configuring systemless mount"
    touch "$MODPATH/skip_mount"
    BIN_PATH="/data/adb/modules/LickingT/system/bin"
    manager_paths="/data/adb/ap/bin /data/adb/ksu/bin"
    for dir in $manager_paths; do
        [ -d "$dir" ] && {
            ln -sf "$BIN_PATH/LickT" "$dir/LickT"
            ui_print "  + $dir/LickT -> $BIN_PATH/LickT"
        }
    done
fi
ui_print " Installation completed successfully"
ui_print " Completed at : $(date '+%d %b %Y - %H:%M %Z')"
ui_print " Dont forget to join my telegram channel"
ui_print "======================================"
