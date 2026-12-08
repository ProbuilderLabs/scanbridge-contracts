//! Registry of verified specialists (readers), facilities and reputation.
#![no_std]

mod admin;
mod contract;
mod events;
mod storage;

pub use admin::RegistryError;
pub use contract::{Registry, RegistryClient};
pub use storage::{Facility, Reader, ReaderStats, Status};

#[cfg(test)]
mod test;
