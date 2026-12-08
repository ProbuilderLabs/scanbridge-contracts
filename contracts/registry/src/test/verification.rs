use scanbridge_shared::modality;
use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, Ledger},
    vec, Address, Vec,
};

use super::{bytes, setup};
use crate::{RegistryError, Status};

const YEAR: u64 = 365 * 24 * 3600;

#[test]
fn verifier_activates_a_reader() {
    let s = setup();
    let reader = s.active_reader();
    let record = s.client.get_reader(&reader).unwrap();
    assert_eq!(record.status, Status::Active);
    assert_eq!(record.modalities, modality::XRAY | modality::ECG);
    assert_eq!(record.credential_hash, Some(bytes(&s.e, 7)));
}

#[test]
fn only_verifiers_can_verify() {
    let s = setup();
    let reader = s.new_reader();
    let stranger = Address::generate(&s.e);
    let result = s.client.try_verify_reader(
        &stranger,
        &reader,
        &modality::XRAY,
        &vec![&s.e, symbol_short!("NG")],
        &YEAR,
        &bytes(&s.e, 7),
    );
    assert!(result.is_err());
}

#[test]
fn rejects_bad_verification_input() {
    let s = setup();
    let reader = s.new_reader();
    let verifier = s.new_verifier();
    let ng = vec![&s.e, symbol_short!("NG")];
    s.e.ledger().set_timestamp(1_000);

    let bad_modalities =
        s.client
            .try_verify_reader(&verifier, &reader, &(1 << 20), &ng, &YEAR, &bytes(&s.e, 7));
    assert_eq!(
        bad_modalities,
        Err(Ok(RegistryError::InvalidModalities.into()))
    );

    let none = Vec::new(&s.e);
    let no_jurisdictions = s.client.try_verify_reader(
        &verifier,
        &reader,
        &modality::XRAY,
        &none,
        &YEAR,
        &bytes(&s.e, 7),
    );
    assert_eq!(
        no_jurisdictions,
        Err(Ok(RegistryError::InvalidJurisdictions.into()))
    );

    let expired = s.client.try_verify_reader(
        &verifier,
        &reader,
        &modality::XRAY,
        &ng,
        &1_000,
        &bytes(&s.e, 7),
    );
    assert_eq!(expired, Err(Ok(RegistryError::LicenseExpired.into())));
}

#[test]
fn cannot_verify_unknown_reader() {
    let s = setup();
    let verifier = s.new_verifier();
    let result = s.client.try_verify_reader(
        &verifier,
        &Address::generate(&s.e),
        &modality::XRAY,
        &vec![&s.e, symbol_short!("NG")],
        &YEAR,
        &bytes(&s.e, 7),
    );
    assert_eq!(result, Err(Ok(RegistryError::NotRegistered.into())));
}

#[test]
fn eligibility_requires_every_condition() {
    let s = setup();
    let ng = symbol_short!("NG");
    let reader = s.active_reader();
    assert!(s.client.is_eligible(&reader, &modality::XRAY, &ng));
    assert!(s.client.is_eligible(&reader, &modality::ECG, &ng));

    // Wrong modality, several modalities at once, wrong jurisdiction.
    assert!(!s.client.is_eligible(&reader, &modality::CT, &ng));
    assert!(!s
        .client
        .is_eligible(&reader, &(modality::XRAY | modality::ECG), &ng));
    assert!(!s
        .client
        .is_eligible(&reader, &modality::XRAY, &symbol_short!("GB")));

    // Not available.
    s.client.set_availability(&reader, &false);
    assert!(!s.client.is_eligible(&reader, &modality::XRAY, &ng));
    s.client.set_availability(&reader, &true);

    // License expired.
    s.e.ledger()
        .set_timestamp(s.e.ledger().timestamp() + YEAR + 1);
    assert!(!s.client.is_eligible(&reader, &modality::XRAY, &ng));
}

#[test]
fn pending_and_unknown_readers_are_not_eligible() {
    let s = setup();
    let ng = symbol_short!("NG");
    let pending = s.new_reader();
    s.client.set_availability(&pending, &true);
    assert!(!s.client.is_eligible(&pending, &modality::XRAY, &ng));
    assert!(!s
        .client
        .is_eligible(&Address::generate(&s.e), &modality::XRAY, &ng));
}

#[test]
fn verifier_or_admin_can_suspend() {
    let s = setup();
    let ng = symbol_short!("NG");
    let reader = s.active_reader();
    let verifier = s.new_verifier();

    s.client
        .suspend_reader(&verifier, &reader, &symbol_short!("fraud"));
    let record = s.client.get_reader(&reader).unwrap();
    assert_eq!(record.status, Status::Suspended);
    assert!(!record.available);
    assert!(!s.client.is_eligible(&reader, &modality::XRAY, &ng));

    let other = s.active_reader();
    s.client
        .suspend_reader(&s.admin, &other, &symbol_short!("quality"));
    assert_eq!(
        s.client.get_reader(&other).unwrap().status,
        Status::Suspended
    );
}

#[test]
fn strangers_cannot_suspend() {
    let s = setup();
    let reader = s.active_reader();
    let stranger = Address::generate(&s.e);
    assert_eq!(
        s.client
            .try_suspend_reader(&stranger, &reader, &symbol_short!("x")),
        Err(Ok(RegistryError::Unauthorized.into()))
    );
}

#[test]
fn suspension_works_while_paused() {
    let s = setup();
    let reader = s.active_reader();
    s.client.pause(&s.admin);
    s.client
        .suspend_reader(&s.admin, &reader, &symbol_short!("x"));
    assert_eq!(
        s.client.get_reader(&reader).unwrap().status,
        Status::Suspended
    );
}

#[test]
fn reverification_reinstates_a_suspended_reader() {
    let s = setup();
    let reader = s.active_reader();
    let verifier = s.new_verifier();
    s.client
        .suspend_reader(&verifier, &reader, &symbol_short!("x"));
    s.client.verify_reader(
        &verifier,
        &reader,
        &modality::XRAY,
        &vec![&s.e, symbol_short!("NG")],
        &(s.e.ledger().timestamp() + YEAR),
        &bytes(&s.e, 8),
    );
    s.client.set_availability(&reader, &true);
    assert!(s
        .client
        .is_eligible(&reader, &modality::XRAY, &symbol_short!("NG")));
}
