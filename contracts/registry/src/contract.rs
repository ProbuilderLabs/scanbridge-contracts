use soroban_sdk::{
    contract, contractimpl, panic_with_error, Address, BytesN, Env, String, Symbol, Vec,
};
use stellar_access::access_control::{set_admin, AccessControl};
use stellar_contract_utils::{
    pausable::{self, Pausable},
    upgradeable::{self, Upgradeable},
};
use stellar_macros::when_not_paused;

use crate::{
    admin::{require_admin, RegistryError},
    events::{ReaderAvailabilityChanged, ReaderKeyRotated, ReaderRegistered},
    storage::{extend_instance, read_reader, write_reader, Reader, Status},
};

#[contract]
pub struct Registry;

fn existing_reader(e: &Env, reader: &Address) -> Reader {
    read_reader(e, reader).unwrap_or_else(|| panic_with_error!(e, RegistryError::NotRegistered))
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
