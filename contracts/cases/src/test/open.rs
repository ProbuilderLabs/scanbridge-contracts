use scanbridge_shared::{modality, CaseStatus, Urgency};
use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, Ledger},
    Address,
};

use super::{hash, world, PRICE, USDC};
use crate::{
    storage::{DAY, MAX_WINDOW},
    CasesError,
};

#[test]
fn opens_a_case_and_escrows_the_price() {
    let w = world();
    w.e.ledger().set_timestamp(1_000);
    let before = w.balance(&w.facility);

    let id = w.open();

    assert_eq!(id, 1);
    assert_eq!(w.client.case_count(), 1);
    assert_eq!(w.balance(&w.facility), before - PRICE);
    assert_eq!(w.escrow(), PRICE);

    let case = w.client.get_case(&id).unwrap();
    assert_eq!(case.facility, w.facility);
    assert_eq!(case.status, CaseStatus::Open);
    assert_eq!(case.price, PRICE);
    assert_eq!(case.fee_bps, 1_000);
    assert_eq!(case.reader, None);
    assert_eq!(case.opened_at, 1_000);
    assert_eq!(case.deadline, 1_000 + DAY);
    assert_eq!(case.report_window, DAY);
}

#[test]
fn case_ids_count_up() {
    let w = world();
    assert_eq!(w.open(), 1);
    assert_eq!(w.open(), 2);
    assert_eq!(w.open(), 3);
    assert_eq!(w.client.case_count(), 3);
    assert_eq!(w.escrow(), 3 * PRICE);
}

#[test]
fn unverified_facility_cannot_open() {
    let w = world();
    let stranger = Address::generate(&w.e);
    assert_eq!(
        w.client.try_open_case(
            &stranger,
            &modality::XRAY,
            &symbol_short!("NG"),
            &Urgency::Routine,
            &PRICE,
            &hash(&w.e, 5),
            &DAY,
            &DAY,
        ),
        Err(Ok(CasesError::NotFacility.into()))
    );

    w.registry
        .suspend_facility(&w.admin, &w.facility, &symbol_short!("audit"));
    assert_eq!(
        w.client.try_open_case(
            &w.facility,
            &modality::XRAY,
            &symbol_short!("NG"),
            &Urgency::Routine,
            &PRICE,
            &hash(&w.e, 5),
            &DAY,
            &DAY,
        ),
        Err(Ok(CasesError::NotFacility.into()))
    );
}

#[test]
fn rejects_bad_modality_price_and_windows() {
    let w = world();
    let open = |m: u32, price: i128, claim: u64, report: u64| {
        w.client.try_open_case(
            &w.facility,
            &m,
            &symbol_short!("NG"),
            &Urgency::Urgent,
            &price,
            &hash(&w.e, 5),
            &claim,
            &report,
        )
    };
    let both = modality::XRAY | modality::ECG;
    assert_eq!(
        open(both, PRICE, DAY, DAY),
        Err(Ok(CasesError::InvalidModality.into()))
    );
    assert_eq!(
        open(0, PRICE, DAY, DAY),
        Err(Ok(CasesError::InvalidModality.into()))
    );
    assert_eq!(
        open(modality::XRAY, USDC, DAY, DAY),
        Err(Ok(CasesError::InvalidPrice.into()))
    );
    assert_eq!(
        open(modality::XRAY, PRICE, 0, DAY),
        Err(Ok(CasesError::InvalidWindow.into()))
    );
    assert_eq!(
        open(modality::XRAY, PRICE, DAY, MAX_WINDOW + 1),
        Err(Ok(CasesError::InvalidWindow.into()))
    );
    assert_eq!(w.client.case_count(), 0);
    assert_eq!(w.escrow(), 0);
}

#[test]
fn pause_blocks_new_cases() {
    let w = world();
    w.client.pause(&w.admin);
    assert!(w
        .client
        .try_open_case(
            &w.facility,
            &modality::XRAY,
            &symbol_short!("NG"),
            &Urgency::Stat,
            &PRICE,
            &hash(&w.e, 5),
            &DAY,
            &DAY,
        )
        .is_err());
}

#[test]
fn fee_changes_do_not_touch_open_cases() {
    let w = world();
    let id = w.open();
    w.client.set_fee(&w.admin, &0);
    assert_eq!(w.client.get_case(&id).unwrap().fee_bps, 1_000);
    assert_eq!(w.client.get_case(&w.open()).unwrap().fee_bps, 0);
}

#[test]
fn facility_can_cancel_an_unclaimed_case() {
    let w = world();
    let before = w.balance(&w.facility);
    let id = w.open();

    w.client.cancel_case(&id);

    assert_eq!(w.balance(&w.facility), before);
    assert_eq!(w.escrow(), 0);
    let case = w.client.get_case(&id).unwrap();
    assert_eq!(case.status, CaseStatus::Refunded);
    assert_eq!(case.deadline, 0);
    assert_eq!(
        w.client.try_cancel_case(&id),
        Err(Ok(CasesError::WrongStatus.into()))
    );
}

#[test]
fn cancel_works_while_paused() {
    let w = world();
    let id = w.open();
    w.client.pause(&w.admin);
    w.client.cancel_case(&id);
    assert_eq!(w.escrow(), 0);
}

#[test]
fn cancel_needs_the_facility_signature() {
    let w = world();
    let id = w.open();
    w.client.cancel_case(&id);
    assert_eq!(w.e.auths()[0].0, w.facility);
}

#[test]
fn unknown_case() {
    let w = world();
    assert_eq!(w.client.get_case(&7), None);
    assert_eq!(
        w.client.try_cancel_case(&7),
        Err(Ok(CasesError::CaseNotFound.into()))
    );
}
