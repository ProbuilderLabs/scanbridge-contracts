extern crate std;

use soroban_sdk::{testutils::Address as _, Address, Env};

use crate::{storage::MAX_FEE_BPS, Cases, CasesClient, Config};

struct Setup {
    e: Env,
    client: CasesClient<'static>,
    admin: Address,
    config: Config,
}

fn setup(fee_bps: u32) -> Setup {
    let e = Env::default();
    e.mock_all_auths();
    let admin = Address::generate(&e);
    let config = Config {
        registry: Address::generate(&e),
        token: Address::generate(&e),
        treasury: Address::generate(&e),
        fee_bps,
    };
    let id = e.register(
        Cases,
        (
            &admin,
            &config.registry,
            &config.token,
            &config.treasury,
            fee_bps,
        ),
    );
    let client = CasesClient::new(&e, &id);
    Setup {
        e,
        client,
        admin,
        config,
    }
}

#[test]
fn constructor_stores_config_and_admin() {
    let s = setup(1_000);
    assert_eq!(s.client.config(), s.config);
    assert_eq!(s.client.get_admin(), Some(s.admin));
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn constructor_rejects_fee_above_max() {
    setup(MAX_FEE_BPS + 1);
}

#[test]
fn admin_can_change_fee_within_limit() {
    let s = setup(1_000);
    s.client.set_fee(&s.admin, &MAX_FEE_BPS);
    assert_eq!(s.client.config().fee_bps, MAX_FEE_BPS);
    assert!(s.client.try_set_fee(&s.admin, &(MAX_FEE_BPS + 1)).is_err());
}

#[test]
fn stranger_cannot_change_fee_or_treasury() {
    let s = setup(1_000);
    let stranger = Address::generate(&s.e);
    assert!(s.client.try_set_fee(&stranger, &0).is_err());
    assert!(s.client.try_set_treasury(&stranger, &stranger).is_err());
    assert_eq!(s.client.config(), s.config);
}

#[test]
fn admin_can_pause() {
    let s = setup(1_000);
    s.client.pause(&s.admin);
    assert!(s.client.paused());
}
