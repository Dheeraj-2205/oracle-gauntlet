//! Demo guard that passes the five attacks. It is not audited.
#![no_std]
use soroban_sdk::{contract, contractclient, contractimpl, contracttype, Address, Env, Symbol};

#[contracttype]
#[derive(Clone, Debug)]
pub enum Asset {
    Stellar(Address),
    Other(Symbol),
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct PriceData {
    pub price: i128,
    pub timestamp: u64,
}

/// The one oracle function this guard needs.
#[contractclient(name = "OracleClient")]
pub trait Oracle {
    fn lastprice(env: Env, asset: Asset) -> Option<PriceData>;
}

/// Oldest price, in seconds, that is accepted.
pub const MAX_AGE: u64 = 300;

#[contract]
pub struct SafeGuard;

#[contractimpl]
impl SafeGuard {
    pub fn price(env: Env, oracle: Address, asset: Asset) -> Option<i128> {
        let data = OracleClient::new(&env, &oracle).lastprice(&asset)?;
        let now = env.ledger().timestamp();
        let fresh = data.timestamp <= now && now - data.timestamp <= MAX_AGE;
        (fresh && data.price > 0).then_some(data.price)
    }
}
