use scanbridge_shared::Outcome;
use soroban_sdk::{contractevent, Address, Symbol};

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReaderRegistered {
    #[topic]
    pub reader: Address,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReaderKeyRotated {
    #[topic]
    pub reader: Address,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReaderAvailabilityChanged {
    #[topic]
    pub reader: Address,
    pub available: bool,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReaderVerified {
    #[topic]
    pub reader: Address,
    pub verifier: Address,
    pub modalities: u32,
    pub license_expiry: u64,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReaderSuspended {
    #[topic]
    pub reader: Address,
    pub by: Address,
    pub reason: Symbol,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FacilityRegistered {
    #[topic]
    pub facility: Address,
    pub country: Symbol,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FacilityVerified {
    #[topic]
    pub facility: Address,
    pub verifier: Address,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FacilitySuspended {
    #[topic]
    pub facility: Address,
    pub by: Address,
    pub reason: Symbol,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutcomeRecorded {
    #[topic]
    pub reader: Address,
    pub outcome: Outcome,
}
