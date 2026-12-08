extern crate std;

mod admin;
mod events;
mod facilities;
mod readers;
mod reputation;
mod verification;

use scanbridge_shared::{modality, role};
use soroban_sdk::{symbol_short, testutils::Address as _, vec, Address, BytesN, Env};

use crate::{Registry, RegistryClient};

pub struct Setup {
    pub e: Env,
    pub client: RegistryClient<'static>,
    pub admin: Address,
}

pub fn setup() -> Setup {
    let e = Env::default();
    e.mock_all_auths();
    let admin = Address::generate(&e);
    let id = e.register(Registry, (&admin,));
    let client = RegistryClient::new(&e, &id);
    Setup { e, client, admin }
}

pub fn bytes(e: &Env, n: u8) -> BytesN<32> {
    BytesN::from_array(e, &[n; 32])
}

impl Setup {
    /// Registers a new pending reader and returns its address.
    pub fn new_reader(&self) -> Address {
        let reader = Address::generate(&self.e);
        self.client
            .register_reader(&reader, &bytes(&self.e, 1), &bytes(&self.e, 2));
        reader
    }

    /// Grants the verifier role to a new address and returns it.
    pub fn new_verifier(&self) -> Address {
        let verifier = Address::generate(&self.e);
        self.client
            .grant_role(&verifier, &role::VERIFIER, &self.admin);
        verifier
    }

    /// Registers and verifies a facility in NG and returns its address.
    pub fn active_facility(&self) -> Address {
        let facility = Address::generate(&self.e);
        self.client
            .register_facility(&facility, &bytes(&self.e, 4), &symbol_short!("NG"));
        let verifier = self.new_verifier();
        self.client.verify_facility(&verifier, &facility);
        facility
    }

    /// Registers, verifies (X-ray and ECG in NG, valid for a year) and
    /// switches on a reader.
    pub fn active_reader(&self) -> Address {
        let reader = self.new_reader();
        let verifier = self.new_verifier();
        self.client.verify_reader(
            &verifier,
            &reader,
            &(modality::XRAY | modality::ECG),
            &vec![&self.e, symbol_short!("NG")],
            &(self.e.ledger().timestamp() + 365 * 24 * 3600),
            &bytes(&self.e, 7),
        );
        self.client.set_availability(&reader, &true);
        reader
    }
}
