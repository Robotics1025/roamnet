//! Facts that happened in the domain. Application adapters react to these.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainEvent {
    UserRegistered {
        user_id: String,
        email: String,
    },
    VoucherRedeemed {
        code: String,
        user_id: String,
        subscription_id: String,
    },
    SubscriptionCreated {
        subscription_id: String,
        plan_id: String,
    },
    PaymentRecorded {
        payment_id: String,
        user_id: String,
        amount_cents: u64,
        currency: String,
        reference: String,
    },
    AccessProvisioned {
        subscription_id: String,
        peer_key: String,
    },
    AccessProvisionFailed {
        subscription_id: String,
        reason: String,
    },
    RouterHeartbeatReceived {
        router_id: String,
        status: String,
        seen_at: u64,
    },
}
