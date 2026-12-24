//! RouterOS `.rsc` onboarding script generator (L3 Adapter).
//! Produces an outbound WireGuard + egress NAT + scheduled health-heartbeat script
//! so a MikroTik behind CGNAT/dynamic IP can join the Roamnet exit-node pool.

use crate::application::ports::{RouterBootstrapGenerator, RouterBootstrapScript};
use crate::domain::edge::RouterRecord;
use crate::domain::error::DomainError;

pub struct RouterOsBootstrapGenerator {
    pub api_base_url: String,
    pub agent_api_key: String,
    pub hub_endpoint: String,
    pub hub_public_key: String,
}

impl RouterOsBootstrapGenerator {
    pub fn new(
        api_base_url: impl Into<String>,
        agent_api_key: impl Into<String>,
        hub_endpoint: impl Into<String>,
        hub_public_key: impl Into<String>,
    ) -> Self {
        Self {
            api_base_url: api_base_url.into(),
            agent_api_key: agent_api_key.into(),
            hub_endpoint: hub_endpoint.into(),
            hub_public_key: hub_public_key.into(),
        }
    }
}

impl RouterBootstrapGenerator for RouterOsBootstrapGenerator {
    fn generate(&self, router: &RouterRecord) -> Result<RouterBootstrapScript, DomainError> {
        let router_id = router.router_id().as_str();
        let hub_host = self
            .hub_endpoint
            .split(':')
            .next()
            .unwrap_or("hub.roamnet.local");
        let hub_port = self.hub_endpoint.split(':').nth(1).unwrap_or("51820");

        let script = format!(
            r#"# Roamnet Exit-Node Onboarding Script
# Router: {name} ({router_id}) | Site: {site}
# Capacity: max {max_peers} peers, {bandwidth_mbps} Mbps

/interface wireguard
add name=wg-roamnet listen-port=51820 comment="Roamnet Exit Tunnel"

/interface wireguard peers
add interface=wg-roamnet public-key="{hub_public_key}" endpoint-address={hub_host} endpoint-port={hub_port} allowed-address=10.200.0.0/16 persistent-keepalive=25 comment="Roamnet Hub"

/ip firewall nat
add chain=srcnat out-interface-list=WAN src-address=10.200.0.0/16 action=masquerade comment="Roamnet Egress NAT"

/system scheduler
add name=roamnet-heartbeat interval=30s on-event="/tool fetch url=\"{api_base_url}/agent/heartbeat\" http-method=post http-header-field=\"Content-Type: application/json,x-api-key: {agent_api_key}\" http-data=\"{{\\\"router_id\\\":\\\"{router_id}\\\",\\\"status\\\":\\\"online\\\",\\\"wan_up\\\":true,\\\"tunnel_up\\\":true,\\\"cpu_percent\\\":10,\\\"active_peers\\\":0}}\" keep-result=no" comment="Roamnet Telemetry Heartbeat"
"#,
            name = router.name(),
            router_id = router_id,
            site = router.site(),
            max_peers = router.max_peers(),
            bandwidth_mbps = router.bandwidth_mbps(),
            hub_public_key = self.hub_public_key,
            hub_host = hub_host,
            hub_port = hub_port,
            api_base_url = self.api_base_url.trim_end_matches('/'),
            agent_api_key = self.agent_api_key,
        );

        Ok(RouterBootstrapScript {
            router_id: router_id.to_string(),
            script,
        })
    }
}
