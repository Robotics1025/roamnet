//! TDD tests for ProvisionNetworkAccess saga and compensating actions.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use roamnet_api::application::ports::{
    AgentClient, AgentProvisioningCommand, AgentRevokeCommand, RadiusProvisioner, VpnProvisioner,
};
use roamnet_api::application::use_cases::provision_network_access::{
    ProvisionNetworkAccess, ProvisionNetworkAccessCommand,
};
use roamnet_api::domain::error::DomainError;
use roamnet_api::domain::events::DomainEvent;
use roamnet_api::domain::user::UserId;
use roamnet_api::infrastructure::adapters::in_memory::RecordingEventPublisher;

fn command() -> ProvisionNetworkAccessCommand {
    ProvisionNetworkAccessCommand {
        router_id: "rtr-1".into(),
        user_id: "usr-1".into(),
        subscription_id: "sub-1".into(),
        hotspot_username: "usr-1".into(),
        hotspot_password: "test-password".into(),
        hotspot_profile: "default".into(),
        queue_target: "10.20.0.10/32".into(),
        queue_max_limit: "10M/10M".into(),
    }
}

#[derive(Default)]
struct FakeRadius {
    calls: Mutex<Vec<String>>,
    fail_provision: bool,
}

#[async_trait]
impl RadiusProvisioner for FakeRadius {
    async fn provision(&self, _user_id: &UserId, subscription_id: &str) -> Result<(), DomainError> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("provision:{subscription_id}"));
        if self.fail_provision {
            return Err(DomainError::Persistence("radius down".into()));
        }
        Ok(())
    }

    async fn deprovision(&self, subscription_id: &str) -> Result<(), DomainError> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("deprovision:{subscription_id}"));
        Ok(())
    }
}

#[derive(Default)]
struct FakeAgent {
    calls: Mutex<Vec<String>>,
    fail_apply: bool,
}

#[async_trait]
impl AgentClient for FakeAgent {
    async fn apply_provisioning(
        &self,
        command: &AgentProvisioningCommand,
    ) -> Result<(), DomainError> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("apply:{}", command.subscription_id));
        if self.fail_apply {
            return Err(DomainError::Persistence("agent unreachable".into()));
        }
        Ok(())
    }

    async fn revoke_provisioning(&self, command: &AgentRevokeCommand) -> Result<(), DomainError> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("revoke:{}", command.subscription_id));
        Ok(())
    }
}

#[derive(Default)]
struct FakeVpn {
    calls: Mutex<Vec<String>>,
    fail_provision: bool,
}

#[async_trait]
impl VpnProvisioner for FakeVpn {
    async fn provision(&self, user_id: &UserId) -> Result<String, DomainError> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("provision:{}", user_id.as_str()));
        if self.fail_provision {
            return Err(DomainError::Persistence("wireguard error".into()));
        }
        Ok(format!("wg-{}", user_id.as_str()))
    }

    async fn deprovision(&self, peer_id: &str) -> Result<(), DomainError> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("deprovision:{peer_id}"));
        Ok(())
    }
}

#[tokio::test]
async fn provisioning_succeeds_and_emits_event() {
    let radius = Arc::new(FakeRadius::default());
    let agent = Arc::new(FakeAgent::default());
    let vpn = Arc::new(FakeVpn::default());
    let events = Arc::new(RecordingEventPublisher::default());

    let saga =
        ProvisionNetworkAccess::new(radius.clone(), agent.clone(), vpn.clone(), events.clone());
    let result = saga.execute(command()).await.unwrap();

    assert_eq!(result.subscription_id, "sub-1");
    assert_eq!(result.peer_key, "wg-usr-1");
    assert_eq!(*radius.calls.lock().unwrap(), vec!["provision:sub-1"]);
    assert_eq!(*agent.calls.lock().unwrap(), vec!["apply:sub-1"]);
    assert_eq!(*vpn.calls.lock().unwrap(), vec!["provision:usr-1"]);
    assert!(matches!(
        events.snapshot().as_slice(),
        [DomainEvent::AccessProvisioned { .. }]
    ));
}

#[tokio::test]
async fn agent_failure_compensates_radius_and_emits_failure_event() {
    let radius = Arc::new(FakeRadius::default());
    let agent = Arc::new(FakeAgent {
        fail_apply: true,
        ..Default::default()
    });
    let vpn = Arc::new(FakeVpn::default());
    let events = Arc::new(RecordingEventPublisher::default());

    let saga = ProvisionNetworkAccess::new(radius.clone(), agent, vpn.clone(), events.clone());
    let err = saga.execute(command()).await.unwrap_err();

    assert!(matches!(err, DomainError::Persistence(_)));
    assert_eq!(
        *radius.calls.lock().unwrap(),
        vec!["provision:sub-1", "deprovision:sub-1"]
    );
    assert!(vpn.calls.lock().unwrap().is_empty());
    assert!(matches!(
        events.snapshot().as_slice(),
        [DomainEvent::AccessProvisionFailed { .. }]
    ));
}

#[tokio::test]
async fn vpn_failure_compensates_agent_and_radius() {
    let radius = Arc::new(FakeRadius::default());
    let agent = Arc::new(FakeAgent::default());
    let vpn = Arc::new(FakeVpn {
        fail_provision: true,
        ..Default::default()
    });
    let events = Arc::new(RecordingEventPublisher::default());

    let saga = ProvisionNetworkAccess::new(radius.clone(), agent.clone(), vpn, events.clone());
    let err = saga.execute(command()).await.unwrap_err();

    assert!(matches!(err, DomainError::Persistence(_)));
    assert_eq!(
        *agent.calls.lock().unwrap(),
        vec!["apply:sub-1", "revoke:sub-1"]
    );
    assert_eq!(
        *radius.calls.lock().unwrap(),
        vec!["provision:sub-1", "deprovision:sub-1"]
    );
    assert!(matches!(
        events.snapshot().as_slice(),
        [DomainEvent::AccessProvisionFailed { .. }]
    ));
}
