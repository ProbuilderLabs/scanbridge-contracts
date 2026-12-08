extern crate std;

mod budget;
mod claim;
mod config;
mod dispute;
mod events;
mod expiry;
mod invariants;
mod open;
mod report;

use scanbridge_registry::RegistryClient;
use scanbridge_shared::{modality, role, Urgency};
use soroban_sdk::{
    symbol_short,
    testutils::Address as _,
    token::{StellarAssetClient, TokenClient},
    vec, Address, BytesN, Env,
};

use crate::{storage::DAY, Cases, CasesClient, Config};

pub const USDC: i128 = 10_000_000;
pub const MIN_PRICE: i128 = 10 * USDC;
pub const PRICE: i128 = 50 * USDC;
pub const FEE_BPS: u32 = 1_000;

pub struct Setup {
    pub e: Env,
    pub client: CasesClient<'static>,
    pub admin: Address,
    pub config: Config,
}

pub fn config_with_fee(e: &Env, fee_bps: u32) -> Config {
    Config {
        registry: Address::generate(e),
        token: Address::generate(e),
        treasury: Address::generate(e),
        fee_bps,
        min_price: MIN_PRICE,
        review_window: 2 * DAY,
    }
}

pub fn deploy(e: &Env, config: &Config) -> (CasesClient<'static>, Address) {
    let admin = Address::generate(e);
    let id = e.register(Cases, (&admin, config.clone()));
    (CasesClient::new(e, &id), admin)
}

pub fn setup(fee_bps: u32) -> Setup {
    let e = Env::default();
    e.mock_all_auths();
    let config = config_with_fee(&e, fee_bps);
    let (client, admin) = deploy(&e, &config);
    Setup {
        e,
        client,
        admin,
        config,
    }
}

/// Cases wired to a real registry and a real token, with one verified and
/// funded facility.
pub struct World {
    pub e: Env,
    pub client: CasesClient<'static>,
    pub registry: RegistryClient<'static>,
    pub token: TokenClient<'static>,
    pub admin: Address,
    pub verifier: Address,
    pub treasury: Address,
    pub facility: Address,
}

pub fn world() -> World {
    let e = Env::default();
    e.mock_all_auths();
    let admin = Address::generate(&e);

    let registry_id = e.register(scanbridge_registry::Registry, (&admin,));
    let registry = RegistryClient::new(&e, &registry_id);
    let sac = e.register_stellar_asset_contract_v2(admin.clone());
    let token = TokenClient::new(&e, &sac.address());
    let treasury = Address::generate(&e);

    let config = Config {
        registry: registry_id,
        token: sac.address(),
        treasury: treasury.clone(),
        fee_bps: FEE_BPS,
        min_price: MIN_PRICE,
        review_window: 2 * DAY,
    };
    let cases_id = e.register(Cases, (&admin, config));
    let client = CasesClient::new(&e, &cases_id);
    registry.grant_role(&cases_id, &role::CASES, &admin);

    let verifier = Address::generate(&e);
    registry.grant_role(&verifier, &role::VERIFIER, &admin);

    let facility = Address::generate(&e);
    registry.register_facility(&facility, &hash(&e, 9), &symbol_short!("NG"));
    registry.verify_facility(&verifier, &facility);
    StellarAssetClient::new(&e, &sac.address()).mint(&facility, &(10_000 * USDC));

    World {
        e,
        client,
        registry,
        token,
        admin,
        verifier,
        treasury,
        facility,
    }
}

pub fn hash(e: &Env, n: u8) -> BytesN<32> {
    BytesN::from_array(e, &[n; 32])
}

impl World {
    /// A reader verified for X-ray and ECG in NG and taking cases.
    pub fn new_reader(&self) -> Address {
        let reader = Address::generate(&self.e);
        self.registry
            .register_reader(&reader, &hash(&self.e, 1), &hash(&self.e, 2));
        self.registry.verify_reader(
            &self.verifier,
            &reader,
            &(modality::XRAY | modality::ECG),
            &vec![&self.e, symbol_short!("NG")],
            &(self.e.ledger().timestamp() + 365 * DAY),
            &hash(&self.e, 3),
        );
        self.registry.set_availability(&reader, &true);
        reader
    }

    pub fn router(&self) -> Address {
        let router = Address::generate(&self.e);
        self.client.grant_role(&router, &role::ROUTER, &self.admin);
        router
    }

    /// Opens a case and has a fresh reader claim it.
    pub fn claimed(&self) -> (u64, Address) {
        let id = self.open();
        let reader = self.new_reader();
        self.client.claim(&reader, &id);
        (id, reader)
    }

    pub fn arbiter(&self) -> Address {
        let arbiter = Address::generate(&self.e);
        self.client
            .grant_role(&arbiter, &role::ARBITER, &self.admin);
        arbiter
    }

    /// Opens, claims, reports and disputes a case.
    pub fn disputed(&self) -> (u64, Address) {
        let (id, reader) = self.reported();
        self.client.dispute(&id, &hash(&self.e, 6));
        (id, reader)
    }

    /// Opens, claims and reports a case.
    pub fn reported(&self) -> (u64, Address) {
        let (id, reader) = self.claimed();
        self.client.submit_report(&id, &hash(&self.e, 8));
        (id, reader)
    }

    /// Opens a routine NG X-ray case at `PRICE`, one day to claim and one
    /// day to report.
    pub fn open(&self) -> u64 {
        self.client.open_case(
            &self.facility,
            &modality::XRAY,
            &symbol_short!("NG"),
            &Urgency::Routine,
            &PRICE,
            &hash(&self.e, 5),
            &DAY,
            &DAY,
        )
    }

    pub fn balance(&self, who: &Address) -> i128 {
        self.token.balance(who)
    }

    pub fn escrow(&self) -> i128 {
        self.token.balance(&self.client.address)
    }
}
