extern crate std;

use scanbridge_shared::role;
use soroban_sdk::{testutils::Address as _, Address, Env, String};

use crate::{Registry, RegistryClient};

fn setup() -> (Env, RegistryClient<'static>, Address) {
    let e = Env::default();
    e.mock_all_auths();
    let admin = Address::generate(&e);
    let id = e.register(Registry, (&admin,));
    let client = RegistryClient::new(&e, &id);
    (e, client, admin)
}

#[test]
fn constructor_sets_admin() {
    let (_e, client, admin) = setup();
    assert_eq!(client.get_admin(), Some(admin));
}

#[test]
fn reports_crate_version() {
    let (e, client, _admin) = setup();
    assert_eq!(
        client.version(),
        String::from_str(&e, env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn admin_can_pause_and_unpause() {
    let (_e, client, admin) = setup();
    assert!(!client.paused());
    client.pause(&admin);
    assert!(client.paused());
    client.unpause(&admin);
    assert!(!client.paused());
}

#[test]
fn stranger_cannot_pause() {
    let (e, client, _admin) = setup();
    let stranger = Address::generate(&e);
    assert!(client.try_pause(&stranger).is_err());
    assert!(!client.paused());
}

#[test]
fn admin_can_grant_verifier_role() {
    let (e, client, admin) = setup();
    let verifier = Address::generate(&e);
    client.grant_role(&verifier, &role::VERIFIER, &admin);
    assert!(client.has_role(&verifier, &role::VERIFIER).is_some());
}
