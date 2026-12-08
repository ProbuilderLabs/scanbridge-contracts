use scanbridge_shared::{modality, CaseStatus, Outcome, Urgency, BPS_DENOMINATOR};
use soroban_sdk::{
    contract, contractimpl, panic_with_error, token, Address, BytesN, Env, String, Symbol, Vec,
};
use stellar_access::access_control::{set_admin, AccessControl};
use stellar_contract_utils::{
    pausable::{self, Pausable},
    upgradeable::{self, Upgradeable},
};
use stellar_macros::{only_role, when_not_paused};

use crate::{
    admin::{require_admin, CasesError},
    events::{
        CaseCancelled, CaseClaimed, CaseDisputed, CaseExpired, CaseOffered, CaseOpened, CasePaid,
        ClaimLapsed, DisputeResolved, ReportSubmitted,
    },
    registry::RegistryClient,
    storage::{
        case_count, extend_instance, next_case_id, read_case, read_config, read_offer,
        remove_offer, validate_config, validate_fee, validate_price, validate_window, write_case,
        write_config, write_offer, Case, Config, Offer, MAX_OFFER,
    },
};

#[contract]
pub struct Cases;

fn existing_case(e: &Env, id: u64) -> Case {
    read_case(e, id).unwrap_or_else(|| panic_with_error!(e, CasesError::CaseNotFound))
}

fn require_status(e: &Env, case: &Case, status: CaseStatus) {
    if case.status != status {
        panic_with_error!(e, CasesError::WrongStatus);
    }
}

fn require_not_past(e: &Env, deadline: u64) {
    if e.ledger().timestamp() > deadline {
        panic_with_error!(e, CasesError::DeadlinePassed);
    }
}

fn require_past(e: &Env, deadline: u64) {
    if e.ledger().timestamp() <= deadline {
        panic_with_error!(e, CasesError::DeadlineNotReached);
    }
}

/// The reader on a case that has one. Only called past `Claimed`.
fn case_reader(case: &Case) -> Address {
    case.reader.clone().expect("claimed cases have a reader")
}

/// Platform fee on `amount` at the rate frozen on the case.
fn fee_on(amount: i128, fee_bps: u32) -> i128 {
    amount * fee_bps as i128 / BPS_DENOMINATOR as i128
}

fn record(e: &Env, registry: &Address, reader: &Address, outcome: Outcome) {
    RegistryClient::new(e, registry).record_outcome(
        &e.current_contract_address(),
        reader,
        &outcome,
    );
}

/// Pays the reader in full (less the fee) and closes the case.
fn settle_paid(e: &Env, case_id: u64, mut case: Case) {
    let config = read_config(e);
    let reader = case_reader(&case);
    let fee = fee_on(case.price, case.fee_bps);
    let reader_amount = case.price - fee;
    pay(e, &config.token, &config.treasury, fee);
    pay(e, &config.token, &reader, reader_amount);
    case.status = CaseStatus::Paid;
    case.deadline = 0;
    write_case(e, case_id, &case);
    record(e, &config.registry, &reader, Outcome::Completed);
    CasePaid {
        case_id,
        reader,
        reader_amount,
        fee,
    }
    .publish(e);
}

/// Returns the full price of an open case to the facility and closes it.
fn refund_open(e: &Env, case_id: u64, case: &mut Case) {
    let config = read_config(e);
    pay(e, &config.token, &case.facility, case.price);
    case.status = CaseStatus::Refunded;
    case.deadline = 0;
    write_case(e, case_id, case);
    remove_offer(e, case_id);
}

fn pay(e: &Env, token: &Address, to: &Address, amount: i128) {
    if amount > 0 {
        token::Client::new(e, token).transfer(&e.current_contract_address(), to, &amount);
    }
}

#[contractimpl]
impl Cases {
    pub fn __constructor(e: &Env, admin: Address, config: Config) {
        validate_config(e, &config);
        set_admin(e, &admin);
        write_config(e, &config);
        extend_instance(e);
    }

