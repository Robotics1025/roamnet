//! Billing bounded context. Owns plans, subscriptions, and payments.
//! No other context may reach these tables directly.

pub mod payment;
pub mod plan;
pub mod subscription;
