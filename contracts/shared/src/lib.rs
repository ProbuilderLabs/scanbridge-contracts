//! Types and constants shared by the ScanBridge contracts.
//!
//! Off-chain code (backend, frontend) mirrors these values, so any change here
//! is a breaking change for the published bindings.
#![no_std]

use soroban_sdk::{contracttype, symbol_short, Symbol};

/// Modalities a specialist can be verified for. Stored as bit flags so one
/// specialist can hold several.
pub mod modality {
    pub const XRAY: u32 = 1 << 0;
    pub const ECG: u32 = 1 << 1;
    pub const ULTRASOUND: u32 = 1 << 2;
    pub const ECHO: u32 = 1 << 3;
    pub const CT: u32 = 1 << 4;
    pub const MRI: u32 = 1 << 5;
    pub const MAMMOGRAM: u32 = 1 << 6;
    pub const EEG: u32 = 1 << 7;

    pub const ALL: u32 = XRAY | ECG | ULTRASOUND | ECHO | CT | MRI | MAMMOGRAM | EEG;

    /// A single known modality, as used on a case.
    pub fn is_single(flag: u32) -> bool {
        flag != 0 && flag & !ALL == 0 && flag.is_power_of_two()
    }

    /// A non empty set of known modalities, as held by a specialist.
    pub fn is_valid_set(flags: u32) -> bool {
        flags != 0 && flags & !ALL == 0
    }
}

/// Roles managed with OpenZeppelin access control.
pub mod role {
    use super::*;

    pub const VERIFIER: Symbol = symbol_short!("verifier");
    pub const ROUTER: Symbol = symbol_short!("router");
    pub const ARBITER: Symbol = symbol_short!("arbiter");
    /// Granted on the registry to the cases contract so it can record outcomes.
    pub const CASES: Symbol = symbol_short!("cases");
}

/// Basis points denominator (100% = 10_000).
pub const BPS_DENOMINATOR: u32 = 10_000;

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Urgency {
    Routine,
    Urgent,
    Stat,
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CaseStatus {
    Open,
    Claimed,
    Reported,
    Disputed,
    Paid,
    Refunded,
    Split,
}

/// What happened to a reader on a case, reported by the cases contract to
/// the registry so reputation lives in one place.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    /// Report accepted, or the review window passed without a dispute.
    Completed,
    /// Claimed the case but did not report before the deadline.
    ClaimExpired,
    /// Lost a dispute (full refund to the facility).
    DisputeLost,
    /// Won a dispute or got a split.
    DisputeWon,
}

impl CaseStatus {
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Paid | Self::Refunded | Self::Split)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn single_modality_checks() {
        assert!(modality::is_single(modality::XRAY));
        assert!(modality::is_single(modality::EEG));
        assert!(!modality::is_single(0));
        assert!(!modality::is_single(modality::XRAY | modality::ECG));
        assert!(!modality::is_single(1 << 20));
    }

    #[test]
    fn modality_set_checks() {
        assert!(modality::is_valid_set(modality::XRAY | modality::ECG));
        assert!(modality::is_valid_set(modality::ALL));
        assert!(!modality::is_valid_set(0));
        assert!(!modality::is_valid_set(modality::XRAY | (1 << 20)));
    }

    #[test]
    fn terminal_statuses() {
        assert!(CaseStatus::Paid.is_terminal());
        assert!(CaseStatus::Refunded.is_terminal());
        assert!(CaseStatus::Split.is_terminal());
        assert!(!CaseStatus::Open.is_terminal());
        assert!(!CaseStatus::Disputed.is_terminal());
    }
}
