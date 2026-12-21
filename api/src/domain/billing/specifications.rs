//! DDD Specification pattern: reusable business predicates in the domain.

use crate::domain::billing::voucher::Voucher;

pub trait Specification<T> {
    fn is_satisfied_by(&self, candidate: &T) -> bool;
}

pub struct CanRedeemVoucher {
    now: u64,
}

impl CanRedeemVoucher {
    pub fn new(now: u64) -> Self {
        Self { now }
    }
}

impl Specification<Voucher> for CanRedeemVoucher {
    fn is_satisfied_by(&self, candidate: &Voucher) -> bool {
        !candidate.is_redeemed()
            && candidate.expires_at().is_none_or(|expiry| self.now < expiry)
    }
}
