use scanbridge_shared::{modality, Outcome};
use soroban_sdk::{
    contract, contractimpl, panic_with_error, Address, BytesN, Env, String, Symbol, Vec,
};
use stellar_access::access_control::{set_admin, AccessControl};
use stellar_contract_utils::{
    pausable::{self, Pausable},
    upgradeable::{self, Upgradeable},
};
use stellar_macros::{only_role, when_not_paused};

use crate::{
    admin::{require_admin, require_verifier_or_admin, RegistryError},
    events::{
        FacilityRegistered, FacilitySuspended, FacilityVerified, OutcomeRecorded,
        ReaderAvailabilityChanged, ReaderKeyRotated, ReaderRegistered, ReaderSuspended,
        ReaderVerified,
    },
    storage::{
        extend_instance, read_facility, read_reader, read_stats, write_facility, write_reader,
        write_stats, Facility, Reader, ReaderStats, Status, MAX_JURISDICTIONS,
    },
};

#[contract]
pub struct Registry;

fn existing_reader(e: &Env, reader: &Address) -> Reader {
    read_reader(e, reader).unwrap_or_else(|| panic_with_error!(e, RegistryError::NotRegistered))
}

fn existing_facility(e: &Env, facility: &Address) -> Facility {
    read_facility(e, facility).unwrap_or_else(|| panic_with_error!(e, RegistryError::NotRegistered))
}

#[contractimpl]
impl Registry {
    pub fn __constructor(e: &Env, admin: Address) {
        set_admin(e, &admin);
        extend_instance(e);
    }

    /// Crate version of the deployed code, for the indexer and the UI.
    pub fn version(e: &Env) -> String {
        String::from_str(e, env!("CARGO_PKG_VERSION"))
    }

    // ---- readers -------------------------------------------------------

    /// A specialist signs up. They stay `Pending` until a verifier checks
    /// their credentials.
    #[when_not_paused]
    pub fn register_reader(
        e: &Env,
        reader: Address,
        enc_pubkey: BytesN<32>,
        profile_hash: BytesN<32>,
    ) {
        reader.require_auth();
        if read_reader(e, &reader).is_some() {
            panic_with_error!(e, RegistryError::AlreadyRegistered);
        }
        let record = Reader {
            enc_pubkey,
            profile_hash,
            status: Status::Pending,
            modalities: 0,
            jurisdictions: Vec::new(e),
            license_expiry: 0,
            credential_hash: None,
            available: false,
            registered_at: e.ledger().timestamp(),
        };
        write_reader(e, &reader, &record);
        extend_instance(e);
        ReaderRegistered { reader }.publish(e);
    }

    pub fn get_reader(e: &Env, reader: Address) -> Option<Reader> {
        read_reader(e, &reader)
    }

    /// Replaces the key studies are encrypted to, for example after a lost device.
    pub fn rotate_key(e: &Env, reader: Address, enc_pubkey: BytesN<32>) {
        reader.require_auth();
        let mut record = existing_reader(e, &reader);
        record.enc_pubkey = enc_pubkey;
        write_reader(e, &reader, &record);
        ReaderKeyRotated { reader }.publish(e);
    }

    /// Readers switch themselves on and off for new cases.
    pub fn set_availability(e: &Env, reader: Address, available: bool) {
        reader.require_auth();
        let mut record = existing_reader(e, &reader);
        record.available = available;
        write_reader(e, &reader, &record);
        ReaderAvailabilityChanged { reader, available }.publish(e);
    }

    /// A verifier approves a reader after checking their credentials offchain.
    /// Calling it again updates the record and reinstates a suspended reader.
    #[when_not_paused]
    #[only_role(verifier, "verifier")]
    pub fn verify_reader(
        e: &Env,
        verifier: Address,
        reader: Address,
        modalities: u32,
        jurisdictions: Vec<Symbol>,
        license_expiry: u64,
        credential_hash: BytesN<32>,
    ) {
        let mut record = existing_reader(e, &reader);
        if !modality::is_valid_set(modalities) {
            panic_with_error!(e, RegistryError::InvalidModalities);
        }
        if jurisdictions.is_empty() || jurisdictions.len() > MAX_JURISDICTIONS {
            panic_with_error!(e, RegistryError::InvalidJurisdictions);
        }
        if license_expiry <= e.ledger().timestamp() {
            panic_with_error!(e, RegistryError::LicenseExpired);
        }
        record.status = Status::Active;
        record.modalities = modalities;
        record.jurisdictions = jurisdictions;
        record.license_expiry = license_expiry;
        record.credential_hash = Some(credential_hash);
        write_reader(e, &reader, &record);
        ReaderVerified {
            reader,
            verifier,
            modalities,
            license_expiry,
        }
        .publish(e);
    }

