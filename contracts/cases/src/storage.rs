use soroban_sdk::{contracttype, panic_with_error, Address, Env};

use crate::admin::CasesError;

/// Highest platform fee the contract accepts: 20%.
pub const MAX_FEE_BPS: u32 = 2_000;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Config {
    /// Registry contract used for eligibility checks.
    pub registry: Address,
    /// Payment token, the USDC Stellar Asset Contract.
    pub token: Address,
    /// Receives the platform fee.
    pub treasury: Address,
    /// Platform fee in basis points, taken only when a reader is paid.
    pub fee_bps: u32,
}

#[contracttype]
enum DataKey {
    Config,
}

pub fn validate_fee(e: &Env, fee_bps: u32) {
    if fee_bps > MAX_FEE_BPS {
        panic_with_error!(e, CasesError::InvalidFee);
    }
}

pub fn read_config(e: &Env) -> Config {
    e.storage()
        .instance()
        .get(&DataKey::Config)
        .expect("config is set in the constructor")
}

pub fn write_config(e: &Env, config: &Config) {
    e.storage().instance().set(&DataKey::Config, config);
}