    pub fn config(e: &Env) -> Config {
        read_config(e)
    }

    pub fn set_fee(e: &Env, caller: Address, fee_bps: u32) {
        require_admin(e, &caller);
        validate_fee(e, fee_bps);
        let mut config = read_config(e);
        config.fee_bps = fee_bps;
        write_config(e, &config);
    }

    pub fn set_treasury(e: &Env, caller: Address, treasury: Address) {
        require_admin(e, &caller);
        let mut config = read_config(e);
        config.treasury = treasury;
        write_config(e, &config);
    }

    pub fn set_min_price(e: &Env, caller: Address, min_price: i128) {
        require_admin(e, &caller);
        validate_price(e, min_price);
        let mut config = read_config(e);
        config.min_price = min_price;
        write_config(e, &config);
    }

    /// Applies to reports submitted after the change.
    pub fn set_review_window(e: &Env, caller: Address, seconds: u64) {
        require_admin(e, &caller);
        validate_window(e, seconds);
        let mut config = read_config(e);
        config.review_window = seconds;
        write_config(e, &config);
    }

    // ---- lifecycle -----------------------------------------------------

    /// A verified facility opens a case and escrows `price`. Readers have
    /// `claim_window` seconds to claim it, then `report_window` seconds to
    /// report. Returns the new case id.
    #[allow(clippy::too_many_arguments)]
    #[when_not_paused]
    pub fn open_case(
        e: &Env,
        facility: Address,
        modality: u32,
        jurisdiction: Symbol,
        urgency: Urgency,
        price: i128,
        study_hash: BytesN<32>,
        claim_window: u64,
        report_window: u64,
    ) -> u64 {
        facility.require_auth();
        let config = read_config(e);
        if !modality::is_single(modality) {
            panic_with_error!(e, CasesError::InvalidModality);
        }
        if price < config.min_price {
            panic_with_error!(e, CasesError::InvalidPrice);
        }
        validate_window(e, claim_window);
        validate_window(e, report_window);
        if !RegistryClient::new(e, &config.registry).is_facility(&facility) {
            panic_with_error!(e, CasesError::NotFacility);
        }

        token::Client::new(e, &config.token).transfer(
            &facility,
            e.current_contract_address(),
            &price,
        );

        let now = e.ledger().timestamp();
        let id = next_case_id(e);
        let case = Case {
            facility: facility.clone(),
            modality,
            jurisdiction: jurisdiction.clone(),
            urgency,
            price,
            fee_bps: config.fee_bps,
            study_hash,
            claim_window,
            report_window,
            status: CaseStatus::Open,
            reader: None,
            report_hash: None,
            deadline: now + claim_window,
            opened_at: now,
        };
        write_case(e, id, &case);
        extend_instance(e);
        CaseOpened {
            case_id: id,
            facility,
            modality,
            jurisdiction,
            urgency,
            price,
            claim_by: case.deadline,
        }
        .publish(e);
        id
    }

    /// The facility withdraws a case nobody has claimed yet and gets the
    /// full price back. Works while paused.
    pub fn cancel_case(e: &Env, case_id: u64) {
        let mut case = existing_case(e, case_id);
        case.facility.require_auth();
        require_status(e, &case, CaseStatus::Open);
        refund_open(e, case_id, &mut case);
        CaseCancelled {
            case_id,
            refund: case.price,
        }
        .publish(e);
    }

    /// The router shortlists readers for an open case. Until `until` only
    /// they can claim it, which gives the best matches first refusal
    /// without letting a case go unread.
    #[only_role(router, "router")]
    pub fn offer(e: &Env, router: Address, case_id: u64, readers: Vec<Address>, until: u64) {
        let case = existing_case(e, case_id);
        require_status(e, &case, CaseStatus::Open);
        let now = e.ledger().timestamp();
        if readers.is_empty() || readers.len() > MAX_OFFER || until <= now || until > case.deadline
        {
            panic_with_error!(e, CasesError::InvalidOffer);
        }
        write_offer(
            e,
            case_id,
            &Offer {
                readers: readers.clone(),
                until,
            },
        );
        CaseOffered {
            case_id,
            readers,
            until,
        }
        .publish(e);
    }

