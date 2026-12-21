# Network topology

All three libvirt networks use `<forward mode='none'/>` (host-only, no NAT to your home network).

```mermaid
flowchart LR
  subgraph Host["Ubuntu 24.04 host (robotics1025)"]
    OC["OpenCode agent"]
    WRAP["mcp-mikrotik-wrapper.sh<br/>(stdio, reads 0600 secrets.env)"]
    BR0["br-roam-mgmt<br/>10.99.0.1/24"]
    BR1["br-roam-wan<br/>10.99.1.1/24"]
    BR2["br-roam-lan<br/>10.99.2.1/24"]
    PBR["podman bridge roamnet-lab<br/>10.99.3.0/24 (internal)"]
    FR["roamnet-freeradius .10"]
    PG["roamnet-postgres .11"]
    API["roamnet-fastapi .12"]
    MC["roamnet-mcp .13 (prepared)"]
  end

  subgraph CHR["roamnet-chr VM - RouterOS 7.24.8 (768 MiB, 2 vCPU)"]
    E1["ether1-mgmt<br/>10.99.0.2/24"]
    E2["ether2-wan<br/>10.99.1.2/24"]
    E3["ether3-lan<br/>10.99.2.2/24<br/>hotspot + DHCP"]
  end

  OC --> WRAP -->|HTTPS 10.99.0.2:443| E1
  WRAP -.->|credential source| SE[["etc/secrets.env 0600"]]
  E1 --- BR0
  E2 --- BR1
  E3 --- BR2
  E2 -->|default route via| BR1
  E1 -->|route 10.99.3.0/24 via host| BR0
  BR0 --> PBR
  PBR --- FR
  PBR --- PG
  PBR --- API
  PBR --- MC
  FR -.->|RADIUS 1812/udp| E1
```

## Isolation notes

- No libvirt network forwards to `wlp2s0` or `enp0s31f6`; the lab cannot reach your production/home LAN or the internet by default.
- Podman network is `--internal`: no published ports, no outbound NAT.
- VNC listens on `127.0.0.1` only; RouterOS `www-ssl` and `ssh` are limited to `10.99.0.0/24`.
- VirtualBox modules remain loaded; no change was made to them.
