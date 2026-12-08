use soroban_sdk::{contracttype, panic_with_error, Address, Env};

use crate::admin::CasesError;

/// Highest platform fee the contract accepts: 20%.
pub const MAX_FEE_BPS: u32 = 2_000;

pub const HOUR: u64 = 3_600;
pub const DAY: u64 = 24 * HOUR;
/// Bounds for every time window on a case (claim, report, review). Long
/// enough for a slow routine read, short enough that funds never sit in
/// escrow for months.
pub const MIN_WINDOW: u64 = 5 * 60;
pub const MAX_WINDOW: u64 = 30 * DAY;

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
    /// Smallest price a case can be opened with, in token units.
    pub min_price: i128,
    /// Seconds a facility has to accept or dispute a report before it can be
    /// finalized by anyone.
    pub review_window: u64,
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

pub fn validate_price(e: &Env, price: i128) {
    if price <= 0 {
        panic_with_error!(e, CasesError::InvalidPrice);
    }
}

pub fn validate_window(e: &Env, seconds: u64) {
    if !(MIN_WINDOW..=MAX_WINDOW).contains(&seconds) {
        panic_with_error!(e, CasesError::InvalidWindow);
    }
}

pub fn validate_config(e: &Env, config: &Config) {
    validate_fee(e, config.fee_bps);
    validate_price(e, config.min_price);
    validate_window(e, config.review_window);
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
