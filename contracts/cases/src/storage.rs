use scanbridge_shared::{CaseStatus, Urgency};
use soroban_sdk::{contracttype, panic_with_error, Address, BytesN, Env, Symbol, Vec};

use crate::admin::CasesError;

/// Highest platform fee the contract accepts: 20%.
pub const MAX_FEE_BPS: u32 = 2_000;

pub const HOUR: u64 = 3_600;
pub const DAY: u64 = 24 * HOUR;
/// Most readers the router can offer one case to at once.
pub const MAX_OFFER: u32 = 10;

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

pub const DAY_IN_LEDGERS: u32 = 17_280;
pub const TTL_THRESHOLD: u32 = 30 * DAY_IN_LEDGERS;
pub const TTL_EXTEND_TO: u32 = 60 * DAY_IN_LEDGERS;

/// One study sent for a specialist read. The study itself stays off chain,
/// encrypted; the chain holds hashes, money and deadlines.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Case {
    /// Opens the case and pays for it.
    pub facility: Address,
    /// Single modality flag from `scanbridge_shared::modality`.
    pub modality: u32,
    /// Where the reader must be licensed, for example `NG`.
    pub jurisdiction: Symbol,
    pub urgency: Urgency,
    /// Escrowed amount in token units.
    pub price: i128,
    /// Fee in force when the case was opened, so later fee changes never
    /// touch money already in escrow.
    pub fee_bps: u32,
    /// Hash of the encrypted study manifest.
    pub study_hash: BytesN<32>,
    /// Seconds readers have to claim, used again if a claim lapses.
    pub claim_window: u64,
    /// Seconds a reader has to report once they claim.
    pub report_window: u64,
    pub status: CaseStatus,
    pub reader: Option<Address>,
    pub report_hash: Option<BytesN<32>>,
    /// Meaning follows the status: claim by (Open), report by (Claimed),
    /// review ends (Reported). Zero once disputed or settled.
    pub deadline: u64,
    pub opened_at: u64,
}

/// The router's shortlist for a case. Until `until`, only these readers can
/// claim it; after that any eligible reader can.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Offer {
    pub readers: Vec<Address>,
    pub until: u64,
}

#[contracttype]
enum DataKey {
    Config,
    NextId,
    Case(u64),
    Offer(u64),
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

pub fn next_case_id(e: &Env) -> u64 {
    let id: u64 = e.storage().instance().get(&DataKey::NextId).unwrap_or(1);
    e.storage().instance().set(&DataKey::NextId, &(id + 1));
    id
}

pub fn case_count(e: &Env) -> u64 {
    let next: u64 = e.storage().instance().get(&DataKey::NextId).unwrap_or(1);
    next - 1
}

pub fn read_case(e: &Env, id: u64) -> Option<Case> {
    let key = DataKey::Case(id);
    let value = e.storage().persistent().get(&key);
    if value.is_some() {
        e.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
    }
    value
}

pub fn write_case(e: &Env, id: u64, case: &Case) {
    let key = DataKey::Case(id);
    e.storage().persistent().set(&key, case);
    e.storage()
        .persistent()
        .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
}

pub fn extend_instance(e: &Env) {
    e.storage()
        .instance()
        .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
}

pub fn read_offer(e: &Env, id: u64) -> Option<Offer> {
    e.storage().persistent().get(&DataKey::Offer(id))
}

pub fn write_offer(e: &Env, id: u64, offer: &Offer) {
    let key = DataKey::Offer(id);
    e.storage().persistent().set(&key, offer);
    e.storage()
        .persistent()
        .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
}

pub fn remove_offer(e: &Env, id: u64) {
    e.storage().persistent().remove(&DataKey::Offer(id));
}
