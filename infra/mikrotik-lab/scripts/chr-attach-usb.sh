#!/usr/bin/env bash
# Hot-attach or detach a host USB device to/from roamnet-chr.
# Usage: chr-attach-usb.sh attach|detach [xml-file]
set -euo pipefail
LAB_DIR="/home/robotics1025/roamnet-lab"
ACTION="${1:-attach}"
XML="${2:-${LAB_DIR}/virt/chr-usb-webcam.xml}"

case "$ACTION" in
  attach)
    virsh -c qemu:///system attach-device roamnet-chr "$XML" --live --config
    echo "Attached USB device from $XML (live + config)"
    ;;
  detach)
    virsh -c qemu:///system detach-device roamnet-chr "$XML" --live --config
    echo "Detached USB device from $XML (live + config)"
    ;;
  *)
    echo "Usage: $0 attach|detach [xml-file]" >&2
    exit 2
    ;;
esac
