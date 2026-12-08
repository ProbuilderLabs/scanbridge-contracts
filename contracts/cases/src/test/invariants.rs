//! Random sequences of lifecycle calls, checking after every step that no
//! money is created, lost or left behind.

extern crate std;

use proptest::prelude::*;
use scanbridge_shared::CaseStatus;
use soroban_sdk::{testutils::Ledger, Address};
use std::{vec, vec::Vec};

use super::{hash, world, World, PRICE};

#[derive(Clone, Debug)]
enum Step {
    Open,
    Claim { case: u64, reader: usize },
    Report { case: u64 },
    Accept { case: u64 },
    Finalize { case: u64 },
    Dispute { case: u64 },
    Resolve { case: u64, share: u32 },
    Cancel { case: u64 },
    ExpireOpen { case: u64 },
    ExpireClaim { case: u64 },
    Wait { hours: u64 },
}

fn step() -> impl Strategy<Value = Step> {
    // Few case ids so the same cases get pushed through every stage.
    let case = 1..4u64;
    prop_oneof![
        2 => Just(Step::Open),
        3 => (case.clone(), 0..3usize).prop_map(|(case, reader)| Step::Claim { case, reader }),
        3 => case.clone().prop_map(|case| Step::Report { case }),
        1 => case.clone().prop_map(|case| Step::Accept { case }),
        1 => case.clone().prop_map(|case| Step::Finalize { case }),
        2 => case.clone().prop_map(|case| Step::Dispute { case }),
        2 => (case.clone(), 0..=10_000u32).prop_map(|(case, share)| Step::Resolve { case, share }),
        1 => case.clone().prop_map(|case| Step::Cancel { case }),
        1 => case.clone().prop_map(|case| Step::ExpireOpen { case }),
        1 => case.prop_map(|case| Step::ExpireClaim { case }),
        1 => (1..72u64).prop_map(|hours| Step::Wait { hours }),
    ]
}

fn apply(w: &World, readers: &[Address], arbiter: &Address, step: &Step) {
    // Calls that break a rule fail and roll back; that is expected here.
    let c = &w.client;
    match *step {
        Step::Open => {
            let _ = w.open();
        }
        Step::Claim { case, reader } => {
            let _ = c.try_claim(&readers[reader], &case);
        }
        Step::Report { case } => {
            let _ = c.try_submit_report(&case, &hash(&w.e, 8));
        }
        Step::Accept { case } => {
            let _ = c.try_accept(&case);
        }
        Step::Finalize { case } => {
            let _ = c.try_finalize(&case);
        }
        Step::Dispute { case } => {
            let _ = c.try_dispute(&case, &hash(&w.e, 6));
        }
        Step::Resolve { case, share } => {
            let _ = c.try_resolve(arbiter, &case, &share);
        }
        Step::Cancel { case } => {
            let _ = c.try_cancel_case(&case);
        }
        Step::ExpireOpen { case } => {
            let _ = c.try_expire_open(&case);
        }
        Step::ExpireClaim { case } => {
            let _ = c.try_expire_claim(&case);
        }
        Step::Wait { hours } => {
            let now = w.e.ledger().timestamp();
            w.e.ledger().set_timestamp(now + hours * 3_600);
        }
    }
}

fn check(w: &World, readers: &[Address], total: i128) {
    let mut locked = 0;
    for id in 1..=w.client.case_count() {
        let case = w.client.get_case(&id).unwrap();
        if !case.status.is_terminal() {
            locked += case.price;
        }
        if case.status == CaseStatus::Open {
            assert!(case.reader.is_none());
        } else {
            assert!(case.reader.is_some() || case.status == CaseStatus::Refunded);
        }
    }
    assert_eq!(w.escrow(), locked, "escrow must equal unsettled cases");

    let held: i128 = readers.iter().map(|r| w.balance(r)).sum::<i128>()
        + w.balance(&w.facility)
        + w.balance(&w.treasury)
        + w.escrow();
    assert_eq!(held, total, "tokens must be conserved");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn escrow_always_matches_unsettled_cases(steps in proptest::collection::vec(step(), 1..60)) {
        let w = world();
        let readers: Vec<Address> = (0..3).map(|_| w.new_reader()).collect();
        let arbiter = w.arbiter();
        let total = w.balance(&w.facility);
        assert!(total >= 40 * PRICE);

        for s in &steps {
            apply(&w, &readers, &arbiter, s);
            check(&w, &readers, total);
        }
    }
}
