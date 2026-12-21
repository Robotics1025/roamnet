#!/usr/bin/env bash
# Initial RouterOS bootstrap for the isolated RoamNet CHR.
# Run once from the host. Reads credentials from etc/secrets.env (0600).
set -euo pipefail

LAB_DIR="/home/robotics1025/roamnet-lab"
# shellcheck disable=SC1091
source "${LAB_DIR}/etc/secrets.env"

SSH_OPTS=(
  -o StrictHostKeyChecking=accept-new
  -o "UserKnownHostsFile=${LAB_DIR}/etc/ssh_known_hosts"
  -o ConnectTimeout=8
  -o LogLevel=ERROR
)
TARGET="admin@${MIKROTIK_HOST}"

# The CHR starts with DHCP on ether1 and an empty admin password. We first
# discover it on the management bridge, then pin the documented static IP.
DISCOVERED_IP="$(sudo -n virsh net-dhcp-leases roamnet-mgmt | awk '/CHR/ {sub(/\/.*/, "", $5); print $5; exit}')"
if [[ -z "${DISCOVERED_IP}" ]]; then
  echo "No CHR DHCP lease found on roamnet-mgmt" >&2
  exit 1
fi
echo "Discovered CHR at ${DISCOVERED_IP}; applying bootstrap..."

read -r -d '' RSC <<EOF || true
/interface ethernet set [find default-name=ether1] name=ether1-mgmt
/interface ethernet set [find default-name=ether2] name=ether2-wan
/interface ethernet set [find default-name=ether3] name=ether3-lan
/ip dhcp-client remove [find interface=ether1-mgmt]
/ip address add address=10.99.0.2/24 interface=ether1-mgmt comment=MGMT
/ip address add address=10.99.1.2/24 interface=ether2-wan comment=WAN
/ip address add address=10.99.2.2/24 interface=ether3-lan comment=LAB-LAN
/ip route add dst-address=0.0.0.0/0 gateway=10.99.1.1 comment="lab default route"
/ip route add dst-address=10.99.3.0/24 gateway=10.99.0.1 comment="podman services via host"
/ip dns set servers=1.1.1.1,8.8.8.8
/ip firewall filter add chain=input action=accept connection-state=established,related comment="accept established"
/ip firewall filter add chain=input action=accept protocol=icmp in-interface=ether2-wan comment="allow lab WAN ping"
/ip firewall filter add chain=input action=drop in-interface=ether2-wan comment="block WAN management"
/user group add name=mcp policy=read,write,api,rest-api,test,reboot,policy,sensitive
/user add name=${MIKROTIK_USERNAME} group=mcp password=${MIKROTIK_PASSWORD}
/user set admin password=${ROUTER_BOOTSTRAP_PASSWORD}
/ip service set ssh address=10.99.0.0/24
/ip service disable telnet,ftp,www,api,api-ssl
/certificate add name=roamnet-local common-name=roamnet-chr key-usage=key-cert-sign,crl-sign
/certificate sign roamnet-local
/ip service set www-ssl address=10.99.0.0/24 certificate=roamnet-local disabled=no
EOF

# The first command uses the factory-empty admin password on the discovered IP.
ssh "${SSH_OPTS[@]}" -l admin "${DISCOVERED_IP}" "${RSC}"

echo "Bootstrap commands sent. Verifying static management address..."
for _ in 1 2 3 4 5; do
  if ping -c 1 -W 2 "${MIKROTIK_HOST}" >/dev/null 2>&1; then
    echo "CHR reachable at ${MIKROTIK_HOST}"
    exit 0
  fi
  sleep 2
done
echo "CHR did not answer at ${MIKROTIK_HOST}" >&2
exit 1
