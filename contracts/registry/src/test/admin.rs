use scanbridge_shared::role;
use soroban_sdk::{testutils::Address as _, Address, String};

use super::setup;

#[test]
fn constructor_sets_admin() {
    let s = setup();
    let (client, admin) = (&s.client, s.admin.clone());
    assert_eq!(client.get_admin(), Some(admin));
}

#[test]
fn reports_crate_version() {
    let s = setup();
    let (e, client) = (&s.e, &s.client);
    assert_eq!(
        client.version(),
        String::from_str(e, env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn admin_can_pause_and_unpause() {
    let s = setup();
    let (client, admin) = (&s.client, s.admin.clone());
    assert!(!client.paused());
    client.pause(&admin);
    assert!(client.paused());
    client.unpause(&admin);
    assert!(!client.paused());
}

#[test]
fn stranger_cannot_pause() {
    let s = setup();
    let (e, client) = (&s.e, &s.client);
    let stranger = Address::generate(e);
    assert!(client.try_pause(&stranger).is_err());
    assert!(!client.paused());
}

#[test]
fn admin_can_grant_verifier_role() {
    let s = setup();
    let (e, client, admin) = (&s.e, &s.client, s.admin.clone());
    let verifier = Address::generate(e);
    client.grant_role(&verifier, &role::VERIFIER, &admin);
    assert!(client.has_role(&verifier, &role::VERIFIER).is_some());
}
