//! A weak guard and a safe guard, to prove the attack tells them apart.
use oracle_gauntlet::attack::{stale_price, Target, Verdict};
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
        let age = env.ledger().timestamp().saturating_sub(data.timestamp);
        (age <= MAX_AGE).then_some(data.price)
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

#[test]
fn weak_guard_is_caught() {
    assert_eq!(stale_price::<Weak>(MAX_AGE), Verdict::Vulnerable);
}

#[test]
fn safe_guard_passes() {
    assert_eq!(stale_price::<Safe>(MAX_AGE), Verdict::Passed);
}
