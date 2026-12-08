use scanbridge_shared::{role, Outcome};
use soroban_sdk::{testutils::Address as _, Address};

use super::{setup, Setup};
use crate::{ReaderStats, RegistryError};

fn cases_contract(s: &Setup) -> Address {
    let cases = Address::generate(&s.e);
    s.client.grant_role(&cases, &role::CASES, &s.admin);
    cases
}

#[test]
fn new_reader_has_empty_stats() {
    let s = setup();
    let reader = s.active_reader();
    assert_eq!(s.client.reader_stats(&reader), ReaderStats::default());
}

#[test]
fn records_each_outcome() {
    let s = setup();
    let cases = cases_contract(&s);
    let reader = s.active_reader();

    s.client
        .record_outcome(&cases, &reader, &Outcome::Completed);
    s.client
        .record_outcome(&cases, &reader, &Outcome::Completed);
    s.client
        .record_outcome(&cases, &reader, &Outcome::ClaimExpired);
    s.client
        .record_outcome(&cases, &reader, &Outcome::DisputeLost);
    s.client
        .record_outcome(&cases, &reader, &Outcome::DisputeWon);

    assert_eq!(
        s.client.reader_stats(&reader),
        ReaderStats {
            completed: 2,
            claim_expired: 1,
            disputes_lost: 1,
            disputes_won: 1,
        }
    );
}

#[test]
fn only_the_cases_contract_records_outcomes() {
    let s = setup();
    let reader = s.active_reader();
    let stranger = Address::generate(&s.e);
    assert!(s
        .client
        .try_record_outcome(&stranger, &reader, &Outcome::Completed)
        .is_err());
    // Verifiers cannot write reputation either.
    let verifier = s.new_verifier();
    assert!(s
        .client
        .try_record_outcome(&verifier, &reader, &Outcome::Completed)
        .is_err());
}

#[test]
fn rejects_outcomes_for_unknown_readers() {
    let s = setup();
    let cases = cases_contract(&s);
    assert_eq!(
        s.client
            .try_record_outcome(&cases, &Address::generate(&s.e), &Outcome::Completed),
        Err(Ok(RegistryError::NotRegistered.into()))
    );
}

#[test]
fn records_outcomes_while_paused() {
    let s = setup();
    let cases = cases_contract(&s);
    let reader = s.active_reader();
    s.client.pause(&s.admin);
    s.client
        .record_outcome(&cases, &reader, &Outcome::Completed);
    assert_eq!(s.client.reader_stats(&reader).completed, 1);
}

#[test]
fn suspended_readers_still_get_outcomes() {
    let s = setup();
    let cases = cases_contract(&s);
    let reader = s.active_reader();
    s.client
        .suspend_reader(&s.admin, &reader, &soroban_sdk::symbol_short!("x"));
    s.client
        .record_outcome(&cases, &reader, &Outcome::DisputeLost);
    assert_eq!(s.client.reader_stats(&reader).disputes_lost, 1);
}
