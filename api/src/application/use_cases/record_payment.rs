//! RecordPayment use case — idempotent by external payment reference.

use std::sync::Arc;

use crate::application::ports::{Clock, EventPublisher, PaymentIdGenerator, PaymentRepository};
use crate::domain::billing::payment::{Payment, PaymentId};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;

#[derive(Debug, Clone)]
pub struct RecordPaymentCommand {
    pub user_id: String,
    pub amount_cents: u64,
    pub currency: String,
    pub reference: String,
}

pub struct RecordPayment {
    payments: Arc<dyn PaymentRepository>,
    ids: Arc<dyn PaymentIdGenerator>,
    clock: Arc<dyn Clock>,
    events: Arc<dyn EventPublisher>,
}

impl RecordPayment {
    pub fn new(
        payments: Arc<dyn PaymentRepository>,
        ids: Arc<dyn PaymentIdGenerator>,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            payments,
            ids,
            clock,
            events,
        }
    }

    pub async fn execute(&self, cmd: RecordPaymentCommand) -> Result<PaymentId, DomainError> {
        let reference = cmd.reference.trim();
        if reference.is_empty() || reference.len() > 128 {
            return Err(DomainError::InvalidPayment(
                "reference must be between 1 and 128 characters".to_string(),
            ));
        }

        if let Some(existing) = self.payments.find_by_reference(reference).await? {
            return Ok(existing.id().clone());
        }

        let payment = Payment::new(
            self.ids.generate(),
            cmd.user_id,
            cmd.amount_cents,
            cmd.currency,
            reference,
            self.clock.now(),
        )?;

        self.payments.insert(&payment).await?;

        self.events.publish(DomainEvent::PaymentRecorded {
            payment_id: payment.id().as_str().to_string(),
            user_id: payment.user_id().to_string(),
            amount_cents: payment.amount_cents(),
            currency: payment.currency().to_string(),
            reference: payment.reference().to_string(),
        });

        Ok(payment.id().clone())
    }
}
