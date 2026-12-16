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
FILTERED_PKGS="$(cmd package list packages --user 0 | grep -Eo "$(cat "$FILTER_FILE" 2>/dev/null)")"
if [ -n "$FILTERED_PKGS" ]; then
    ui_print " game installed:"
    echo "$FILTERED_PKGS" | while read -r line; do
        pkg="${line#package:}"
        ui_print "  - $pkg"
    done
else
    ui_print " No game detected"
    ui_print " Add game list manually in webui!"
fi
echo "$FILTERED_PKGS" | sed 's/package://g' > "$FILTER_FILE"
sleep 0.3
ui_print ""
ui_print "======================================"
ui_print "              BINARY SETUP             "
ui_print "======================================"
case "$ARCH" in
    arm64) BIN_NAME="licking-thermal-arm64" ;;
    arm)   BIN_NAME="licking-thermal-arm" ;;
    *)     abort "! Unsupported architecture: $ARCH" ;;
esac
ui_print " Architecture : $ARCH"
mv -f "$MODPATH/system/bin/$BIN_NAME" "$MODPATH/system/bin/licking-thermal"
rm -f "$MODPATH/system/bin/licking-thermal-arm" "$MODPATH/system/bin/licking-thermal-arm64"
set_perm "$MODPATH/system/bin/licking-thermal" 0 0 0755
ui_print " Installed    : /system/bin/licking-thermal"
sleep 0.3
ui_print ""
ui_print "======================================"
ui_print "             FINALIZATION              "
ui_print "======================================"
ui_print " Installation completed successfully"
ui_print " Completed at : $(date '+%d %b %Y - %H:%M %Z')"
ui_print " Dont forget to join my telegram channel"
ui_print "======================================"