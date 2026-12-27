//! PurchaseSubscription — customer buys a data/time bundle online (e.g. Mobile Money).
//! Idempotent by payment_reference.

use std::sync::Arc;

use crate::application::ports::{
    Clock, EventPublisher, PaymentIdGenerator, PaymentRepository, PaymentVerifier, PlanRepository,
    SubscriptionIdGenerator, SubscriptionRepository, UserRepository,
};
use crate::domain::billing::payment::Payment;
use crate::domain::billing::plan::PlanId;
use crate::domain::billing::subscription::Subscription;
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;
use crate::domain::user::UserId;

#[derive(Debug, Clone)]
pub struct PurchaseSubscriptionCommand {
    pub user_id: String,
    pub plan_id: String,
    pub payment_token: String,
}

pub struct PurchaseSubscription {
    users: Arc<dyn UserRepository>,
    plans: Arc<dyn PlanRepository>,
    payments: Arc<dyn PaymentRepository>,
    subscriptions: Arc<dyn SubscriptionRepository>,
    payment_ids: Arc<dyn PaymentIdGenerator>,
    subscription_ids: Arc<dyn SubscriptionIdGenerator>,
    clock: Arc<dyn Clock>,
    events: Arc<dyn EventPublisher>,
    payment_verifier: Arc<dyn PaymentVerifier>,
}

impl PurchaseSubscription {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        users: Arc<dyn UserRepository>,
        plans: Arc<dyn PlanRepository>,
        payments: Arc<dyn PaymentRepository>,
        subscriptions: Arc<dyn SubscriptionRepository>,
        payment_ids: Arc<dyn PaymentIdGenerator>,
        subscription_ids: Arc<dyn SubscriptionIdGenerator>,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventPublisher>,
        payment_verifier: Arc<dyn PaymentVerifier>,
    ) -> Self {
        Self {
            users,
            plans,
            payments,
            subscriptions,
            payment_ids,
            subscription_ids,
            clock,
            events,
            payment_verifier,
        }
    }

    pub async fn execute(
        &self,
        cmd: PurchaseSubscriptionCommand,
    ) -> Result<Subscription, DomainError> {
        let token = cmd.payment_token.trim();
        if token.is_empty() {
            return Err(DomainError::InvalidPayment(
                "payment token cannot be empty".to_string(),
            ));
        }

        let user_id = UserId::new(&cmd.user_id);
        let _user = self
            .users
            .find_by_id(&user_id)
            .await?
            .ok_or_else(|| DomainError::UserNotFound(cmd.user_id.clone()))?;

        let plan_id = PlanId::new(&cmd.plan_id);
        let plan = self
            .plans
            .find_by_id(&plan_id)
            .await?
            .ok_or_else(|| DomainError::PlanNotFound(cmd.plan_id.clone()))?;

        if !plan.is_active() {
            return Err(DomainError::PlanInactive(cmd.plan_id));
        }

        let reference = self
            .payment_verifier
            .verify(token, plan.price_cents(), plan.currency())
            .await?;

        // Idempotent replay by verified payment reference.
        if let Some(existing) = self
            .subscriptions
            .find_by_payment_reference(&reference)
            .await?
        {
            return Ok(existing);
        }

        let now = self.clock.now();
        let expires_at = now.saturating_add(plan.duration_seconds());

        if self.payments.find_by_reference(&reference).await?.is_none() {
            let payment = Payment::new(
                self.payment_ids.generate(),
                user_id.as_str().to_string(),
                plan.price_cents(),
                plan.currency().to_string(),
                reference.clone(),
                now,
            )?;
            self.payments.insert(&payment).await?;
            self.events.publish(DomainEvent::PaymentRecorded {
                payment_id: payment.id().as_str().to_string(),
                user_id: payment.user_id().to_string(),
                amount_cents: payment.amount_cents(),
                currency: payment.currency().to_string(),
                reference: payment.reference().to_string(),
            });
        }

        let sub = Subscription::new(
            self.subscription_ids.generate(),
            user_id.as_str(),
            plan.id().clone(),
            plan.data_limit_bytes(),
            now,
            expires_at,
            reference,
        )?;
        self.subscriptions.insert(&sub).await?;

        self.events.publish(DomainEvent::SubscriptionPurchased {
            subscription_id: sub.id().as_str().to_string(),
            user_id: sub.user_id().to_string(),
            plan_id: sub.plan_id().as_str().to_string(),
            data_limit_bytes: sub.data_limit_bytes(),
            expires_at: sub.expires_at(),
        });

        Ok(sub)
    }
}
