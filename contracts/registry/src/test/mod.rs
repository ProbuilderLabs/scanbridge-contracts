extern crate std;

mod admin;
mod readers;

use soroban_sdk::{testutils::Address as _, Address, BytesN, Env};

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
}
