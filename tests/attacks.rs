//! A weak guard and a safe guard, to prove the attacks tell them apart.
use oracle_gauntlet::attack::{run_all, Attack, Target, Verdict};
use oracle_gauntlet::mock_sep40::{Asset, MockSep40Client};
use soroban_sdk::{contract, contractimpl, Address, Env};

const MAX_AGE: u64 = 300;

#[contract]
struct WeakGuard;

#[contractimpl]
impl WeakGuard {
    // Bug: never looks at the timestamp.
    pub fn price(env: Env, oracle: Address, asset: Asset) -> Option<i128> {
        let data = MockSep40Client::new(&env, &oracle).lastprice(&asset)?;
        Some(data.price)
    }
}

#[contract]
struct SafeGuard;

#[contractimpl]
impl SafeGuard {
    pub fn price(env: Env, oracle: Address, asset: Asset) -> Option<i128> {
        let data = MockSep40Client::new(&env, &oracle).lastprice(&asset)?;
        let now = env.ledger().timestamp();
        let fresh = data.timestamp <= now && now - data.timestamp <= MAX_AGE;
        (fresh && data.price > 0).then_some(data.price)
    }
}

struct Weak(WeakGuardClient<'static>, Address, Asset);
struct Safe(SafeGuardClient<'static>, Address, Asset);

impl Target for Weak {
    fn setup(env: &Env, oracle: &Address, asset: &Asset) -> Self {
        let client = WeakGuardClient::new(env, &env.register(WeakGuard, ()));
        Weak(client, oracle.clone(), asset.clone())
    }
    fn price(&self) -> Option<i128> {
        self.0.price(&self.1, &self.2)
    }
}

impl Target for Safe {
    fn setup(env: &Env, oracle: &Address, asset: &Asset) -> Self {
        let client = SafeGuardClient::new(env, &env.register(SafeGuard, ()));
        Safe(client, oracle.clone(), asset.clone())
    }
    fn price(&self) -> Option<i128> {
        self.0.price(&self.1, &self.2)
    }
}

fn report<T: Target>(name: &str) -> [(Attack, Verdict); 5] {
    let results = run_all::<T>(MAX_AGE);
    println!("\n{name}");
    for (attack, verdict) in results {
        println!("  {:<10}{verdict:?}", format!("{attack:?}"));
    }
    results
}

#[test]
fn weak_guard_is_caught() {
    use Verdict::{Passed, Vulnerable};
    let verdicts = report::<Weak>("WeakGuard").map(|(_, v)| v);
    // Stale, Future, Missing, Zero, Negative
    assert_eq!(
        verdicts,
        [Vulnerable, Vulnerable, Passed, Vulnerable, Vulnerable]
    );
}

#[test]
fn safe_guard_passes() {
    for (attack, verdict) in report::<Safe>("SafeGuard") {
        assert_eq!(verdict, Verdict::Passed, "{attack:?}");
    }
}
