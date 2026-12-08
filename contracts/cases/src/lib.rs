//! Case lifecycle and USDC escrow.
#![no_std]

mod admin;
mod contract;
mod events;
mod registry;
mod storage;

pub use admin::CasesError;
pub use contract::{Cases, CasesClient};
pub use storage::{Case, Config, Offer};

#[cfg(test)]
mod test;
