use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, Ledger},
    Address,
};

use super::{bytes, setup};
use crate::{RegistryError, Status};

#[test]
fn registers_a_pending_facility() {
    let s = setup();
    s.e.ledger().set_timestamp(500);
    let facility = Address::generate(&s.e);
    s.client
        .register_facility(&facility, &bytes(&s.e, 4), &symbol_short!("NG"));

    let record = s.client.get_facility(&facility).unwrap();
    assert_eq!(record.status, Status::Pending);
    assert_eq!(record.country, symbol_short!("NG"));
    assert_eq!(record.registered_at, 500);
    assert!(!s.client.is_facility(&facility));
}

#[test]
fn cannot_register_a_facility_twice() {
    let s = setup();
    let facility = s.active_facility();
    assert_eq!(
        s.client
            .try_register_facility(&facility, &bytes(&s.e, 4), &symbol_short!("NG")),
        Err(Ok(RegistryError::AlreadyRegistered.into()))
    );
}

#[test]
fn verified_facility_can_open_cases() {
    let s = setup();
    let facility = s.active_facility();
    assert_eq!(
        s.client.get_facility(&facility).unwrap().status,
        Status::Active
    );
    assert!(s.client.is_facility(&facility));
}

#[test]
fn only_verifiers_can_verify_facilities() {
    let s = setup();
    let facility = Address::generate(&s.e);
    s.client
        .register_facility(&facility, &bytes(&s.e, 4), &symbol_short!("NG"));
    let stranger = Address::generate(&s.e);
    assert!(s.client.try_verify_facility(&stranger, &facility).is_err());
    assert!(!s.client.is_facility(&facility));
}

#[test]
fn cannot_verify_unknown_facility() {
    let s = setup();
    let verifier = s.new_verifier();
    assert_eq!(
        s.client
            .try_verify_facility(&verifier, &Address::generate(&s.e)),
        Err(Ok(RegistryError::NotRegistered.into()))
    );
}

#[test]
fn suspended_facility_cannot_open_cases() {
    let s = setup();
    let facility = s.active_facility();
    s.client
        .suspend_facility(&s.admin, &facility, &symbol_short!("fraud"));
    assert_eq!(
        s.client.get_facility(&facility).unwrap().status,
        Status::Suspended
    );
    assert!(!s.client.is_facility(&facility));
}

#[test]
fn strangers_cannot_suspend_facilities() {
    let s = setup();
    let facility = s.active_facility();
    let stranger = Address::generate(&s.e);
    assert_eq!(
        s.client
            .try_suspend_facility(&stranger, &facility, &symbol_short!("x")),
        Err(Ok(RegistryError::Unauthorized.into()))
    );
}

#[test]
fn unknown_address_is_not_a_facility() {
    let s = setup();
    assert!(!s.client.is_facility(&Address::generate(&s.e)));
    assert_eq!(s.client.get_facility(&Address::generate(&s.e)), None);
}
