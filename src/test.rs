use crate::mock_sep40::{Asset, MockSep40, MockSep40Client, PriceData};
use soroban_sdk::{symbol_short, Env};

#[test]
fn reports_exactly_what_was_set() {
    let env = Env::default();
    let oracle = MockSep40Client::new(&env, &env.register(MockSep40, (14u32,)));
    let xlm = Asset::Other(symbol_short!("XLM"));

    assert_eq!(oracle.lastprice(&xlm), None);

    oracle.set_price(&xlm, &-5, &999);
    assert_eq!(
        oracle.lastprice(&xlm),
        Some(PriceData { price: -5, timestamp: 999 })
    );

    oracle.remove_price(&xlm);
    assert_eq!(oracle.lastprice(&xlm), None);
}

#[test]
fn decimals_can_change_mid_test() {
    let env = Env::default();
    let oracle = MockSep40Client::new(&env, &env.register(MockSep40, (14u32,)));
    oracle.set_decimals(&7);
    assert_eq!(oracle.decimals(), 8);
}
