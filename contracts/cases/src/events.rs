use scanbridge_shared::Urgency;
use soroban_sdk::{contractevent, Address, BytesN, Symbol, Vec};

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

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaseOffered {
    #[topic]
    pub case_id: u64,
    pub readers: Vec<Address>,
    pub until: u64,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaseClaimed {
    #[topic]
    pub case_id: u64,
    #[topic]
    pub reader: Address,
    pub report_by: u64,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReportSubmitted {
    #[topic]
    pub case_id: u64,
    #[topic]
    pub reader: Address,
    pub report_hash: BytesN<32>,
    pub review_until: u64,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CasePaid {
    #[topic]
    pub case_id: u64,
    #[topic]
    pub reader: Address,
    pub reader_amount: i128,
    pub fee: i128,
}
