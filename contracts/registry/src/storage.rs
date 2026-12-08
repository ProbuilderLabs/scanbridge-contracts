use soroban_sdk::{contracttype, Address, BytesN, Env, Symbol, Vec};

/// About a day of ledgers at five seconds each.
pub const DAY_IN_LEDGERS: u32 = 17_280;
/// Records are extended once their TTL drops below 30 days...
pub const TTL_THRESHOLD: u32 = 30 * DAY_IN_LEDGERS;
/// ...back up to 60 days.
pub const TTL_EXTEND_TO: u32 = 60 * DAY_IN_LEDGERS;
/// Upper bound on license jurisdictions per reader, to keep records small.
pub const MAX_JURISDICTIONS: u32 = 8;

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Pending,
    Active,
    Suspended,
}

/// A specialist who reads studies.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reader {
    /// X25519 public key that studies are encrypted to.
    pub enc_pubkey: BytesN<32>,
    /// Hash of the offchain profile (name, license number, bio).
    pub profile_hash: BytesN<32>,
    pub status: Status,
    /// Modality flags the reader is verified for. Zero until verified.
    pub modalities: u32,
    /// License jurisdictions, for example `NG` or `GB`.
    pub jurisdictions: Vec<Symbol>,
    /// Unix seconds. Zero until verified.
    pub license_expiry: u64,
    /// Hash of the credential documents a verifier reviewed.
    pub credential_hash: Option<BytesN<32>>,
    /// Whether the reader is taking new cases.
    pub available: bool,
    pub registered_at: u64,
}

/// A hospital, diagnostic center or clinic that opens cases.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Facility {
    /// Hash of the offchain profile (name, address, registration number).
    pub profile_hash: BytesN<32>,
    /// Country code, for example `NG`. Cases default to this jurisdiction.
    pub country: Symbol,
    pub status: Status,
    pub registered_at: u64,
}

/// Running tally of a reader's case outcomes. The router and the UI derive
/// scores from it; the contract only counts.
#[contracttype]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ReaderStats {
    pub completed: u32,
    pub claim_expired: u32,
    pub disputes_lost: u32,
    pub disputes_won: u32,
}

#[contracttype]
pub enum DataKey {
    Reader(Address),
    Facility(Address),
    Stats(Address),
}

pub fn read_reader(e: &Env, reader: &Address) -> Option<Reader> {
    let key = DataKey::Reader(reader.clone());
    let value = e.storage().persistent().get(&key);
    if value.is_some() {
        e.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
    }
    value
}

pub fn write_reader(e: &Env, address: &Address, reader: &Reader) {
    let key = DataKey::Reader(address.clone());
    e.storage().persistent().set(&key, reader);
    e.storage()
        .persistent()
        .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
}

pub fn read_facility(e: &Env, facility: &Address) -> Option<Facility> {
    let key = DataKey::Facility(facility.clone());
    let value = e.storage().persistent().get(&key);
    if value.is_some() {
        e.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
    }
    value
}

pub fn write_facility(e: &Env, address: &Address, facility: &Facility) {
    let key = DataKey::Facility(address.clone());
    e.storage().persistent().set(&key, facility);
    e.storage()
        .persistent()
        .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
}

pub fn read_stats(e: &Env, reader: &Address) -> ReaderStats {
    let key = DataKey::Stats(reader.clone());
    match e.storage().persistent().get(&key) {
        Some(stats) => {
            e.storage()
                .persistent()
                .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
            stats
        }
        None => ReaderStats::default(),
    }
}

pub fn write_stats(e: &Env, reader: &Address, stats: &ReaderStats) {
    let key = DataKey::Stats(reader.clone());
    e.storage().persistent().set(&key, stats);
    e.storage()
        .persistent()
        .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
}

pub fn extend_instance(e: &Env) {
    e.storage()
        .instance()
        .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
}
