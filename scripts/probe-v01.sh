#!/system/bin/sh
# Read-only diagnostic; never mounts or writes a block device.
echo '=== identity ==='
id; uname -a
for p in ro.product.device ro.build.product ro.product.model ro.bootloader ro.boot.verifiedbootstate ro.bootmode; do printf '%s=' "$p"; getprop "$p"; done
echo '=== memory ==='; cat /proc/meminfo
echo '=== mounts ==='; cat /proc/mounts
echo '=== UDC ==='
for d in /sys/class/udc/*; do
 [ -d "$d" ] || continue; echo "$d"
 for f in state current_speed maximum_speed; do [ ! -r "$d/$f" ] || { printf '%s=' "$f"; cat "$d/$f"; }; done
done
echo '=== configfs ==='
for d in /config/usb_gadget /sys/kernel/config/usb_gadget; do
 [ -d "$d" ] || continue; ls -la "$d"
 for g in "$d"/*; do [ ! -f "$g/UDC" ] || { echo "$g"; cat "$g/UDC"; ls -la "$g/functions"; }; done
done
echo '=== legacy gadget ==='; ls -la /sys/class/android_usb/ 2>/dev/null
echo '=== relevant kernel config ==='
if [ -r /proc/config.gz ]; then zcat /proc/config.gz | grep -E 'CONFIG_(USB_GADGET|USB_CONFIGFS|USB_DWC3|USB_MASS_STORAGE|USB_F_MASS_STORAGE|USB_F_TCM|TARGET_CORE|CONFIGFS_FS|SCSI_UFS|DEVTMPFS|TMPFS)' ; else echo 'No /proc/config.gz'; fi
echo '=== block devices (read-only inventory) ==='; cat /proc/partitions; ls -l /dev/block/by-name /dev/block/platform/*/by-name 2>/dev/null
echo '=== power ==='; for d in /sys/class/power_supply/*; do [ ! -f "$d/uevent" ] || { echo "$d"; cat "$d/uevent"; }; done
echo '=== kernel USB/UFS messages ==='; dmesg | grep -iE 'dwc3|udc|gadget|superspeed|ufshcd|ufs' | tail -n 120
