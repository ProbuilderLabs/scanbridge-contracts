use scanbridge_shared::Urgency;
use soroban_sdk::{contractevent, Address, Symbol};

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaseOpened {
    #[topic]
    pub case_id: u64,
    #[topic]
    pub facility: Address,
    pub modality: u32,
    pub jurisdiction: Symbol,
    pub urgency: Urgency,
    pub price: i128,
    pub claim_by: u64,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaseCancelled {
    #[topic]
    pub case_id: u64,
    pub refund: i128,
}
