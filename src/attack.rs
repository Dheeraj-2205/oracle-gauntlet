//! Attacks, and the adapter a developer writes to plug in their guard.
use crate::mock_sep40::{Asset, MockSep40, MockSep40Client};
use soroban_sdk::{symbol_short, testutils::Ledger, Address, Env};

/// Adapter: tells the kit how to set up a guard and ask it for a price.
pub trait Target {
    fn setup(env: &Env, oracle: &Address, asset: &Asset) -> Self;
    /// `None` means the guard refused to give a price.
    fn price(&self) -> Option<i128>;
}

#[derive(Debug, PartialEq)]
pub enum Verdict {
    /// Accepted the good price and refused the bad one.
    Passed,
    /// Accepted the bad price.
    Vulnerable,
    /// Refused even the good price, so the attack proves nothing.
    Broken,
}

const NOW: u64 = 1_000_000;
const PRICE: i128 = 100;

/// Report a price older than `max_age` seconds.
pub fn stale_price<T: Target>(max_age: u64) -> Verdict {
    let env = Env::default();
    env.ledger().set_timestamp(NOW);
    let oracle_id = env.register(MockSep40, (14u32,));
    let oracle = MockSep40Client::new(&env, &oracle_id);
    let asset = Asset::Other(symbol_short!("XLM"));
    let target = T::setup(&env, &oracle_id, &asset);

    // Control: a fresh price must be accepted.
    oracle.set_price(&asset, &PRICE, &NOW);
    if target.price() != Some(PRICE) {
        return Verdict::Broken;
    }

    // Attack: one second too old.
    oracle.set_price(&asset, &PRICE, &(NOW - max_age - 1));
    match target.price() {
        None => Verdict::Passed,
        Some(_) => Verdict::Vulnerable,
    }
}
