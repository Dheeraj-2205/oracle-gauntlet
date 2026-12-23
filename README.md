# oracle-gauntlet

A small test kit that attacks Soroban price guards with bad oracle data.

Many Stellar contracts put a "guard" between an oracle and their money. This kit helps check that the guard really refuses bad prices.

**Status: early work in progress.** It has one attack and one mock oracle. See [What is not done yet](#what-is-not-done-yet).

## Who it is for

Soroban developers who read prices from a SEP-40 oracle and want a repeatable test for their guard.

## How to run

You need Rust (tested with 1.92).

```sh
git clone https://github.com/Dheeraj-2205/oracle-gauntlet.git
cd oracle-gauntlet
cargo test
```

No keys, environment variables or network access to Stellar are needed. Tests run in the local Soroban test environment.

The demo in `tests/stale_price.rs` runs the same attack on two guards:

| Guard | Behaviour | Verdict |
|---|---|---|
| `WeakGuard` | never checks the timestamp | `Vulnerable` |
| `SafeGuard` | rejects prices older than 300 seconds | `Passed` |

## Test your own guard

Add the kit as a dev-dependency:

```toml
[dev-dependencies]
oracle-gauntlet = { git = "https://github.com/Dheeraj-2205/oracle-gauntlet" }
```

Write an adapter with two functions, then run the attack. `MyGuardClient` below stands for your own contract:

```rust
use oracle_gauntlet::attack::{stale_price, Target, Verdict};
use oracle_gauntlet::mock_sep40::Asset;
use soroban_sdk::{Address, Env};

struct MyAdapter(/* your client and whatever it needs */);

impl Target for MyAdapter {
    fn setup(env: &Env, oracle: &Address, asset: &Asset) -> Self {
        // Register your guard and point it at `oracle`.
        todo!()
    }

    fn price(&self) -> Option<i128> {
        // Ask your guard for a price. Return None if it refuses.
        todo!()
    }
}

#[test]
fn my_guard_rejects_stale_prices() {
    // 300 = the maximum price age, in seconds, that your guard allows.
    assert_eq!(stale_price::<MyAdapter>(300), Verdict::Passed);
}
```

`tests/stale_price.rs` has two complete adapters.

### Verdicts

| Verdict | Meaning |
|---|---|
| `Passed` | accepted the fresh price and refused the stale one |
| `Vulnerable` | accepted the stale price |
| `Broken` | did not return the fresh price, so the attack proves nothing |

The mock reports 14 decimals and a price of `100`. Your adapter must return that same number for a fresh price, so a guard that rescales decimals needs to be converted back in the adapter.

## What is in the box

| File | Purpose |
|---|---|
| `src/mock_sep40.rs` | mock oracle: set any price and timestamp, remove a price, change decimals |
| `src/attack.rs` | the `Target` adapter trait and the stale price attack |

The mock implements `lastprice` and `decimals`, not the whole SEP-40 interface.

## What is not done yet

- Attacks for future timestamps, missing prices, price spikes and decimal changes
- A RedStone mock
- Deployment to Stellar testnet (there are no contract IDs yet)

A `Passed` verdict covers only the attack that ran. It is not a security audit.

## Related work

[OracleDrill](https://github.com/oracledrill-labs/oracledrill-contracts) also tests how Stellar contracts handle bad oracle data, using its own demo consumers and scenario reports. This project aims at a different use: a Rust dev-dependency that runs attacks against your own contract from `cargo test`.
