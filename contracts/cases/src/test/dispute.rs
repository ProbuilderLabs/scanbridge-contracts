use scanbridge_shared::{role, CaseStatus};
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::Address;

use super::{hash, world, PRICE, USDC};
use crate::CasesError;

#[test]
fn facility_disputes_inside_review_window() {
    let w = world();
    let (id, _) = w.reported();
    w.client.dispute(&id, &hash(&w.e, 6));
    assert_eq!(w.e.auths()[0].0, w.facility);

    let case = w.client.get_case(&id).unwrap();
    assert_eq!(case.status, CaseStatus::Disputed);
    assert_eq!(case.deadline, 0);
    assert_eq!(w.escrow(), PRICE);
    // A disputed case can no longer be finalized by the keeper.
    w.e.ledger().set_timestamp(60 * 24 * 3600);
    assert_eq!(
        w.client.try_finalize(&id),
        Err(Ok(CasesError::WrongStatus.into()))
    );
}

#[test]
fn cannot_dispute_after_review_window() {
    let w = world();
    let (id, _) = w.reported();
    let review_until = w.client.get_case(&id).unwrap().deadline;
    w.e.ledger().set_timestamp(review_until + 1);
    assert_eq!(
        w.client.try_dispute(&id, &hash(&w.e, 6)),
        Err(Ok(CasesError::DeadlinePassed.into()))
    );
}

#[test]
fn cannot_dispute_before_a_report() {
    let w = world();
    let (id, _) = w.claimed();
    assert_eq!(
        w.client.try_dispute(&id, &hash(&w.e, 6)),
        Err(Ok(CasesError::WrongStatus.into()))
    );
}

#[test]
fn ruling_for_the_reader_pays_in_full() {
    let w = world();
    let (id, reader) = w.disputed();
    let before = w.balance(&w.facility);

    w.client.resolve(&w.arbiter(), &id, &10_000);

    assert_eq!(w.balance(&reader), 45 * USDC);
    assert_eq!(w.balance(&w.treasury), 5 * USDC);
    assert_eq!(w.balance(&w.facility), before);
    assert_eq!(w.escrow(), 0);
    assert_eq!(w.client.get_case(&id).unwrap().status, CaseStatus::Paid);
    assert_eq!(w.registry.reader_stats(&reader).disputes_won, 1);
}

#[test]
fn ruling_for_the_facility_refunds_in_full() {
    let w = world();
    let (id, reader) = w.disputed();
    let before = w.balance(&w.facility);

    w.client.resolve(&w.arbiter(), &id, &0);

    assert_eq!(w.balance(&reader), 0);
    assert_eq!(w.balance(&w.treasury), 0);
    assert_eq!(w.balance(&w.facility), before + PRICE);
    assert_eq!(w.escrow(), 0);
    assert_eq!(w.client.get_case(&id).unwrap().status, CaseStatus::Refunded);
    assert_eq!(w.registry.reader_stats(&reader).disputes_lost, 1);
}

#[test]
fn split_ruling_divides_escrow_and_fees_only_the_reader_part() {
    let w = world();
    let (id, reader) = w.disputed();
    let before = w.balance(&w.facility);

    // Reader earned 60% of 50 USDC = 30; fee is 10% of that.
    w.client.resolve(&w.arbiter(), &id, &6_000);

    assert_eq!(w.balance(&reader), 27 * USDC);
    assert_eq!(w.balance(&w.treasury), 3 * USDC);
    assert_eq!(w.balance(&w.facility), before + 20 * USDC);
    assert_eq!(w.escrow(), 0);
    assert_eq!(w.client.get_case(&id).unwrap().status, CaseStatus::Split);
}

#[test]
fn only_arbiters_resolve() {
    let w = world();
    let (id, _) = w.disputed();
    let stranger = Address::generate(&w.e);
    assert!(w.client.try_resolve(&stranger, &id, &5_000).is_err());
    assert!(w.client.try_resolve(&w.router(), &id, &5_000).is_err());
    assert_eq!(w.client.get_case(&id).unwrap().status, CaseStatus::Disputed);
}

#[test]
fn parties_cannot_arbitrate_their_own_case() {
    let w = world();
    let (id, reader) = w.disputed();
    for party in [reader, w.facility.clone()] {
        w.client.grant_role(&party, &role::ARBITER, &w.admin);
        assert_eq!(
            w.client.try_resolve(&party, &id, &10_000),
            Err(Ok(CasesError::ConflictOfInterest.into()))
        );
    }
}

#[test]
fn share_cannot_exceed_the_whole_price() {
    let w = world();
    let (id, _) = w.disputed();
    assert_eq!(
        w.client.try_resolve(&w.arbiter(), &id, &10_001),
        Err(Ok(CasesError::InvalidShare.into()))
    );
}

#[test]
fn resolution_works_while_paused_and_only_once() {
    let w = world();
    let (id, _) = w.disputed();
    let arbiter = w.arbiter();
    w.client.pause(&w.admin);
    w.client.resolve(&arbiter, &id, &5_000);
    assert_eq!(
        w.client.try_resolve(&arbiter, &id, &5_000),
        Err(Ok(CasesError::WrongStatus.into()))
    );
}

#[test]
fn odd_amounts_never_leave_dust_in_escrow() {
    let w = world();
    let (id, _) = w.disputed();
    // 50 USDC at 33.33% does not divide evenly.
    w.client.resolve(&w.arbiter(), &id, &3_333);
    assert_eq!(w.escrow(), 0);
}
