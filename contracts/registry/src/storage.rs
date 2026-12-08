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

#[contracttype]
pub enum DataKey {
    Reader(Address),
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

pub fn extend_instance(e: &Env) {
    e.storage()
        .instance()
        .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
}
