//! Two guards that read three oracles: a naive one and a careful one.
use oracle_gauntlet::attack::Verdict;
use oracle_gauntlet::mock_sep40::{Asset, MockSep40Client};
use oracle_gauntlet::multi::{run_all, MultiAttack, MultiTarget};
use soroban_sdk::{contract, contractimpl, Address, Env, Vec};

const MAX_AGE: u64 = 300;

fn fresh_prices(env: &Env, oracles: &Vec<Address>, asset: &Asset) -> Vec<i128> {
    let mut prices = Vec::new(env);
    for oracle in oracles {
        if let Some(data) = MockSep40Client::new(env, &oracle).lastprice(asset) {
            let now = env.ledger().timestamp();
            if data.price > 0 && data.timestamp <= now && now - data.timestamp <= MAX_AGE {
                prices.push_back(data.price);
            }
        }
    }
    prices
}

#[contract]
struct AverageGuard;

#[contractimpl]
impl AverageGuard {
    // Checks every price on its own, then averages whatever is left.
    pub fn price(env: Env, oracles: Vec<Address>, asset: Asset) -> Option<i128> {
        let prices = fresh_prices(&env, &oracles, &asset);
        let count = prices.len() as i128;
        (count > 0).then(|| prices.iter().sum::<i128>() / count)
    }
}

#[contract]
struct QuorumGuard;

#[contractimpl]
impl QuorumGuard {
    // Needs two fresh prices, and every one must be within 5% of the middle.
    pub fn price(env: Env, oracles: Vec<Address>, asset: Asset) -> Option<i128> {
        let prices = fresh_prices(&env, &oracles, &asset);
        let count = prices.len();
        if count < 2 {
            return None;
        }
        let mut sorted = Vec::new(&env);
        for p in &prices {
            let at = sorted.binary_search(p).unwrap_or_else(|i| i);
            sorted.insert(at, p);
        }
        let middle = if count % 2 == 1 {
            sorted.get_unchecked(count / 2)
        } else {
            (sorted.get_unchecked(count / 2 - 1) + sorted.get_unchecked(count / 2)) / 2
        };
        let agree = sorted.iter().all(|p| (p - middle).abs() <= middle / 20);
        agree.then_some(middle)
    }
}

struct Average(AverageGuardClient<'static>, Vec<Address>, Asset);
struct Quorum(QuorumGuardClient<'static>, Vec<Address>, Asset);

impl MultiTarget for Average {
    fn setup(env: &Env, oracles: &[Address; 3], asset: &Asset) -> Self {
        let client = AverageGuardClient::new(env, &env.register(AverageGuard, ()));
        Average(client, Vec::from_array(env, oracles.clone()), asset.clone())
    }
    fn price(&self) -> Option<i128> {
        self.0.price(&self.1, &self.2)
    }
}

impl MultiTarget for Quorum {
    fn setup(env: &Env, oracles: &[Address; 3], asset: &Asset) -> Self {
        let client = QuorumGuardClient::new(env, &env.register(QuorumGuard, ()));
        Quorum(client, Vec::from_array(env, oracles.clone()), asset.clone())
    }
    fn price(&self) -> Option<i128> {
        self.0.price(&self.1, &self.2)
    }
}

fn report<T: MultiTarget>(name: &str) -> [(MultiAttack, Verdict); 4] {
    let results = run_all::<T>(MAX_AGE);
    println!("\n{name}");
    for (attack, verdict) in results {
        println!("  {:<14}{verdict:?}", format!("{attack:?}"));
    }
    results
}

#[test]
fn average_guard_is_caught() {
    for (attack, verdict) in report::<Average>("AverageGuard") {
        assert_eq!(verdict, Verdict::Vulnerable, "{attack:?}");
    }
}

#[test]
fn quorum_guard_passes() {
    for (attack, verdict) in report::<Quorum>("QuorumGuard") {
        assert_eq!(verdict, Verdict::Passed, "{attack:?}");
    }
}
