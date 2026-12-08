use soroban_sdk::{contractevent, Address};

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
