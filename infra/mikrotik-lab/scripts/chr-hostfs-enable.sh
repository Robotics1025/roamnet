#!/usr/bin/env bash
# Enable host filesystem passthrough (/home/robotics1025/roamnet-lab) into CHR.
# This is a COLD-PLUG change: it gracefully shuts down and restarts the VM.
# The guest must mount it with: mount -t 9p -o trans=virtio roamnet-lab /mnt/roamnet-lab
set -euo pipefail
LAB_DIR="/home/robotics1025/roamnet-lab"
SNIPPET="${LAB_DIR}/virt/chr-hostfs.xml"
DOMDUMP="${LAB_DIR}/virt/chr-domain-with-hostfs.xml"

virsh -c qemu:///system dumpxml roamnet-chr > "$DOMDUMP"
python3 - "$DOMDUMP" "$SNIPPET" <<'PY'
import sys
from pathlib import Path
dom = Path(sys.argv[1]).read_text()
snippet = Path(sys.argv[2]).read_text().strip()
if "<filesystem" in dom:
    print("host filesystem passthrough already present")
else:
    dom = dom.replace("  </devices>", f"    {snippet}\n  </devices>")
    Path(sys.argv[1]).write_text(dom)
    print("added 9p filesystem device to", sys.argv[1])
PY

echo "Shutting down CHR for cold plug..."
virsh -c qemu:///system shutdown roamnet-chr
for _ in $(seq 1 30); do
  [[ "$(virsh -c qemu:///system domstate roamnet-chr 2>/dev/null)" == "shut off" ]] && break
  sleep 2
done
virsh -c qemu:///system define "$DOMDUMP"
virsh -c qemu:///system start roamnet-chr
echo "CHR restarted with 9p share 'roamnet-lab'."
