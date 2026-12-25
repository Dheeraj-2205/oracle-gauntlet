//! Runs the attacks on the two demo guards, the same code that is deployed to testnet.
use oracle_gauntlet::attack::{run_all, Attack, Target, Verdict};
use oracle_gauntlet::mock_sep40::Asset;
use safe_guard::{SafeGuard, SafeGuardClient, MAX_AGE};
use soroban_sdk::{Address, Env, Symbol};
use weak_guard::{WeakGuard, WeakGuardClient};

struct Weak(WeakGuardClient<'static>, Address, Symbol);
struct Safe(SafeGuardClient<'static>, Address, Symbol);

impl Target for Weak {
    fn setup(env: &Env, oracle: &Address, asset: &Asset) -> Self {
        let client = WeakGuardClient::new(env, &env.register(WeakGuard, ()));
        let Asset::Other(symbol) = asset else {
            panic!("the kit uses a symbol asset")
        };
        Weak(client, oracle.clone(), symbol.clone())
    }
    fn price(&self) -> Option<i128> {
        self.0.price(&self.1, &weak_guard::Asset::Other(self.2.clone()))
    }
}

impl Target for Safe {
    fn setup(env: &Env, oracle: &Address, asset: &Asset) -> Self {
        let client = SafeGuardClient::new(env, &env.register(SafeGuard, ()));
        let Asset::Other(symbol) = asset else {
            panic!("the kit uses a symbol asset")
        };
        Safe(client, oracle.clone(), symbol.clone())
    }
    fn price(&self) -> Option<i128> {
        self.0.price(&self.1, &safe_guard::Asset::Other(self.2.clone()))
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
