use scanbridge_shared::Outcome;
use soroban_sdk::{contractclient, Address, Env, Symbol};

/// The parts of the registry contract the cases contract calls.
#[allow(dead_code)]
#[contractclient(name = "RegistryClient")]
pub trait Registry {
    fn is_facility(e: Env, facility: Address) -> bool;
    fn is_eligible(e: Env, reader: Address, modality: u32, jurisdiction: Symbol) -> bool;
    fn record_outcome(e: Env, caller: Address, reader: Address, outcome: Outcome);
}
