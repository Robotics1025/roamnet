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
}