    /// A reader takes the case. They must be eligible for its modality and
    /// jurisdiction right now, and on the shortlist while one is live. The
    /// report clock starts here.
    #[when_not_paused]
    pub fn claim(e: &Env, reader: Address, case_id: u64) {
        reader.require_auth();
        let mut case = existing_case(e, case_id);
        require_status(e, &case, CaseStatus::Open);
        require_not_past(e, case.deadline);
        if reader == case.facility {
            panic_with_error!(e, CasesError::ConflictOfInterest);
        }
        let config = read_config(e);
        if !RegistryClient::new(e, &config.registry).is_eligible(
            &reader,
            &case.modality,
            &case.jurisdiction,
        ) {
            panic_with_error!(e, CasesError::NotEligible);
        }
        let now = e.ledger().timestamp();
        if let Some(offer) = read_offer(e, case_id) {
            if now < offer.until && !offer.readers.contains(&reader) {
                panic_with_error!(e, CasesError::NotOffered);
            }
            remove_offer(e, case_id);
        }

        case.status = CaseStatus::Claimed;
        case.reader = Some(reader.clone());
        case.deadline = now + case.report_window;
        write_case(e, case_id, &case);
        CaseClaimed {
            case_id,
            reader,
            report_by: case.deadline,
        }
        .publish(e);
    }

    /// The reader hands in the signed report (stored off chain, encrypted to
    /// the facility). The facility then has the review window to accept or
    /// dispute.
    pub fn submit_report(e: &Env, case_id: u64, report_hash: BytesN<32>) {
        let mut case = existing_case(e, case_id);
        require_status(e, &case, CaseStatus::Claimed);
        let reader = case_reader(&case);
        reader.require_auth();
        require_not_past(e, case.deadline);

        let review_until = e.ledger().timestamp() + read_config(e).review_window;
        case.status = CaseStatus::Reported;
        case.report_hash = Some(report_hash.clone());
        case.deadline = review_until;
        write_case(e, case_id, &case);
        ReportSubmitted {
            case_id,
            reader,
            report_hash,
            review_until,
        }
        .publish(e);
    }

    /// The facility is happy with the report: pay the reader now.
    pub fn accept(e: &Env, case_id: u64) {
        let case = existing_case(e, case_id);
        case.facility.require_auth();
        require_status(e, &case, CaseStatus::Reported);
        settle_paid(e, case_id, case);
    }

    /// Anyone can pay out a report the facility left unanswered past the
    /// review window. The keeper agent does this so readers never chase
    /// payment.
    pub fn finalize(e: &Env, case_id: u64) {
        let case = existing_case(e, case_id);
        require_status(e, &case, CaseStatus::Reported);
        require_past(e, case.deadline);
        settle_paid(e, case_id, case);
    }

    /// Anyone can refund a case nobody claimed before its claim deadline.
    pub fn expire_open(e: &Env, case_id: u64) {
        let mut case = existing_case(e, case_id);
        require_status(e, &case, CaseStatus::Open);
        require_past(e, case.deadline);
        refund_open(e, case_id, &mut case);
        CaseExpired {
            case_id,
            refund: case.price,
        }
        .publish(e);
    }

    /// Anyone can release a claim whose reader missed the report deadline.
    /// The case goes back to `Open` with a fresh claim window (the facility
    /// can still cancel it) and the lapse counts against the reader.
    pub fn expire_claim(e: &Env, case_id: u64) {
        let mut case = existing_case(e, case_id);
        require_status(e, &case, CaseStatus::Claimed);
        require_past(e, case.deadline);
        let reader = case_reader(&case);

        case.status = CaseStatus::Open;
        case.reader = None;
        case.deadline = e.ledger().timestamp() + case.claim_window;
        write_case(e, case_id, &case);
        record(e, &read_config(e).registry, &reader, Outcome::ClaimExpired);
        ClaimLapsed {
            case_id,
            reader,
            claim_by: case.deadline,
        }
        .publish(e);
    }

