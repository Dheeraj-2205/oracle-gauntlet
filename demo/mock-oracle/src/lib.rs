//! The kit's mock oracle, built as a deployable contract.
//! Anyone can set its prices. It is for demos only.
#![no_std]

#[path = "../../../src/mock_sep40.rs"]
mod mock_sep40;
pub use mock_sep40::*;
