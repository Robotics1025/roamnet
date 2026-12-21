//! RedeemVoucher application service — DDD/TDD implementation.
//! Orchestrates aggregates and repositories; business invariants stay in the domain.

use std::sync::Arc;

use crate::application::ports::{
    Clock, EventPublisher, PlanRepository, SubscriptionIdGenerator, SubscriptionRepository,
    VoucherRepository,
};
use crate::domain::billing::specifications::{CanRedeemVoucher, Specification};
use crate::domain::billing::subscription::Subscription;
use crate::domain::billing::voucher::VoucherCode;
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;

#[derive(Debug, Clone)]
pub struct RedeemVoucherCommand {
    pub user_id: String,
    pub code: String,
}

pub struct RedeemVoucher {
    vouchers: Arc<dyn VoucherRepository>,
    plans: Arc<dyn PlanRepository>,
    subscriptions: Arc<dyn SubscriptionRepository>,
    ids: Arc<dyn SubscriptionIdGenerator>,
    clock: Arc<dyn Clock>,
    events: Arc<dyn EventPublisher>,
}

impl RedeemVoucher {
    pub fn new(
        vouchers: Arc<dyn VoucherRepository>,
        plans: Arc<dyn PlanRepository>,
        subscriptions: Arc<dyn SubscriptionRepository>,
        ids: Arc<dyn SubscriptionIdGenerator>,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            vouchers,
            plans,
            subscriptions,
            ids,
            clock,
            events,
        }
    }

    pub async fn execute(
        &self,
        cmd: RedeemVoucherCommand,
    ) -> Result<crate::domain::billing::subscription::SubscriptionId, DomainError> {
        if cmd.user_id.trim().is_empty() {
            return Err(DomainError::InvalidSubscription);
        }

        let code = VoucherCode::new(&cmd.code)?;
        let mut voucher = self
            .vouchers
            .find_by_code(&code)
            .await?
            .ok_or_else(|| DomainError::VoucherNotFound(code.as_str().to_string()))?;

        // Idempotency: if this exact user already redeemed it, return the existing subscription.
        if voucher.is_redeemed() {
            if voucher.redeemed_by() == Some(cmd.user_id.as_str()) {
                if let Some(existing) = self
                    .subscriptions
                    .find_by_user_and_plan(&cmd.user_id, voucher.plan_id())
                    .await?
                {
                    return Ok(existing.id().clone());
                }
            } else {
                return Err(DomainError::VoucherAlreadyRedeemed(
                    code.as_str().to_string(),
                ));
            }
        }

        let now = self.clock.now();
        let redeemable = CanRedeemVoucher::new(now);
        if !redeemable.is_satisfied_by(&voucher) {
            if voucher.expires_at().is_some_and(|expiry| now >= expiry) {
                return Err(DomainError::VoucherExpired(code.as_str().to_string()));
            }
            return Err(DomainError::VoucherAlreadyRedeemed(code.as_str().to_string()));
        }

        // Guard against duplicate subscription creation before mutating external state.
        if let Some(existing) = self
            .subscriptions
            .find_by_user_and_plan(&cmd.user_id, voucher.plan_id())
            .await?
        {
            return Ok(existing.id().clone());
        }

        let plan = self
            .plans
            .find_by_id(voucher.plan_id())
            .await?
            .ok_or_else(|| DomainError::PlanNotFound(voucher.plan_id().as_str().to_string()))?;
        if !plan.is_active() {
            return Err(DomainError::PlanInactive(plan.id().as_str().to_string()));
        }

        voucher.redeem(&cmd.user_id, now)?;

        let subscription = Subscription::new(
            self.ids.generate(),
            cmd.user_id.clone(),
            plan.id().clone(),
            Some(code.as_str().to_string()),
        )?;

        self.subscriptions.insert(&subscription).await?;
        self.vouchers.save(&voucher).await?;

        self.events.publish(DomainEvent::VoucherRedeemed {
            code: code.as_str().to_string(),
            user_id: cmd.user_id,
            subscription_id: subscription.id().as_str().to_string(),
        });

        Ok(subscription.id().clone())
    }
}
