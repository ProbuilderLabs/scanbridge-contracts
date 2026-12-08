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

/// Nobody claimed the case in time; the facility got its money back.
#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaseExpired {
    #[topic]
    pub case_id: u64,
    pub refund: i128,
}

/// The reader missed the report deadline; the case is open again.
#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimLapsed {
    #[topic]
    pub case_id: u64,
    #[topic]
    pub reader: Address,
    pub claim_by: u64,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaseDisputed {
    #[topic]
    pub case_id: u64,
    pub reason_hash: BytesN<32>,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DisputeResolved {
    #[topic]
    pub case_id: u64,
    #[topic]
    pub arbiter: Address,
    pub reader_share_bps: u32,
    pub reader_amount: i128,
    pub facility_refund: i128,
    pub fee: i128,
}
