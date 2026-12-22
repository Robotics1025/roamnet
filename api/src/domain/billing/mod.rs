//! Billing bounded context. Owns plans, subscriptions and vouchers.
//! No other context may reach these tables directly.

pub mod payment;
pub mod plan;
pub mod specifications;
pub mod subscription;
pub mod voucher;
