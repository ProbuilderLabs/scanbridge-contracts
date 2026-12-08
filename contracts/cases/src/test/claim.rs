use scanbridge_shared::{modality, CaseStatus, Urgency};
use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, Ledger},
    vec, Address,
};

use super::{hash, world, PRICE};
use crate::{storage::DAY, CasesError};

#[test]
fn eligible_reader_claims_and_report_clock_starts() {
    let w = world();
    w.e.ledger().set_timestamp(100);
    let id = w.open();
    let reader = w.new_reader();

    w.e.ledger().set_timestamp(200);
    w.client.claim(&reader, &id);

    let case = w.client.get_case(&id).unwrap();
    assert_eq!(case.status, CaseStatus::Claimed);
    assert_eq!(case.reader, Some(reader));
    assert_eq!(case.deadline, 200 + DAY);
    assert_eq!(w.escrow(), PRICE);
}

#[test]
fn only_one_reader_gets_the_case() {
    let w = world();
    let (id, _) = w.claimed();
    let second = w.new_reader();
    assert_eq!(
        w.client.try_claim(&second, &id),
        Err(Ok(CasesError::WrongStatus.into()))
    );
}

#[test]
fn ineligible_readers_cannot_claim() {
    let w = world();
    let id = w.open();

    let unverified = Address::generate(&w.e);
    w.registry
        .register_reader(&unverified, &hash(&w.e, 1), &hash(&w.e, 2));
    assert_eq!(
        w.client.try_claim(&unverified, &id),
        Err(Ok(CasesError::NotEligible.into()))
    );

    let away = w.new_reader();
    w.registry.set_availability(&away, &false);
    assert_eq!(
        w.client.try_claim(&away, &id),
        Err(Ok(CasesError::NotEligible.into()))
    );

    let mri = w.client.open_case(
        &w.facility,
        &modality::MRI,
        &symbol_short!("NG"),
        &Urgency::Routine,
        &PRICE,
        &hash(&w.e, 5),
        &DAY,
        &DAY,
    );
    assert_eq!(
        w.client.try_claim(&w.new_reader(), &mri),
        Err(Ok(CasesError::NotEligible.into()))
    );

    let kenya = w.client.open_case(
        &w.facility,
        &modality::XRAY,
        &symbol_short!("KE"),
        &Urgency::Routine,
        &PRICE,
        &hash(&w.e, 5),
        &DAY,
        &DAY,
    );
    assert_eq!(
        w.client.try_claim(&w.new_reader(), &kenya),
        Err(Ok(CasesError::NotEligible.into()))
    );
}

#[test]
fn facility_cannot_read_its_own_case() {
    let w = world();
    let id = w.open();
    // The facility's address is also a verified reader.
    w.registry
        .register_reader(&w.facility, &hash(&w.e, 1), &hash(&w.e, 2));
    w.registry.verify_reader(
        &w.verifier,
        &w.facility,
        &modality::XRAY,
        &vec![&w.e, symbol_short!("NG")],
        &(365 * DAY),
        &hash(&w.e, 3),
    );
    w.registry.set_availability(&w.facility, &true);
    assert_eq!(
        w.client.try_claim(&w.facility, &id),
        Err(Ok(CasesError::ConflictOfInterest.into()))
    );
}

#[test]
fn cannot_claim_after_claim_deadline() {
    let w = world();
    let id = w.open();
    let reader = w.new_reader();
    w.e.ledger().set_timestamp(DAY + 1);
    assert_eq!(
        w.client.try_claim(&reader, &id),
        Err(Ok(CasesError::DeadlinePassed.into()))
    );
}

#[test]
fn pause_blocks_claims() {
    let w = world();
    let id = w.open();
    let reader = w.new_reader();
    w.client.pause(&w.admin);
    assert!(w.client.try_claim(&reader, &id).is_err());
}

#[test]
fn shortlisted_readers_get_first_refusal() {
    let w = world();
    let id = w.open();
    let router = w.router();
    let picked = w.new_reader();
    let other = w.new_reader();

    w.client
        .offer(&router, &id, &vec![&w.e, picked.clone()], &3_600);
    assert_eq!(w.client.get_offer(&id).unwrap().until, 3_600);

    assert_eq!(
        w.client.try_claim(&other, &id),
        Err(Ok(CasesError::NotOffered.into()))
    );
    w.client.claim(&picked, &id);
    assert_eq!(w.client.get_case(&id).unwrap().reader, Some(picked));
    assert_eq!(w.client.get_offer(&id), None);
}

#[test]
fn case_opens_to_everyone_when_the_offer_lapses() {
    let w = world();
    let id = w.open();
    let router = w.router();
    let picked = w.new_reader();
    let other = w.new_reader();
    w.client.offer(&router, &id, &vec![&w.e, picked], &3_600);

    w.e.ledger().set_timestamp(3_600);
    w.client.claim(&other, &id);
    assert_eq!(w.client.get_case(&id).unwrap().reader, Some(other));
}

#[test]
fn offers_are_router_only_and_bounded() {
    let w = world();
    let id = w.open();
    let reader = w.new_reader();
    let stranger = Address::generate(&w.e);
    assert!(w
        .client
        .try_offer(&stranger, &id, &vec![&w.e, reader.clone()], &3_600)
        .is_err());

    let router = w.router();
    let bad = |readers, until| w.client.try_offer(&router, &id, &readers, &until);
    assert_eq!(
        bad(vec![&w.e], 3_600),
        Err(Ok(CasesError::InvalidOffer.into()))
    );
    assert_eq!(
        bad(vec![&w.e, reader.clone()], 0),
        Err(Ok(CasesError::InvalidOffer.into()))
    );
    assert_eq!(
        bad(vec![&w.e, reader.clone()], DAY + 1),
        Err(Ok(CasesError::InvalidOffer.into()))
    );
    let mut many = vec![&w.e];
    for _ in 0..11 {
        many.push_back(Address::generate(&w.e));
    }
    assert_eq!(bad(many, 3_600), Err(Ok(CasesError::InvalidOffer.into())));
}

#[test]
fn cannot_offer_a_claimed_case() {
    let w = world();
    let (id, reader) = w.claimed();
    let router = w.router();
    assert_eq!(
        w.client
            .try_offer(&router, &id, &vec![&w.e, reader], &3_600),
        Err(Ok(CasesError::WrongStatus.into()))
    );
}
