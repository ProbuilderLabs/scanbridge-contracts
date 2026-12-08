//! Case lifecycle and USDC escrow.
//!
//! Milestone 0 ships configuration, admin, pause and upgrade plumbing. The
//! case state machine arrives in milestone 1 (see PLAN section 6.3).
#![no_std]

mod admin;
mod contract;
mod storage;

pub use contract::{Cases, CasesClient};
pub use storage::Config;

#[cfg(test)]
mod test;
