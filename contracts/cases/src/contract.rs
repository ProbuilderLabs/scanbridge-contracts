use soroban_sdk::{contract, contractimpl, Address, BytesN, Env, String, Symbol, Vec};
use stellar_access::access_control::{set_admin, AccessControl};
use stellar_contract_utils::{
    pausable::{self, Pausable},
    upgradeable::{self, Upgradeable},
};

use crate::{
    admin::require_admin,
    storage::{
        read_config, validate_config, validate_fee, validate_price, validate_window, write_config,
        Config,
    },
};

#[contract]
pub struct Cases;

#[contractimpl]
impl Cases {
    pub fn __constructor(e: &Env, admin: Address, config: Config) {
        validate_config(e, &config);
        set_admin(e, &admin);
        write_config(e, &config);
    }

    pub fn config(e: &Env) -> Config {
        read_config(e)
    }

    pub fn set_fee(e: &Env, caller: Address, fee_bps: u32) {
        require_admin(e, &caller);
        validate_fee(e, fee_bps);
        let mut config = read_config(e);
        config.fee_bps = fee_bps;
        write_config(e, &config);
    }

    pub fn set_treasury(e: &Env, caller: Address, treasury: Address) {
        require_admin(e, &caller);
        let mut config = read_config(e);
        config.treasury = treasury;
        write_config(e, &config);
    }

    pub fn set_min_price(e: &Env, caller: Address, min_price: i128) {
        require_admin(e, &caller);
        validate_price(e, min_price);
        let mut config = read_config(e);
        config.min_price = min_price;
        write_config(e, &config);
    }

    /// Applies to reports submitted after the change.
    pub fn set_review_window(e: &Env, caller: Address, seconds: u64) {
        require_admin(e, &caller);
        validate_window(e, seconds);
        let mut config = read_config(e);
        config.review_window = seconds;
        write_config(e, &config);
    }

    /// Crate version of the deployed code, for the indexer and the UI.
    pub fn version(e: &Env) -> String {
        String::from_str(e, env!("CARGO_PKG_VERSION"))
    }
}

#[contractimpl(contracttrait)]
impl AccessControl for Cases {}

#[contractimpl]
impl Pausable for Cases {
    fn paused(e: &Env) -> bool {
        pausable::paused(e)
    }

    fn pause(e: &Env, caller: Address) {
        require_admin(e, &caller);
        pausable::pause(e);
    }

    fn unpause(e: &Env, caller: Address) {
        require_admin(e, &caller);
        pausable::unpause(e);
    }
}

#[contractimpl]
impl Upgradeable for Cases {
    fn upgrade(e: &Env, new_wasm_hash: BytesN<32>, operator: Address) {
        require_admin(e, &operator);
        upgradeable::upgrade(e, &new_wasm_hash);
    }
}
