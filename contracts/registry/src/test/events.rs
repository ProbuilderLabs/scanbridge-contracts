//! The backend indexer decodes these events, so their payloads are part of
//! the public interface.

use scanbridge_shared::{modality, role, Outcome};
use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, Events},
    vec, Address, Event,
};

use super::{bytes, setup, Setup};
use crate::events::{
    FacilityRegistered, FacilitySuspended, FacilityVerified, OutcomeRecorded,
    ReaderAvailabilityChanged, ReaderKeyRotated, ReaderRegistered, ReaderSuspended, ReaderVerified,
};

fn last_is(s: &Setup, event: &impl Event) {
    let all = s.e.events().all().filter_by_contract(&s.client.address);
    let last = all.events().last().expect("an event was emitted").clone();
    assert_eq!(last, event.to_xdr(&s.e, &s.client.address));
}

#[test]
fn reader_lifecycle() {
    let s = setup();
    let reader = s.new_reader();
    last_is(
        &s,
        &ReaderRegistered {
            reader: reader.clone(),
        },
    );

    s.client.rotate_key(&reader, &bytes(&s.e, 9));
    last_is(
        &s,
        &ReaderKeyRotated {
            reader: reader.clone(),
        },
    );

    let verifier = s.new_verifier();
    s.client.verify_reader(
        &verifier,
        &reader,
        &modality::ECG,
        &vec![&s.e, symbol_short!("GH")],
        &1_000,
        &bytes(&s.e, 7),
    );
    last_is(
        &s,
        &ReaderVerified {
            reader: reader.clone(),
            verifier,
            modalities: modality::ECG,
            license_expiry: 1_000,
        },
    );

    s.client.set_availability(&reader, &true);
    last_is(
        &s,
        &ReaderAvailabilityChanged {
            reader: reader.clone(),
            available: true,
        },
    );

    s.client
        .suspend_reader(&s.admin, &reader, &symbol_short!("license"));
    last_is(
        &s,
        &ReaderSuspended {
            reader,
            by: s.admin.clone(),
            reason: symbol_short!("license"),
        },
    );
}

#[test]
fn facility_lifecycle() {
    let s = setup();
    let facility = Address::generate(&s.e);
    s.client
        .register_facility(&facility, &bytes(&s.e, 4), &symbol_short!("NG"));
    last_is(
        &s,
        &FacilityRegistered {
            facility: facility.clone(),
            country: symbol_short!("NG"),
        },
    );

    let verifier = s.new_verifier();
    s.client.verify_facility(&verifier, &facility);
    last_is(
        &s,
        &FacilityVerified {
            facility: facility.clone(),
            verifier,
        },
    );

    s.client
        .suspend_facility(&s.admin, &facility, &symbol_short!("fraud"));
    last_is(
        &s,
        &FacilitySuspended {
            facility,
            by: s.admin.clone(),
            reason: symbol_short!("fraud"),
        },
    );
}

#[test]
fn outcomes() {
    let s = setup();
    let reader = s.active_reader();
    let cases = Address::generate(&s.e);
    s.client.grant_role(&cases, &role::CASES, &s.admin);
    s.client
        .record_outcome(&cases, &reader, &Outcome::DisputeWon);
    last_is(
        &s,
        &OutcomeRecorded {
            reader,
            outcome: Outcome::DisputeWon,
        },
    );
}
