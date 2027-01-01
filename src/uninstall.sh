#!/system/bin/sh

# Reboot already dropped the tweaks and mounts; only the removed package persists.
(
  until [ "$(getprop sys.boot_completed)" = "1" ]; do sleep 5; done
  cmd package install-existing com.xiaomi.joyose
) >/dev/null 2>&1 &
rm -rf /data/adb/.config/LickingT
rm -f /data/adb/ap/bin/LickT /data/adb/ksu/bin/LickT
