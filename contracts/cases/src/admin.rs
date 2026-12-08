use soroban_sdk::{contracterror, panic_with_error, Address, Env};
use stellar_access::access_control::get_admin;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum CasesError {
    Unauthorized = 1,
    InvalidFee = 2,
    InvalidPrice = 3,
    InvalidWindow = 4,
    NotFacility = 5,
    InvalidModality = 6,
    CaseNotFound = 7,
    WrongStatus = 8,
    DeadlinePassed = 9,
    NotEligible = 10,
    NotOffered = 11,
    ConflictOfInterest = 12,
    InvalidOffer = 13,
    DeadlineNotReached = 14,
    InvalidShare = 15,
}

/// Requires `caller` to be the access control admin and to have signed.
pub fn require_admin(e: &Env, caller: &Address) {
    caller.require_auth();
    match get_admin(e) {
        Some(admin) if admin == *caller => {}
        _ => panic_with_error!(e, CasesError::Unauthorized),
    }
}
