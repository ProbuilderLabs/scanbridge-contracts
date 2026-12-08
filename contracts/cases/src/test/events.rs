//! The backend indexer decodes these events, so their names, topics and
//! payloads are part of the public interface.

use scanbridge_shared::{modality, Urgency};
use soroban_sdk::{
    symbol_short,
    testutils::{Events, Ledger},
    vec, Event, Symbol, TryFromVal, Val,
};

use super::{hash, world, World, PRICE, USDC};
use crate::{
    events::{
        CaseCancelled, CaseClaimed, CaseDisputed, CaseExpired, CaseOffered, CaseOpened, CasePaid,
        ClaimLapsed, DisputeResolved, ReportSubmitted,
    },
    storage::DAY,
};

fn emitted(w: &World) -> soroban_sdk::testutils::ContractEvents {
    w.e.events().all().filter_by_contract(&w.client.address)
}

fn last_is(w: &World, event: &impl Event) {
    let all = emitted(w);
    let last = all.events().last().expect("an event was emitted").clone();
    assert_eq!(last, event.to_xdr(&w.e, &w.client.address));
}

#[test]
fn topics_lead_with_event_name_then_case_id() {
    let w = world();
    let id = w.open();
    let topics: soroban_sdk::Vec<Val> = CaseOpened {
        case_id: id,
        facility: w.facility.clone(),
        modality: modality::XRAY,
        jurisdiction: symbol_short!("NG"),
        urgency: Urgency::Routine,
        price: PRICE,
        claim_by: DAY,
    }
    .topics(&w.e);
    let name = Symbol::try_from_val(&w.e, &topics.get(0).unwrap()).unwrap();
    assert_eq!(name, Symbol::new(&w.e, "case_opened"));
    assert_eq!(
        u64::try_from_val(&w.e, &topics.get(1).unwrap()).unwrap(),
        id
    );
}

#[test]
fn opening_and_cancelling() {
    let w = world();
    let id = w.open();
    last_is(
        &w,
        &CaseOpened {
            case_id: id,
            facility: w.facility.clone(),
            modality: modality::XRAY,
            jurisdiction: symbol_short!("NG"),
            urgency: Urgency::Routine,
            price: PRICE,
            claim_by: DAY,
        },
    );
    w.client.cancel_case(&id);
    last_is(
        &w,
        &CaseCancelled {
            case_id: id,
            refund: PRICE,
        },
    );
}

#[test]
fn offering_claiming_and_reporting() {
    let w = world();
    let id = w.open();
    let reader = w.new_reader();
    let router = w.router();
    let readers = vec![&w.e, reader.clone()];
    w.client.offer(&router, &id, &readers, &3_600);
    last_is(
        &w,
        &CaseOffered {
            case_id: id,
            readers,
            until: 3_600,
        },
    );

    w.e.ledger().set_timestamp(10);
    w.client.claim(&reader, &id);
    last_is(
        &w,
        &CaseClaimed {
            case_id: id,
            reader: reader.clone(),
            report_by: 10 + DAY,
        },
    );

    w.client.submit_report(&id, &hash(&w.e, 8));
    last_is(
        &w,
        &ReportSubmitted {
            case_id: id,
            reader: reader.clone(),
            report_hash: hash(&w.e, 8),
            review_until: 10 + 2 * DAY,
        },
    );

    w.client.accept(&id);
    last_is(
        &w,
        &CasePaid {
            case_id: id,
            reader,
            reader_amount: 45 * USDC,
            fee: 5 * USDC,
        },
    );
}

#[test]
fn expiring() {
    let w = world();
    let open = w.open();
    let (claimed, reader) = w.claimed();
    w.e.ledger().set_timestamp(DAY + 1);

    w.client.expire_open(&open);
    last_is(
        &w,
        &CaseExpired {
            case_id: open,
            refund: PRICE,
        },
    );

    w.client.expire_claim(&claimed);
    last_is(
        &w,
        &ClaimLapsed {
            case_id: claimed,
            reader,
            claim_by: 2 * DAY + 1,
        },
    );
}

#[test]
fn disputing_and_resolving() {
    let w = world();
    let (id, _) = w.reported();
    w.client.dispute(&id, &hash(&w.e, 6));
    last_is(
        &w,
        &CaseDisputed {
            case_id: id,
            reason_hash: hash(&w.e, 6),
        },
    );

    let arbiter = w.arbiter();
    w.client.resolve(&arbiter, &id, &5_000);
    last_is(
        &w,
        &DisputeResolved {
            case_id: id,
            arbiter,
            reader_share_bps: 5_000,
            reader_amount: 225 * USDC / 10,
            facility_refund: 25 * USDC,
            fee: 25 * USDC / 10,
        },
    );
}

#[test]
fn failed_calls_emit_nothing() {
    let w = world();
    let id = w.open();
    let _ = w.client.try_expire_open(&id);
    assert_eq!(emitted(&w).events().len(), 0);
}
