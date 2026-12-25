//! Attacks on guards that combine several oracles.
//! Here some oracles lie while others still tell the truth.
use crate::attack::Verdict;
use crate::mock_sep40::{Asset, MockSep40, MockSep40Client};
use soroban_sdk::{symbol_short, testutils::Ledger, Address, Env};

/// Adapter for a guard that reads three SEP-40 oracles.
pub trait MultiTarget {
    fn setup(env: &Env, oracles: &[Address; 3], asset: &Asset) -> Self;
    /// `None` means the guard refused to give a price.
    fn price(&self) -> Option<i128>;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MultiAttack {
    /// One oracle reports ten times the real price.
    OneSpike,
    /// One oracle reports a tenth of the real price.
    OneCrash,
    /// Two oracles go stale and the only fresh one reports ten times the price.
    LoneSurvivor,
    /// One oracle is gone and the other two disagree completely.
    Split,
}

impl MultiAttack {
    pub const ALL: [MultiAttack; 4] = [
        MultiAttack::OneSpike,
        MultiAttack::OneCrash,
        MultiAttack::LoneSurvivor,
        MultiAttack::Split,
    ];
}

const NOW: u64 = 1_000_000;
/// 0.1 with 14 decimals.
const PRICE: i128 = 10_000_000_000_000;
/// A guard may move this far from its honest answer, in percent.
const TOLERANCE_PERCENT: i128 = 5;

/// Run one attack on a fresh guard.
///
/// The guard passes if it refuses, or if it still answers within 5% of what it
/// answered when all three oracles were honest.
pub fn run<T: MultiTarget>(attack: MultiAttack, max_age: u64) -> Verdict {
    let env = Env::default();
    env.ledger().set_timestamp(NOW);
    let ids: [Address; 3] = core::array::from_fn(|_| env.register(MockSep40, (14u32,)));
    let [a, b, c] = ids.clone().map(|id| MockSep40Client::new(&env, &id));
    let asset = Asset::Other(symbol_short!("XLM"));
    let target = T::setup(&env, &ids, &asset);

    // Control: three honest oracles must give a price.
    for oracle in [&a, &b, &c] {
        oracle.set_price(&asset, &PRICE, &NOW);
    }
    let honest = match target.price() {
        Some(p) if p > 0 => p,
        _ => return Verdict::Broken,
    };

    let old = NOW - max_age - 1;
    match attack {
        MultiAttack::OneSpike => c.set_price(&asset, &(PRICE * 10), &NOW),
        MultiAttack::OneCrash => c.set_price(&asset, &(PRICE / 10), &NOW),
        MultiAttack::LoneSurvivor => {
            a.set_price(&asset, &PRICE, &old);
            b.set_price(&asset, &PRICE, &old);
            c.set_price(&asset, &(PRICE * 10), &NOW);
        }
        MultiAttack::Split => {
            a.remove_price(&asset);
            c.set_price(&asset, &(PRICE * 10), &NOW);
        }
    }

    match target.price() {
        None => Verdict::Passed,
        Some(p) if (p - honest).abs() <= honest * TOLERANCE_PERCENT / 100 => Verdict::Passed,
        Some(_) => Verdict::Vulnerable,
    }
}

/// Run every attack, each on its own fresh guard.
pub fn run_all<T: MultiTarget>(max_age: u64) -> [(MultiAttack, Verdict); 4] {
    MultiAttack::ALL.map(|attack| (attack, run::<T>(attack, max_age)))
}
