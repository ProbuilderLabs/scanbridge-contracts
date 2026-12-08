use soroban_sdk::{contracterror, panic_with_error, Address, Env};
use stellar_access::access_control::get_admin;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum RegistryError {
    Unauthorized = 1,
    AlreadyRegistered = 2,
    NotRegistered = 3,
}

/// Requires `caller` to be the access control admin and to have signed.
pub fn require_admin(e: &Env, caller: &Address) {
    caller.require_auth();
    match get_admin(e) {
        Some(admin) if admin == *caller => {}
        _ => panic_with_error!(e, RegistryError::Unauthorized),
    }
}
