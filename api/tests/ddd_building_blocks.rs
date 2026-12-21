//! TDD: DDD building block tests written before the implementation.

use roamnet_api::domain::billing::specifications::{CanRedeemVoucher, Specification};
use roamnet_api::domain::billing::subscription::Subscription;
use roamnet_api::domain::billing::voucher::{Voucher, VoucherCode};
use roamnet_api::domain::user::{Email, User, UserId};

#[test]
fn voucher_code_normalises_and_validates() {
    assert_eq!(VoucherCode::new(" roam-2026 ").unwrap().as_str(), "ROAM-2026");
    assert!(VoucherCode::new("bad").is_err());
    assert!(VoucherCode::new("invalid code!").is_err());
}

#[test]
fn specification_rejects_redeemed_and_expired_vouchers() {
    let code = VoucherCode::new("ROAM-2026").unwrap();
    let mut fresh = Voucher::new(code.clone(), roamnet_api::domain::billing::plan::PlanId::new("p1"), Some(2000)).unwrap();
    assert!(CanRedeemVoucher::new(1000).is_satisfied_by(&fresh));
    fresh.redeem("usr-1", 1000).unwrap();
    assert!(!CanRedeemVoucher::new(1001).is_satisfied_by(&fresh));

    let expired = Voucher::new(code, roamnet_api::domain::billing::plan::PlanId::new("p1"), Some(2000)).unwrap();
    assert!(!CanRedeemVoucher::new(2001).is_satisfied_by(&expired));
}

#[test]
fn aggregates_enforce_their_invariants() {
    let email = Email::new("a@b.com").unwrap();
    let user = User::new(UserId::new("u1"), email, "A".to_string()).unwrap();
    assert_eq!(user.display_name(), "A");
    assert!(Subscription::new(
        roamnet_api::domain::billing::subscription::SubscriptionId::new("s1"),
        "u1",
        roamnet_api::domain::billing::plan::PlanId::new("p1"),
        None,
    )
    .is_ok());
}
