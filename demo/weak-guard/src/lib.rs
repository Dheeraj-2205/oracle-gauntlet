//! Demo guard with bugs on purpose. Never use this with real money.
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

#[contract]
pub struct WeakGuard;

#[contractimpl]
impl WeakGuard {
    // Bug: trusts any price that exists.
    pub fn price(env: Env, oracle: Address, asset: Asset) -> Option<i128> {
        let data = OracleClient::new(&env, &oracle).lastprice(&asset)?;
        Some(data.price)
    }
}
