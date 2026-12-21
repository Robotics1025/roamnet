# IP address allocation (10.99.0.0/16)

| Network / device | Address | Role |
|---|---|---|
| `br-roam-mgmt` (host) | 10.99.0.1/24 | Host side of isolated management network; DHCP 10.99.0.50–99 during bootstrap only |
| CHR `ether1-mgmt` | **10.99.0.2/24** | Documented management IP; SSH + REST HTTPS |
| `br-roam-wan` (host) | 10.99.1.1/24 | Simulated upstream for lab WAN |
| CHR `ether2-wan` | 10.99.1.2/24 | Lab WAN; default gateway 10.99.1.1 |
| `br-roam-lan` (host) | 10.99.2.1/24 | Host side of lab LAN |
| CHR `ether3-lan` | 10.99.2.2/24 | Hotspot server + DHCP server |
| Hotspot client pool | 10.99.2.100–200/24 | Lab clients |
| Podman `roamnet-lab` | 10.99.3.0/24 | Internal-only service network, gateway 10.99.3.1 |
| `roamnet-freeradius` | 10.99.3.10 | RADIUS auth/acct (1812/1813 UDP, unpublished) |
| `roamnet-postgres` | 10.99.3.11 | PostgreSQL (5432, unpublished) |
| `roamnet-fastapi` | 10.99.3.12 | RoamNet FastAPI backend (unpublished) |
| `roamnet-mcp` | 10.99.3.13 | Prepared MCP container (stdio) |
| CHR → services route | 10.99.3.0/24 via 10.99.0.1 | Configured on CHR, but rootless Podman's internal bridge is not host-routable |
| RADIUS published endpoint | 10.99.0.1:1812/udp | FreeRADIUS port published only on the isolated management bridge; CHR RADIUS client uses this address |

Bootstrap note: CHR initially leases 10.99.0.97/24 via DHCP from libvirt. `scripts/bootstrap-router.sh` replaces that with the static 10.99.0.2/24 shown above.

No address in this table overlaps your existing Docker/Podman bridges (172.16–172.31/16, 192.168.x) or your Wi-Fi subnet (192.168.1.0/24).
