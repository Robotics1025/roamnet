//! Facts that happened in the domain. Application adapters react to these.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainEvent {
    UserRegistered {
        user_id: String,
        email: String,
    },
    PlanCreated {
        plan_id: String,
        name: String,
    },
    SubscriptionPurchased {
        subscription_id: String,
        user_id: String,
        plan_id: String,
        data_limit_bytes: u64,
        expires_at: u64,
    },
    SubscriptionQuotaExhausted {
        subscription_id: String,
        user_id: String,
    },
    PaymentRecorded {
        payment_id: String,
        user_id: String,
        amount_cents: u64,
        currency: String,
        reference: String,
    },
    RouterRegistered {
        router_id: String,
        name: String,
        site: String,
    },
    RouterHeartbeatReceived {
        router_id: String,
        status: String,
        seen_at: u64,
    },
    VpnTunnelConnected {
        session_id: String,
        user_id: String,
        subscription_id: String,
        router_id: String,
    },
    VpnTunnelDisconnected {
        session_id: String,
        user_id: String,
        reason: String,
    },
    AccessProvisioned {
        subscription_id: String,
        peer_key: String,
    },
    AccessProvisionFailed {
        subscription_id: String,
        reason: String,
    },
}
