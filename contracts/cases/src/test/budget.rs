//! Resource budgets measured against the release WASM, so VM instantiation and
//! storage costs are counted the way the network counts them. Ignored by
//! default because they need `stellar contract build` first: run them with
//! `make budget`.

extern crate std;

use scanbridge_registry::RegistryClient;
use scanbridge_shared::{modality, role, Urgency};
use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, EnvTestConfig, Ledger},
    token::StellarAssetClient,
    vec, Address, Env, Vec,
};

use super::{hash, FEE_BPS, MIN_PRICE, PRICE, USDC};
use crate::{storage::DAY, storage::MAX_OFFER, CasesClient, Config};

const WASM_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../target/wasm32v1-none/release"
);

/// Mainnet allows 400M instructions and 40 MiB per transaction. Every call
/// costs under 2.5M instructions and 3 MiB today, so these ceilings leave room
/// to grow and still fail on a change that makes a call several times costlier.
const MAX_INSTRUCTIONS: i64 = 10_000_000;
const MAX_MEM_BYTES: i64 = 6 * 1024 * 1024;

fn wasm(name: &str) -> std::vec::Vec<u8> {
    let path = std::format!("{WASM_DIR}/{name}.wasm");
    std::fs::read(&path)
        .unwrap_or_else(|_| panic!("{path} is missing, run `stellar contract build`"))
}

struct Bench {
    e: Env,
    client: CasesClient<'static>,
    registry: RegistryClient<'static>,
    admin: Address,
    verifier: Address,
    facility: Address,
}

impl Bench {
    fn new() -> Self {
        let e = Env::new_with_config(EnvTestConfig {
            capture_snapshot_at_drop: false,
        });
        e.mock_all_auths();
        let admin = Address::generate(&e);

        let registry_id = e.register(wasm("scanbridge_registry").as_slice(), (&admin,));
        let registry = RegistryClient::new(&e, &registry_id);
        let sac = e.register_stellar_asset_contract_v2(admin.clone());
        let config = Config {
            registry: registry_id,
            token: sac.address(),
            treasury: Address::generate(&e),
            fee_bps: FEE_BPS,
            min_price: MIN_PRICE,
            review_window: 2 * DAY,
        };
        let cases_id = e.register(wasm("scanbridge_cases").as_slice(), (&admin, config));
        let client = CasesClient::new(&e, &cases_id);
        registry.grant_role(&cases_id, &role::CASES, &admin);

        let verifier = Address::generate(&e);
        registry.grant_role(&verifier, &role::VERIFIER, &admin);
        let facility = Address::generate(&e);
        registry.register_facility(&facility, &hash(&e, 9), &symbol_short!("NG"));
        registry.verify_facility(&verifier, &facility);
        StellarAssetClient::new(&e, &sac.address()).mint(&facility, &(10_000 * USDC));

        Bench {
            e,
            client,
            registry,
            admin,
            verifier,
            facility,
        }
    }

    fn reader(&self) -> Address {
        let reader = Address::generate(&self.e);
        self.registry
            .register_reader(&reader, &hash(&self.e, 1), &hash(&self.e, 2));
        self.registry.verify_reader(
            &self.verifier,
            &reader,
            &modality::XRAY,
            &vec![&self.e, symbol_short!("NG")],
            &(self.e.ledger().timestamp() + 365 * DAY),
            &hash(&self.e, 3),
        );
        self.registry.set_availability(&reader, &true);
        reader
    }

    fn open(&self) -> u64 {
        self.client.open_case(
            &self.facility,
            &modality::XRAY,
            &symbol_short!("NG"),
            &Urgency::Stat,
            &PRICE,
            &hash(&self.e, 5),
            &DAY,
            &DAY,
        )
    }

    fn reported(&self) -> u64 {
        let id = self.open();
        self.client.claim(&self.reader(), &id);
        self.client.submit_report(&id, &hash(&self.e, 8));
        id
    }

    /// Checks the resources of the call just made.
    fn check(&self, call: &str) {
        let r = self.e.cost_estimate().resources();
        std::eprintln!(
            "{call:<14} {:>11} instructions {:>9} bytes {:>2} writes",
            r.instructions,
            r.mem_bytes,
            r.write_entries
        );
        assert!(
            r.instructions < MAX_INSTRUCTIONS,
            "{call} used {} instructions",
            r.instructions
        );
        assert!(
            r.mem_bytes < MAX_MEM_BYTES,
            "{call} used {} bytes",
            r.mem_bytes
        );
    }
}

#[test]
#[ignore = "needs the release WASM, run with `make budget`"]
fn open_case_and_the_happy_path_fit_the_budget() {
    let b = Bench::new();
    let id = b.open();
    b.check("open_case");

    let reader = b.reader();
    b.client.claim(&reader, &id);
    b.check("claim");

    b.client.submit_report(&id, &hash(&b.e, 8));
    b.check("submit_report");

    b.client.accept(&id);
    b.check("accept");
}

#[test]
#[ignore = "needs the release WASM, run with `make budget`"]
fn a_full_shortlist_fits_the_budget() {
    let b = Bench::new();
    let router = Address::generate(&b.e);
    b.client.grant_role(&router, &role::ROUTER, &b.admin);
    let id = b.open();
    let mut readers = Vec::new(&b.e);
    for _ in 0..MAX_OFFER {
        readers.push_back(b.reader());
    }

    b.client
        .offer(&router, &id, &readers, &(b.e.ledger().timestamp() + DAY));
    b.check("offer");

    // The last reader on the list is the slowest to find.
    b.client.claim(&readers.last().unwrap(), &id);
    b.check("claim");
}

#[test]
#[ignore = "needs the release WASM, run with `make budget`"]
fn deadline_calls_fit_the_budget() {
    let b = Bench::new();
    let reported = b.reported();
    let claimed = b.open();
    b.client.claim(&b.reader(), &claimed);
    let open = b.open();

    b.e.ledger().set_timestamp(3 * DAY);
    b.client.finalize(&reported);
    b.check("finalize");
    b.client.expire_claim(&claimed);
    b.check("expire_claim");
    b.client.expire_open(&open);
    b.check("expire_open");
}

#[test]
#[ignore = "needs the release WASM, run with `make budget`"]
fn a_dispute_and_its_split_fit_the_budget() {
    let b = Bench::new();
    let arbiter = Address::generate(&b.e);
    b.client.grant_role(&arbiter, &role::ARBITER, &b.admin);
    let id = b.reported();

    b.client.dispute(&id, &hash(&b.e, 6));
    b.check("dispute");
    b.client.resolve(&arbiter, &id, &4_000);
    b.check("resolve");
}
