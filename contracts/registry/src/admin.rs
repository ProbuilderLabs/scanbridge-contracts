use scanbridge_shared::role;
use soroban_sdk::{contracterror, panic_with_error, Address, Env};
use stellar_access::access_control::{get_admin, has_role};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum RegistryError {
    Unauthorized = 1,
    AlreadyRegistered = 2,
    NotRegistered = 3,
    InvalidModalities = 4,
    InvalidJurisdictions = 5,
    LicenseExpired = 6,
}

/// Requires `caller` to be the access control admin and to have signed.
pub fn require_admin(e: &Env, caller: &Address) {
    caller.require_auth();
    match get_admin(e) {
        Some(admin) if admin == *caller => {}
        _ => panic_with_error!(e, RegistryError::Unauthorized),
    }
}

/// Requires `caller` to be the admin or hold the verifier role, and to have signed.
pub fn require_verifier_or_admin(e: &Env, caller: &Address) {
    caller.require_auth();
    let is_admin = get_admin(e).is_some_and(|admin| admin == *caller);
    if !is_admin && has_role(e, caller, &role::VERIFIER).is_none() {
        panic_with_error!(e, RegistryError::Unauthorized);
    }
}
