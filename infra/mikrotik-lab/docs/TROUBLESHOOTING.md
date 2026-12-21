# Troubleshooting

| Symptom | Check | Fix |
|---|---|---|
| `virsh` says "a password is required" | `sudo -n -l` | Only commands listed in `docs/../etc/roamnet-sudoers` are allowed. Reinstall the drop-in if you changed it: `sudo install -o root -g root -m 0440 ~/roamnet-lab/etc/roamnet-sudoers /etc/sudoers.d/roamnet-lab && sudo visudo -c`. |
| `roamnet-chr` won't start | `sudo -n virsh domstate roamnet-chr`, `dmesg | grep kvm`, `ls -l /dev/kvm` | Ensure `libvirtd` is active and the three `roamnet-*` networks are started. VirtualBox modules are loaded but coexist here. |
| CHR console shows nothing | `sudo -n virsh domdisplay roamnet-chr` | This image's serial console stayed silent during bootstrap; management over SSH/REST works. Use VNC on 127.0.0.1 for graphical access. |
| Cannot reach 10.99.0.2 | `ip -br addr | grep br-roam`, `sudo -n virsh net-dhcp-leases roamnet-mgmt` | Management is only from the host bridge 10.99.0.1. Bootstrap initially uses DHCP (10.99.0.97); after bootstrap the static IP is 10.99.0.2. |
| MCP shows `failed: Connection closed` | `opencode mcp list`, run the wrapper manually and inspect stderr | Check `etc/secrets.env` exists with mode 0600, `dist/src/index.js` exists, and `curl -sk https://10.99.0.2/rest/system/resource` works with `mcp-admin`. |
| MCP auth 401 | `curl -sk -u mcp-admin:<pw> https://10.99.0.2/rest/system/resource` | Verify `/user` in RouterOS and that `www-ssl` is restricted to 10.99.0.0/24. Rotate password in secrets.env and on router together. |
| RADIUS test rejected | `podman logs roamnet-freeradius`, check mounted `clients.conf` | Ensure the client IP/secret matches (`10.99.0.2` or `10.99.3.0/24`) and the users file was regenerated after password changes. |
| Podman service has no connectivity | `podman network inspect roamnet-lab` | Network is intentionally `--internal`: no published ports and no internet. This is expected. |
| Disk nearly full | `df -h /` | The qcow2 is thin (~45 MiB). Avoid large backups; prune unused podman images only after checking they are not used by existing containers. |
| OpenCode tools not visible after config edit | `opencode service status`, `/reload` in OpenCode | Config changes normally reload live; `/reload` forces it. Do not restart the background service unless unhealthy. |

Never expose RouterOS API (`www-ssl`, `api`, `api-ssl`) outside `10.99.0.0/24`, and never place credentials in Git.
