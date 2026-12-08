use soroban_sdk::{
    testutils::{Address as _, Events as _, Ledger},
    Address,
};

use super::{bytes, setup};
use crate::{RegistryError, Status};

#[test]
fn registers_a_pending_reader() {
    let s = setup();
    s.e.ledger().set_timestamp(1_000);
    let reader = s.new_reader();

    let record = s.client.get_reader(&reader).unwrap();
    assert_eq!(record.status, Status::Pending);
    assert_eq!(record.modalities, 0);
    assert!(record.jurisdictions.is_empty());
    assert!(!record.available);
    assert_eq!(record.registered_at, 1_000);
    assert_eq!(record.enc_pubkey, bytes(&s.e, 1));
}

#[test]
fn registration_emits_an_event() {
    let s = setup();
    s.new_reader();
    assert_eq!(s.e.events().all().events().len(), 1);
}

#[test]
fn cannot_register_twice() {
    let s = setup();
    let reader = s.new_reader();
    let result = s
        .client
        .try_register_reader(&reader, &bytes(&s.e, 1), &bytes(&s.e, 2));
    assert_eq!(result, Err(Ok(RegistryError::AlreadyRegistered.into())));
}

#[test]
fn registration_is_blocked_while_paused() {
    let s = setup();
    s.client.pause(&s.admin);
    let reader = Address::generate(&s.e);
    assert!(s
        .client
        .try_register_reader(&reader, &bytes(&s.e, 1), &bytes(&s.e, 2))
        .is_err());
}

#[test]
fn unknown_reader_is_none() {
    let s = setup();
    assert_eq!(s.client.get_reader(&Address::generate(&s.e)), None);
}

#[test]
fn reader_rotates_key() {
    let s = setup();
    let reader = s.new_reader();
    s.client.rotate_key(&reader, &bytes(&s.e, 9));
    assert_eq!(
        s.client.get_reader(&reader).unwrap().enc_pubkey,
        bytes(&s.e, 9)
    );
}

#[test]
fn reader_toggles_availability() {
    let s = setup();
    let reader = s.new_reader();
    s.client.set_availability(&reader, &true);
    assert!(s.client.get_reader(&reader).unwrap().available);
    s.client.set_availability(&reader, &false);
    assert!(!s.client.get_reader(&reader).unwrap().available);
}

#[test]
fn unregistered_reader_cannot_change_settings() {
    let s = setup();
    let stranger = Address::generate(&s.e);
    assert_eq!(
        s.client.try_set_availability(&stranger, &true),
        Err(Ok(RegistryError::NotRegistered.into()))
    );
    assert_eq!(
        s.client.try_rotate_key(&stranger, &bytes(&s.e, 3)),
        Err(Ok(RegistryError::NotRegistered.into()))
    );
}