    /// The facility challenges a report inside the review window. Funds stay
    /// in escrow until an arbiter rules. `reason_hash` points at the written
    /// reason kept off chain.
    pub fn dispute(e: &Env, case_id: u64, reason_hash: BytesN<32>) {
        let mut case = existing_case(e, case_id);
        case.facility.require_auth();
        require_status(e, &case, CaseStatus::Reported);
        require_not_past(e, case.deadline);
        case.status = CaseStatus::Disputed;
        case.deadline = 0;
        write_case(e, case_id, &case);
        CaseDisputed {
            case_id,
            reason_hash,
        }
        .publish(e);
    }

    /// An independent specialist rules on a dispute. `reader_share_bps` is
    /// how much of the price the reader earned: 10_000 pays them in full,
    /// 0 refunds the facility in full, anything between splits. The fee is
    /// only taken on the reader's part.
    #[only_role(arbiter, "arbiter")]
    pub fn resolve(e: &Env, arbiter: Address, case_id: u64, reader_share_bps: u32) {
        let mut case = existing_case(e, case_id);
        require_status(e, &case, CaseStatus::Disputed);
        let reader = case_reader(&case);
        if arbiter == case.facility || arbiter == reader {
            panic_with_error!(e, CasesError::ConflictOfInterest);
        }
        if reader_share_bps > BPS_DENOMINATOR {
            panic_with_error!(e, CasesError::InvalidShare);
        }

        let config = read_config(e);
        let earned = case.price * reader_share_bps as i128 / BPS_DENOMINATOR as i128;
        let fee = fee_on(earned, case.fee_bps);
        let reader_amount = earned - fee;
        let facility_refund = case.price - earned;
        pay(e, &config.token, &config.treasury, fee);
        pay(e, &config.token, &reader, reader_amount);
        pay(e, &config.token, &case.facility, facility_refund);

        let (status, outcome) = match reader_share_bps {
            0 => (CaseStatus::Refunded, Outcome::DisputeLost),
            BPS_DENOMINATOR => (CaseStatus::Paid, Outcome::DisputeWon),
            _ => (CaseStatus::Split, Outcome::DisputeWon),
        };
        case.status = status;
        write_case(e, case_id, &case);
        record(e, &config.registry, &reader, outcome);
        DisputeResolved {
            case_id,
            arbiter,
            reader_share_bps,
            reader_amount,
            facility_refund,
            fee,
        }
        .publish(e);
    }

    pub fn get_offer(e: &Env, case_id: u64) -> Option<Offer> {
        read_offer(e, case_id)
    }

    pub fn get_case(e: &Env, case_id: u64) -> Option<Case> {
        read_case(e, case_id)
    }

    pub fn case_count(e: &Env) -> u64 {
        case_count(e)
    }

    /// Crate version of the deployed code, for the indexer and the UI.
    pub fn version(e: &Env) -> String {
        String::from_str(e, env!("CARGO_PKG_VERSION"))
    }
}

#[contractimpl(contracttrait)]
impl AccessControl for Cases {}

#[contractimpl]
impl Pausable for Cases {
    fn paused(e: &Env) -> bool {
        pausable::paused(e)
    }

    fn pause(e: &Env, caller: Address) {
        require_admin(e, &caller);
        pausable::pause(e);
    }

    fn unpause(e: &Env, caller: Address) {
        require_admin(e, &caller);
        pausable::unpause(e);
    }
}

#[contractimpl]
impl Upgradeable for Cases {
    fn upgrade(e: &Env, new_wasm_hash: BytesN<32>, operator: Address) {
        require_admin(e, &operator);
        upgradeable::upgrade(e, &new_wasm_hash);
    }
}
