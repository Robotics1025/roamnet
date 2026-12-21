# Exposed host and lab resources

This document records how each resource is exposed after the "expose all resources" request.
There are four access paths: **MCP tools in OpenCode**, **VM/container-level passthrough**,
**manual host commands**, and **the GitHub repo**. All commands run as `robotics1025` on the
host. No lab management port is published to the home/Wi-Fi network.

---

## 1. MCP tools in OpenCode (primary path)

`~/.config/opencode/opencode.json` now contains two additional local MCP servers alongside
`mikrotik-roamnet` and `chrome-devtools`:

| Server | Entry point | Roots / scope |
|---|---|---|
| `roamnet-host-resources` | `scripts/mcp-host-resources-wrapper.sh` → `host-resources-mcp/index.mjs` | Host libvirt, Podman, USB, serial, disks, filesystem |
| `host-filesystem` | `npx -y @modelcontextprotocol/server-filesystem@latest /home/robotics1025 /tmp` | Full user home + `/tmp` (read/write) |

### `roamnet-host-resources` tools (10)

| Tool | What it exposes |
|---|---|
| `host_system_info` | hostname, kernel, OS, CPU, RAM, disk, uptime |
| `host_virsh` | any `virsh` command against `qemu:///system`; destructive verbs require `confirm:true` |
| `host_vm_disks` | `qemu-img info` for the CHR qcow2 (uses `-U` because the VM holds the write lock) |
| `host_vm_console` | VNC URI and serial device details for `roamnet-chr` |
| `host_podman` | any `podman` command; destructive verbs require `confirm:true` |
| `host_usb_devices` | `lsusb` output |
| `host_serial_devices` | `/dev/ttyS*`, `/dev/ttyUSB*`, `/dev/serial/by-id/*` and user groups |
| `host_serial_read` | bounded read from a serial device (needs `dialout` group) |
| `host_filesystem_read_text` | read any absolute text file (up to 2 MiB) |
| `host_filesystem_usage` | `du`/`df` for lab paths |

`host-filesystem` adds 18 standard tools: `read_file`, `write_file`, `edit_file`, `list_directory`,
`directory_tree`, `search_files`, `copy_file`, `move_file`, `delete_file`, `create_directory`,
`delete_directory`, `read_multiple_files`, `read_media_file`, `get_file_info`, `list_allowed_directories`,
`append_file`, and others.

Verify with:

```bash
opencode mcp list
```

Expected: `✓ chrome-devtools`, `✓ host-filesystem`, `✓ mikrotik-roamnet`,
`✓ roamnet-host-resources`. The pre-existing broken `my-python-mcp` entry is unchanged.

### Safety guards

- Tool arguments are passed as explicit `argv` to `execFile`; no shell interpolation.
- `virsh destroy/undefine/shutdown/suspend/detach-*` and `podman rm/stop/kill/prune/system/volume/network`
  require `confirm:true`.
- Filesystem MCP roots are `/home/robotics1025` and `/tmp`; `../` escape is blocked by the server.

---

## 2. Resource-by-resource access

### Host filesystem

- **AI:** `host-filesystem` tools or `host_filesystem_read_text`.
- **You:** ordinary shell access to `/home/robotics1025`; lab files under `~/roamnet-lab`.
- **Inside CHR:** opt-in 9p share (see below).

### Host libvirt / KVM

- **AI:** `host_virsh({args:['domstate','roamnet-chr']})` etc. Uses `qemu:///system`.
- **You:** `virsh -c qemu:///system list --all`, `sudo -n virsh ...` for lab-specific scoped commands.
- **Socket:** `/run/libvirt/libvirt-sock` (root:libvirt, mode 0660). `robotics1025` is in `libvirt`,
  so direct `virsh -c qemu:///system` works without a password.

### CHR VM disks

- **AI:** `host_vm_disks({})` → qcow2 format, 8 GiB virtual, ~51 MiB actual.
- **You:** `qemu-img info -U ~/roamnet-lab/images/roamnet-chr.qcow2` (`-U` required while VM runs).
- Snapshots/backups: `mikrotik_backup` on the router writes `.backup` to the guest disk.

### Podman containers

- **AI:** `host_podman({args:['ps','--filter','name=roamnet-']})`.
- **You:** `podman ps -a`, `podman logs roamnet-freeradius`, `podman exec ...`.
- Existing `mtn-smsc`, `airtel-smsc`, `pensive_kare` are visible but not managed by lab scripts.

