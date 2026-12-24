# oracle-gauntlet

A small test kit that attacks Soroban price guards with bad oracle data.

Many Stellar contracts put a "guard" between an oracle and their money. This kit helps check that the guard really refuses bad prices.

**Status: early work in progress.** It has five attacks and one mock oracle. See [What is not done yet](#what-is-not-done-yet).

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

The demo in `tests/attacks.rs` runs every attack on two guards. To see the report:

```sh
cargo test --test attacks -- --nocapture --test-threads=1
```

| Attack | What the oracle does | `WeakGuard` | `SafeGuard` |
|---|---|---|---|
| `Stale` | price one second older than allowed | Vulnerable | Passed |
| `Future` | price stamped one hour ahead | Vulnerable | Passed |
| `Missing` | no price at all | Passed | Passed |
| `Zero` | price of 0 | Vulnerable | Passed |
| `Negative` | price below 0 | Vulnerable | Passed |

`WeakGuard` only checks that a price exists. `SafeGuard` also checks the age, the future timestamp and the sign.

## Test your own guard

Add the kit as a dev-dependency:

```toml
[dev-dependencies]
oracle-gauntlet = { git = "https://github.com/Dheeraj-2205/oracle-gauntlet" }
```

Write an adapter with two functions, then run the attacks. `MyGuardClient` below stands for your own contract:

```rust
use oracle_gauntlet::attack::{run_all, Target, Verdict};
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
fn my_guard_survives_the_gauntlet() {
    // 300 = the maximum price age, in seconds, that your guard allows.
    for (attack, verdict) in run_all::<MyAdapter>(300) {
        assert_eq!(verdict, Verdict::Passed, "{attack:?}");
    }
}
```

`tests/attacks.rs` has two complete adapters. If your guard signals refusal with an error, use the client's `try_` method and turn the error into `None`.

### Verdicts

| Verdict | Meaning |
|---|---|
| `Passed` | accepted the fresh price and refused the bad one |
| `Vulnerable` | returned a price under attack |
| `Broken` | did not return the fresh price, so the attack proves nothing |

The mock reports 14 decimals and a price of `100`. Your adapter must return that same number for a fresh price, so a guard that rescales decimals needs to be converted back in the adapter.

## What is in the box

| File | Purpose |
|---|---|
| `src/mock_sep40.rs` | mock oracle: set any price and timestamp, remove a price, change decimals |
| `src/attack.rs` | the `Target` adapter trait and the five attacks |

The mock implements `lastprice` and `decimals`, not the whole SEP-40 interface.

## What is not done yet

- Attacks for price spikes and decimal changes
- A RedStone mock
- Deployment to Stellar testnet (there are no contract IDs yet)

A `Passed` verdict covers only the attack that ran. It is not a security audit.

## Related work

[OracleDrill](https://github.com/oracledrill-labs/oracledrill-contracts) also tests how Stellar contracts handle bad oracle data, using its own demo consumers and scenario reports. This project aims at a different use: a Rust dev-dependency that runs attacks against your own contract from `cargo test`.
