//! Case lifecycle and USDC escrow.
#![no_std]

mod admin;
mod contract;
mod storage;

pub use admin::CasesError;
pub use contract::{Cases, CasesClient};
pub use storage::Config;

#[cfg(test)]
mod test;
