use std::sync::Arc;

use crate::application::ports::PaymentRepository;
use crate::domain::billing::payment::Payment;
use crate::domain::error::DomainError;

/// Read path for recorded payments (CQRS-lite).
pub struct ListPayments {
    payments: Arc<dyn PaymentRepository>,
}

impl ListPayments {
    pub fn new(payments: Arc<dyn PaymentRepository>) -> Self {
        Self { payments }
    }

    pub async fn execute(&self) -> Result<Vec<Payment>, DomainError> {
        self.payments.all().await
    }
}