    /// Takes a reader out of the pool. Works while paused, so bad actors can
    /// always be stopped.
    pub fn suspend_reader(e: &Env, caller: Address, reader: Address, reason: Symbol) {
        require_verifier_or_admin(e, &caller);
        let mut record = existing_reader(e, &reader);
        record.status = Status::Suspended;
        record.available = false;
        write_reader(e, &reader, &record);
        ReaderSuspended {
            reader,
            by: caller,
            reason,
        }
        .publish(e);
    }

    /// Whether `reader` may take a case of `modality` in `jurisdiction` right now.
    pub fn is_eligible(e: &Env, reader: Address, modality: u32, jurisdiction: Symbol) -> bool {
        let Some(record) = read_reader(e, &reader) else {
            return false;
        };
        record.status == Status::Active
            && record.available
            && record.license_expiry > e.ledger().timestamp()
            && modality::is_single(modality)
            && record.modalities & modality != 0
            && record.jurisdictions.contains(&jurisdiction)
    }

    // ---- facilities ----------------------------------------------------

    /// A facility signs up, usually from its smart account. It stays
    /// `Pending` until a verifier confirms it is a real, licensed facility.
    #[when_not_paused]
    pub fn register_facility(
        e: &Env,
        facility: Address,
        profile_hash: BytesN<32>,
        country: Symbol,
    ) {
        facility.require_auth();
        if read_facility(e, &facility).is_some() {
            panic_with_error!(e, RegistryError::AlreadyRegistered);
        }
        let record = Facility {
            profile_hash,
            country: country.clone(),
            status: Status::Pending,
            registered_at: e.ledger().timestamp(),
        };
        write_facility(e, &facility, &record);
        extend_instance(e);
        FacilityRegistered { facility, country }.publish(e);
    }

    #[when_not_paused]
    #[only_role(verifier, "verifier")]
    pub fn verify_facility(e: &Env, verifier: Address, facility: Address) {
        let mut record = existing_facility(e, &facility);
        record.status = Status::Active;
        write_facility(e, &facility, &record);
        FacilityVerified { facility, verifier }.publish(e);
    }

    /// Stops a facility from opening new cases. Existing cases still settle.
    pub fn suspend_facility(e: &Env, caller: Address, facility: Address, reason: Symbol) {
        require_verifier_or_admin(e, &caller);
        let mut record = existing_facility(e, &facility);
        record.status = Status::Suspended;
        write_facility(e, &facility, &record);
        FacilitySuspended {
            facility,
            by: caller,
            reason,
        }
        .publish(e);
    }

    pub fn get_facility(e: &Env, facility: Address) -> Option<Facility> {
        read_facility(e, &facility)
    }

    /// Whether `facility` may open cases right now.
    pub fn is_facility(e: &Env, facility: Address) -> bool {
        read_facility(e, &facility).is_some_and(|f| f.status == Status::Active)
    }

    // ---- reputation ----------------------------------------------------

    /// Called by the cases contract when a case settles. Not gated by pause:
    /// cases must always be able to settle.
    #[only_role(caller, "cases")]
    pub fn record_outcome(e: &Env, caller: Address, reader: Address, outcome: Outcome) {
        existing_reader(e, &reader);
        let mut stats = read_stats(e, &reader);
        match outcome {
            Outcome::Completed => stats.completed += 1,
            Outcome::ClaimExpired => stats.claim_expired += 1,
            Outcome::DisputeLost => stats.disputes_lost += 1,
            Outcome::DisputeWon => stats.disputes_won += 1,
        }
        write_stats(e, &reader, &stats);
        OutcomeRecorded { reader, outcome }.publish(e);
    }

    pub fn reader_stats(e: &Env, reader: Address) -> ReaderStats {
        read_stats(e, &reader)
    }
}

#[contractimpl(contracttrait)]
impl AccessControl for Registry {}

#[contractimpl]
impl Pausable for Registry {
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
impl Upgradeable for Registry {
    fn upgrade(e: &Env, new_wasm_hash: BytesN<32>, operator: Address) {
        require_admin(e, &operator);
        upgradeable::upgrade(e, &new_wasm_hash);
    }
}
