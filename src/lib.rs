//! Attack kit for Soroban price guards.
#![no_std]

pub mod attack;
pub mod mock_sep40;
pub mod multi;

#[cfg(test)]
mod test;
