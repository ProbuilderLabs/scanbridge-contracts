extern crate std;

mod config;

use soroban_sdk::{testutils::Address as _, Address, Env};

use crate::{storage::DAY, Cases, CasesClient, Config};

/// 10 USDC with 7 decimals.
pub const MIN_PRICE: i128 = 10 * 10_000_000;

pub struct Setup {
    pub e: Env,
    pub client: CasesClient<'static>,
    pub admin: Address,
    pub config: Config,
}

pub fn config_with_fee(e: &Env, fee_bps: u32) -> Config {
    Config {
        registry: Address::generate(e),
        token: Address::generate(e),
        treasury: Address::generate(e),
        fee_bps,
        min_price: MIN_PRICE,
        review_window: 2 * DAY,
    }
}

pub fn deploy(e: &Env, config: &Config) -> (CasesClient<'static>, Address) {
    let admin = Address::generate(e);
    let id = e.register(Cases, (&admin, config.clone()));
    (CasesClient::new(e, &id), admin)
}

pub fn setup(fee_bps: u32) -> Setup {
    let e = Env::default();
    e.mock_all_auths();
    let config = config_with_fee(&e, fee_bps);
    let (client, admin) = deploy(&e, &config);
    Setup {
        e,
        client,
        admin,
        config,
    }
}