### USB devices

Current host USB inventory:

| Bus/Device | ID | Device |
|---|---|---|
| 001/002 | `0c45:6717` | Microdia Integrated_Webcam_HD |
| 001/003 | `8087:0a2b` | Intel Bluetooth |
| 001/004 | `0a5c:5832` | Broadcom 5880 |
| 001/001, 002/001 | `1d6b:*` | USB root hubs |

- **AI:** `host_usb_devices({})`.
- **You:** `lsusb`.
- **Into CHR:** hot-plug the webcam with `scripts/chr-attach-usb.sh attach`; detach with `detach`.
  This is live + persistent (`--live --config`).

### Serial devices

- `/dev/ttyS0`–`/dev/ttyS31` exist; no USB-serial adapters (`/dev/ttyUSB*`) are currently present.
- They are owned by `root:dialout` (0660); `robotics1025` is **not yet** in `dialout`.
- **AI:** `host_serial_devices({})` lists them; `host_serial_read({device:'/dev/ttyS4',seconds:2})`
  will fail with permission denied until group membership is applied.
- **Grant access:** run `~/roamnet-lab/scripts/enable-serial-access.sh` once (needs your sudo
  password), then log out/in. No password is stored in the repo or scripts.
- **CHR console:** `virsh -c qemu:///system console roamnet-chr` (Ctrl+] to exit). Note the CHR
  serial console produced no guest output during bootstrap; use SSH/HTTPS at `10.99.0.2`.

---

## 3. VM-level passthrough (opt-in)

### USB hotplug

```bash
~/roamnet-lab/scripts/chr-attach-usb.sh attach    # webcam into CHR
~/roamnet-lab/scripts/chr-attach-usb.sh detach   # return it to the host
```

XML source: `virt/chr-usb-webcam.xml` (PCI slot `0x0b`).

### Host filesystem into CHR (cold plug)

```bash
~/roamnet-lab/scripts/chr-hostfs-enable.sh
# inside RouterOS guest (requires a 9p-capable guest):
#   mount -t 9p -o trans=virtio roamnet-lab /mnt/roamnet-lab
```

The script writes `virt/chr-domain-with-hostfs.xml`, shuts the VM down gracefully, redefines it
with a 9p `<filesystem>` device (PCI slot `0x0c`), and starts it again. Original
`virt/chr-domain.xml` is not modified. RouterOS itself does not include a 9p client, so this is
mainly useful for a Linux guest or a future edge-agent VM in the same lab.

### Containers

The four `roamnet-*` containers remain on the internal `10.99.3.0/24` network. No host socket is
mounted into them. The libvirt socket is exposed through MCP instead, so a container does not
need privileged access to the host.

---

## 4. Manual commands (without MCP)

```bash
# libvirt / KVM
virsh -c qemu:///system list --all
virsh -c qemu:///system domstate roamnet-chr
sudo -n virsh net-list --all

# CHR disk
qemu-img info -U ~/roamnet-lab/images/roamnet-chr.qcow2

# Podman
podman ps -a
podman logs roamnet-freeradius

# USB / serial
lsusb
ls -l /dev/ttyS* /dev/ttyUSB* 2>/dev/null

# Filesystem
du -sh ~/roamnet-lab
```

---

## 5. GitHub repo exposure

Everything in this section is committed under `Robotics1025/roamnet`:

- `infra/mikrotik-lab/docs/RESOURCE-ACCESS.md` — this document
- `infra/mikrotik-lab/host-resources-mcp/index.mjs` — MCP server source
- `infra/mikrotik-lab/scripts/mcp-host-resources-wrapper.sh`
- `infra/mikrotik-lab/virt/chr-usb-webcam.xml`, `virt/chr-hostfs.xml`
- `infra/mikrotik-lab/scripts/chr-attach-usb.sh`, `chr-hostfs-enable.sh`, `enable-serial-access.sh`

Secrets, CHR images, generated env files and runtime logs remain ignored.

---

## 6. What is deliberately NOT exposed

- No RouterOS API, HTTPS, SSH, RADIUS, PostgreSQL or FastAPI port on the host's Wi-Fi interface.
- RADIUS is published only on the isolated management bridge `10.99.0.1:1812/udp`.
- VNC listens on `127.0.0.1` only.
- The user's sudo password is never stored; the group-change script prompts for it interactively.
