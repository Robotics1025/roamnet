use std::sync::Arc;

use crate::application::ports::VoucherRepository;
use crate::domain::billing::voucher::Voucher;
use crate::domain::error::DomainError;

/// Read path for vouchers (CQRS-lite).
pub struct ListVouchers {
    vouchers: Arc<dyn VoucherRepository>,
}

impl ListVouchers {
    pub fn new(vouchers: Arc<dyn VoucherRepository>) -> Self {
        Self { vouchers }
    }

    pub async fn execute(&self) -> Result<Vec<Voucher>, DomainError> {
        self.vouchers.all().await
    }
}
