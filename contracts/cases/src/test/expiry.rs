use scanbridge_shared::CaseStatus;
use soroban_sdk::{testutils::Ledger, vec};

use super::{world, PRICE};
use crate::{storage::DAY, CasesError};

#[test]
fn unclaimed_case_refunds_after_claim_deadline() {
    let w = world();
    let before = w.balance(&w.facility);
    let id = w.open();

    w.e.ledger().set_timestamp(DAY);
    assert_eq!(
        w.client.try_expire_open(&id),
        Err(Ok(CasesError::DeadlineNotReached.into()))
    );

    w.e.ledger().set_timestamp(DAY + 1);
    w.client.expire_open(&id);
    assert_eq!(w.balance(&w.facility), before);
    assert_eq!(w.escrow(), 0);
    assert_eq!(w.client.get_case(&id).unwrap().status, CaseStatus::Refunded);
}

#[test]
fn expiring_clears_a_stale_offer() {
    let w = world();
    let id = w.open();
    let router = w.router();
    w.client
        .offer(&router, &id, &vec![&w.e, w.new_reader()], &3_600);
    w.e.ledger().set_timestamp(DAY + 1);
    w.client.expire_open(&id);
    assert_eq!(w.client.get_offer(&id), None);
}

#[test]
fn lapsed_claim_reopens_the_case() {
    let w = world();
    let (id, reader) = w.claimed();
    let report_by = w.client.get_case(&id).unwrap().deadline;

    w.e.ledger().set_timestamp(report_by);
    assert_eq!(
        w.client.try_expire_claim(&id),
        Err(Ok(CasesError::DeadlineNotReached.into()))
    );

    w.e.ledger().set_timestamp(report_by + 1);
    w.client.expire_claim(&id);

    let case = w.client.get_case(&id).unwrap();
    assert_eq!(case.status, CaseStatus::Open);
    assert_eq!(case.reader, None);
    assert_eq!(case.deadline, report_by + 1 + DAY);
    assert_eq!(w.escrow(), PRICE);
    assert_eq!(w.registry.reader_stats(&reader).claim_expired, 1);

    // Someone else can now take it.
    let next = w.new_reader();
    w.client.claim(&next, &id);
    assert_eq!(w.client.get_case(&id).unwrap().reader, Some(next));
}

#[test]
fn late_reader_cannot_report_after_lapse() {
    let w = world();
    let (id, _) = w.claimed();
    w.e.ledger().set_timestamp(2 * DAY);
    w.client.expire_claim(&id);
    assert_eq!(
        w.client.try_submit_report(&id, &super::hash(&w.e, 8)),
        Err(Ok(CasesError::WrongStatus.into()))
    );
}

#[test]
fn facility_can_cancel_after_a_lapse() {
    let w = world();
    let before = w.balance(&w.facility);
    let (id, _) = w.claimed();
    w.e.ledger().set_timestamp(2 * DAY);
    w.client.expire_claim(&id);
    w.client.cancel_case(&id);
    assert_eq!(w.balance(&w.facility), before);
}

#[test]
fn expiry_works_while_paused() {
    let w = world();
    let open = w.open();
    let (claimed, _) = w.claimed();
    w.client.pause(&w.admin);
    w.e.ledger().set_timestamp(2 * DAY);
    w.client.expire_open(&open);
    w.client.expire_claim(&claimed);
    assert_eq!(w.escrow(), PRICE);
}

#[test]
fn expiry_needs_the_right_status() {
    let w = world();
    let (id, _) = w.reported();
    w.e.ledger().set_timestamp(30 * DAY);
    assert_eq!(
        w.client.try_expire_open(&id),
        Err(Ok(CasesError::WrongStatus.into()))
    );
    assert_eq!(
        w.client.try_expire_claim(&id),
        Err(Ok(CasesError::WrongStatus.into()))
    );
}
