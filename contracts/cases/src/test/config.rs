use soroban_sdk::{testutils::Address as _, Address, Env};

use super::{config_with_fee, deploy, setup};
use crate::{
    storage::{DAY, MAX_FEE_BPS, MAX_WINDOW, MIN_WINDOW},
    CasesError,
};

#[test]
fn constructor_stores_config_and_admin() {
    let s = setup(1_000);
    assert_eq!(s.client.config(), s.config);
    assert_eq!(s.client.get_admin(), Some(s.admin));
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn constructor_rejects_fee_above_max() {
    setup(MAX_FEE_BPS + 1);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn constructor_rejects_zero_min_price() {
    let e = Env::default();
    let mut config = config_with_fee(&e, 1_000);
    config.min_price = 0;
    deploy(&e, &config);
}

#[test]
#[should_panic(expected = "Error(Contract, #4)")]
fn constructor_rejects_review_window_over_limit() {
    let e = Env::default();
    let mut config = config_with_fee(&e, 1_000);
    config.review_window = MAX_WINDOW + 1;
    deploy(&e, &config);
}

#[test]
fn admin_can_change_fee_within_limit() {
    let s = setup(1_000);
    s.client.set_fee(&s.admin, &MAX_FEE_BPS);
    assert_eq!(s.client.config().fee_bps, MAX_FEE_BPS);
    assert_eq!(
        s.client.try_set_fee(&s.admin, &(MAX_FEE_BPS + 1)),
        Err(Ok(CasesError::InvalidFee.into()))
    );
}

#[test]
fn admin_can_change_min_price() {
    let s = setup(1_000);
    s.client.set_min_price(&s.admin, &1);
    assert_eq!(s.client.config().min_price, 1);
    assert_eq!(
        s.client.try_set_min_price(&s.admin, &-5),
        Err(Ok(CasesError::InvalidPrice.into()))
    );
}

#[test]
fn admin_can_change_review_window() {
    let s = setup(1_000);
    s.client.set_review_window(&s.admin, &(7 * DAY));
    assert_eq!(s.client.config().review_window, 7 * DAY);
    assert_eq!(
        s.client.try_set_review_window(&s.admin, &(MIN_WINDOW - 1)),
        Err(Ok(CasesError::InvalidWindow.into()))
    );
}

#[test]
fn stranger_cannot_change_settings() {
    let s = setup(1_000);
    let stranger = Address::generate(&s.e);
    assert!(s.client.try_set_fee(&stranger, &0).is_err());
    assert!(s.client.try_set_treasury(&stranger, &stranger).is_err());
    assert!(s.client.try_set_min_price(&stranger, &1).is_err());
    assert!(s.client.try_set_review_window(&stranger, &DAY).is_err());
    assert_eq!(s.client.config(), s.config);
}

#[test]
fn admin_can_pause() {
    let s = setup(1_000);
    s.client.pause(&s.admin);
    assert!(s.client.paused());
}
