# Startup, shutdown and routine operations

## Start

```bash
~/roamnet-lab/scripts/lab-up.sh
```

Starts libvirtd, all three `roamnet-*` networks (if stopped), the CHR VM, and the four `roamnet-*` Podman containers. Regenerates 0600 env/config files first.

## Stop

```bash
~/roamnet-lab/scripts/lab-down.sh
```

Stops only `roamnet-*` containers and gracefully shuts down `roamnet-chr`. Volumes and the VM disk are preserved. Your Kannel/SMPPsim/Kali containers are never touched.

## CHR management

- Management IP: `10.99.0.2`
- SSH (from host only): `ssh -i <your key> admin@10.99.0.2` — password stored in `etc/secrets.env`
- REST: `https://10.99.0.2/rest/...` with `mcp-admin` (self-signed cert; MCP uses `MIKROTIK_INSECURE=true`)
- Serial console: `sudo virsh console roamnet-chr` (Ctrl+] to exit)
- VNC: `virt-viewer --connect qemu+ssh://localhost/system roamnet-chr` or `vnc://127.0.0.1:5900`

## Common RouterOS examples through MCP (Code Mode)

```js
await tools.mikrotik_roamnet.mikrotik_system_overview({})
await tools.mikrotik_roamnet.mikrotik_print({ path: "/ip/hotspot/user" })
await tools.mikrotik_roamnet.mikrotik_add({
  path: "/ip/hotspot/user",
  properties: { name: "test-user", password: "…", profile: "default" },
})
await tools.mikrotik_roamnet.mikrotik_print({ path: "/ip/hotspot/active" })
await tools.mikrotik_roamnet.mikrotik_set({
  path: "/queue/simple", where: { name: "test-limit" },
  properties: { "max-limit": "1M/1M" },
})
await tools.mikrotik_roamnet.mikrotik_backup({ name: "lab-before-change" })
```

## FreeRADIUS test

```bash
source ~/roamnet-lab/etc/secrets.env
podman exec roamnet-freeradius /opt/bin/radtest roamnet-test "$TEST_USER_PASSWORD" 127.0.0.1 0 testing123

# End-to-end through the isolated management bridge (CHR's path):
podman run --rm --network host docker.io/freeradius/freeradius-server:3.2.11-alpine \
  /opt/bin/radtest roamnet-test "$TEST_USER_PASSWORD" 10.99.0.1 0 "$FREERADIUS_SECRET"
```

Expected: `Access-Accept`.

## Backups

```bash
# RouterOS files are on the VM disk:
~/roamnet-lab/backups/   # optional host-side copies of .rsc exports
```

Use the MCP `mikrotik_backup` tool before risky changes; it writes `.backup` and `.rsc` files on the router.

## Health checks

```bash
sudo -n virsh domstate roamnet-chr
sudo -n virsh net-list
podman ps --filter name=roamnet-
opencode mcp list
ping -c 2 10.99.0.2
```
