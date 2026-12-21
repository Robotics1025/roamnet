//! RedeemVoucher use case — one business action.
//! Depends only on domain types and ports, never on SQLx or Axum.
//! Idempotent by voucher code: a voucher cannot be redeemed twice.

use std::sync::Arc;

use crate::application::ports::{EventPublisher, IdGenerator, VoucherRepository};
use crate::domain::error::DomainError;

/// Command to redeem a voucher.
#[derive(Debug, Clone)]
pub struct RedeemVoucherCommand {
    pub user_id: String,
    pub code: String,
}

/// Result of a voucher redemption.
#[derive(Debug, Clone)]
pub struct RedeemVoucherResult {
    /// The voucher code that was redeemed.
    pub code: String,
    /// Whether this was a fresh redemption or a repeat (idempotency).
    pub was_already_redeemed: bool,
}

/// One business action = one application service.
/// It depends only on domain types and ports, never on SQLx or Axum.
/// Idempotent by code: a voucher cannot be redeemed twice.
pub struct RedeemVoucher {
    vouchers: Arc<dyn VoucherRepository>,
    ids: Arc<dyn IdGenerator>,
    events: Arc<dyn EventPublisher>,
}

impl RedeemVoucher {
    pub fn new(
        vouchers: Arc<dyn VoucherRepository>,
        ids: Arc<dyn IdGenerator>,
        events: Arc<dyn EventPublisher>,
    ) -> Self {
        Self { vouchers, ids, events }
    }

    pub async fn execute(&self, cmd: RedeemVoucherCommand) -> Result<RedeemVoucherResult, DomainError> {
        let result = self.vouchers.redeem(&cmd.code).await;
        match result {
            Ok((code, already_redeemed)) => Ok(RedeemVoucherResult {
                code,
                was_already_redeemed: already_redeemed,
            }),
            Err(e) => Err(e),
        }
    }
}
