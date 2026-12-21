# Installation record

Performed on Ubuntu 24.04.5 LTS, x86_64, kernel 6.17.0-40-generic, 8 CPUs / 7.6 GiB RAM (1.3 GiB free at start), 28 GiB disk free.

## Pre-install audit (verified, unchanged)

- Hardware virtualization: Intel VT-x (`vmx`), `/dev/kvm` present, `kvm_intel` loaded, bare metal (`systemd-detect-virt` = none).
- VirtualBox `vboxdrv/vboxnetflt/vboxnetadp` also loaded — left untouched.
- libvirt 10.0.0, QEMU 8.2.2, Podman 4.9.3, Node 22.23.2, npm 10.9.8, Python 3.12.3, pexpect 4.9.0 already installed.
- Existing containers preserved: `mtn-smsc`, `airtel-smsc` (exited), `pensive_kare` (running). Existing `postgres-data` volume and default `podman` network untouched.
- OpenCode global config had `my-python-mcp` in the wrong place (outside `mcp.servers`, already failing). Left as-is.

## Steps performed

1. Created `~/roamnet-lab` and mode-0600 `etc/secrets.env` with random credentials.
2. Created scoped sudoers drop-in; installed to `/etc/sudoers.d/roamnet-lab` (root-owned, 0440, `visudo -c` OK). Only lab-specific `systemctl`/`virsh` commands are NOPASSWD.
3. Downloaded official `chr-7.24.8.img.zip` (43.21 MB) from `download.mikrotik.com` and verified SHA256 `8e3592e2…f04752`. Converted to qcow2 and resized to 8 GiB (thin, ~45 MiB actual).
4. Started `libvirtd`; defined and started autostart networks `roamnet-mgmt` (10.99.0.1/24), `roamnet-wan` (10.99.1.1/24), `roamnet-lan` (10.99.2.1/24), all `forward mode='none'`.
5. Defined and started `roamnet-chr`: 2 vCPU, 768 MiB, 3 virtio NICs, serial console, VNC on 127.0.0.1 only.
6. Bootstrapped RouterOS over SSH from the initial DHCP lease: renamed interfaces, set static IPs, default route, DNS, basic firewall, dedicated `mcp-admin` user/group, disabled plaintext services, enabled HTTPS REST with self-signed certificate restricted to 10.99.0.0/24.
7. Cloned and built RexGuard/MikroTik-MCP in an isolated Node project (`npm install` → `dist/`).
8. Wired it into OpenCode via a wrapper script (no secrets in config) under `mcp.servers.mikrotik-roamnet`.
9. Created internal Podman network `roamnet-lab` 10.99.3.0/24, named volume `roamnet-postgres-data`, generated 0600 env/config files, and prepared four services with static IPs and no published ports. The FastAPI service is a placeholder using an existing local image; see `PLAN.md` — the target backend is Rust/Axum.

## Re-install from scratch

```bash
bash ~/roamnet-lab/scripts/lab-up.sh     # idempotent start
opencode mcp list                        # confirm mikrotik-roamnet connected
```

See `docs/OPERATIONS.md` for shutdown and `docs/TROUBLESHOOTING.md` for recovery.
