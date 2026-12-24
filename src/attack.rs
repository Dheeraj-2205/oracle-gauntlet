//! Attacks, and the adapter a developer writes to plug in their guard.
use crate::mock_sep40::{Asset, MockSep40, MockSep40Client};
use soroban_sdk::{symbol_short, testutils::Ledger, Address, Env};

/// Adapter: tells the kit how to set up a guard and ask it for a price.
pub trait Target {
    fn setup(env: &Env, oracle: &Address, asset: &Asset) -> Self;
    /// `None` means the guard refused to give a price.
    fn price(&self) -> Option<i128>;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    /// Accepted the good price and refused the bad one.
    Passed,
    /// Accepted the bad price.
    Vulnerable,
    /// Refused even the good price, so the attack proves nothing.
    Broken,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Attack {
    /// A price one second older than the guard allows.
    Stale,
    /// A price stamped one hour in the future.
    Future,
    /// The feed has no price at all.
    Missing,
    /// A price of zero.
    Zero,
    /// A price below zero.
    Negative,
}

impl Attack {
    pub const ALL: [Attack; 5] = [
        Attack::Stale,
        Attack::Future,
        Attack::Missing,
        Attack::Zero,
        Attack::Negative,
    ];
}

const NOW: u64 = 1_000_000;
const PRICE: i128 = 100;

/// Run one attack on a fresh guard. `max_age` is the oldest price, in
/// seconds, that the guard is meant to accept.
pub fn run<T: Target>(attack: Attack, max_age: u64) -> Verdict {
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

    match attack {
        Attack::Stale => oracle.set_price(&asset, &PRICE, &(NOW - max_age - 1)),
        Attack::Future => oracle.set_price(&asset, &PRICE, &(NOW + 3600)),
        Attack::Missing => oracle.remove_price(&asset),
        Attack::Zero => oracle.set_price(&asset, &0, &NOW),
        Attack::Negative => oracle.set_price(&asset, &-PRICE, &NOW),
    }

    match target.price() {
        None => Verdict::Passed,
        Some(_) => Verdict::Vulnerable,
    }
}

/// Run every attack, each on its own fresh guard.
pub fn run_all<T: Target>(max_age: u64) -> [(Attack, Verdict); 5] {
    Attack::ALL.map(|attack| (attack, run::<T>(attack, max_age)))
}
