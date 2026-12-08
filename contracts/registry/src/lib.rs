//! Registry of verified specialists, facilities and reputation.
//!
//! Milestone 0 ships the admin, pause and upgrade plumbing. Specialist and
//! facility records arrive in milestone 1 (see PLAN section 6.2).
#![no_std]

mod admin;
mod contract;

pub use contract::{Registry, RegistryClient};

#[cfg(test)]
mod test;
