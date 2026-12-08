use scanbridge_shared::CaseStatus;
use soroban_sdk::testutils::{Address as _, Ledger};

use super::{hash, world, PRICE, USDC};
use crate::{storage::DAY, CasesError};

/// 10% of 50 USDC.
const FEE: i128 = 5 * USDC;

#[test]
fn reader_submits_report_and_review_clock_starts() {
    let w = world();
    let (id, reader) = w.claimed();
    w.e.ledger().set_timestamp(500);

    w.client.submit_report(&id, &hash(&w.e, 8));
    assert_eq!(w.e.auths()[0].0, reader);

    let case = w.client.get_case(&id).unwrap();
    assert_eq!(case.status, CaseStatus::Reported);
    assert_eq!(case.report_hash, Some(hash(&w.e, 8)));
    assert_eq!(case.deadline, 500 + 2 * DAY);
}

#[test]
fn report_must_come_before_the_deadline() {
    let w = world();
    let (id, _) = w.claimed();
    w.e.ledger().set_timestamp(DAY + 1);
    assert_eq!(
        w.client.try_submit_report(&id, &hash(&w.e, 8)),
        Err(Ok(CasesError::DeadlinePassed.into()))
    );
}

#[test]
fn cannot_report_an_unclaimed_case_or_report_twice() {
    let w = world();
    let id = w.open();
    assert_eq!(
        w.client.try_submit_report(&id, &hash(&w.e, 8)),
        Err(Ok(CasesError::WrongStatus.into()))
    );
    let (id, _) = w.reported();
    assert_eq!(
        w.client.try_submit_report(&id, &hash(&w.e, 8)),
        Err(Ok(CasesError::WrongStatus.into()))
    );
}

#[test]
fn accepting_pays_reader_and_treasury() {
    let w = world();
    let (id, reader) = w.reported();

    w.client.accept(&id);
    assert_eq!(w.e.auths()[0].0, w.facility);

    assert_eq!(w.balance(&reader), PRICE - FEE);
    assert_eq!(w.balance(&w.treasury), FEE);
    assert_eq!(w.escrow(), 0);
    let case = w.client.get_case(&id).unwrap();
    assert_eq!(case.status, CaseStatus::Paid);
    assert_eq!(case.deadline, 0);
    assert_eq!(w.registry.reader_stats(&reader).completed, 1);
}

#[test]
fn zero_fee_pays_reader_everything() {
    let w = world();
    w.client.set_fee(&w.admin, &0);
    let (id, reader) = w.reported();
    w.client.accept(&id);
    assert_eq!(w.balance(&reader), PRICE);
    assert_eq!(w.balance(&w.treasury), 0);
}

#[test]
fn cannot_accept_before_a_report() {
    let w = world();
    let (id, _) = w.claimed();
    assert_eq!(
        w.client.try_accept(&id),
        Err(Ok(CasesError::WrongStatus.into()))
    );
}

#[test]
fn anyone_finalizes_after_the_review_window() {
    let w = world();
    let (id, reader) = w.reported();
    let review_until = w.client.get_case(&id).unwrap().deadline;

    w.e.ledger().set_timestamp(review_until);
    assert_eq!(
        w.client.try_finalize(&id),
        Err(Ok(CasesError::DeadlineNotReached.into()))
    );

    w.e.ledger().set_timestamp(review_until + 1);
    w.client.finalize(&id);
    assert_eq!(w.balance(&reader), PRICE - FEE);
    assert_eq!(w.client.get_case(&id).unwrap().status, CaseStatus::Paid);
    assert_eq!(
        w.client.try_finalize(&id),
        Err(Ok(CasesError::WrongStatus.into()))
    );
}

#[test]
fn payouts_work_while_paused() {
    let w = world();
    let (id, reader) = w.reported();
    w.client.pause(&w.admin);
    w.client.accept(&id);
    assert_eq!(w.balance(&reader), PRICE - FEE);
}

#[test]
fn payouts_go_to_the_treasury_in_force_at_payout() {
    let w = world();
    let (id, _) = w.reported();
    let new_treasury = soroban_sdk::Address::generate(&w.e);
    w.client.set_treasury(&w.admin, &new_treasury);
    w.client.accept(&id);
    assert_eq!(w.balance(&new_treasury), FEE);
}
