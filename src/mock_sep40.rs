//! Fake SEP-40 oracle. The test decides exactly what it reports.
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol};

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub enum Asset {
    Stellar(Address),
    Other(Symbol),
}

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct PriceData {
    pub price: i128,
    pub timestamp: u64,
}

#[contracttype]
enum Key {
    Decimals,
    Price(Asset),
}

#[contract]
pub struct MockSep40;

#[contractimpl]
impl MockSep40 {
    pub fn __constructor(env: Env, decimals: u32) {
        env.storage().instance().set(&Key::Decimals, &decimals);
    }

    /// Report this price with this timestamp. Both may be nonsense on purpose.
    pub fn set_price(env: Env, asset: Asset, price: i128, timestamp: u64) {
        let data = PriceData { price, timestamp };
        env.storage().instance().set(&Key::Price(asset), &data);
    }

    /// Simulate a feed that has no price at all.
    pub fn remove_price(env: Env, asset: Asset) {
        env.storage().instance().remove(&Key::Price(asset));
    }

    pub fn set_decimals(env: Env, decimals: u32) {
        env.storage().instance().set(&Key::Decimals, &decimals);
    }

    pub fn decimals(env: Env) -> u32 {
        env.storage().instance().get(&Key::Decimals).unwrap()
    }

    pub fn lastprice(env: Env, asset: Asset) -> Option<PriceData> {
        env.storage().instance().get(&Key::Price(asset))
    }
}
