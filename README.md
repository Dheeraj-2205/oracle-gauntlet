# oracle-gauntlet

A small test kit that attacks Soroban price guards with bad oracle data.

Many Stellar contracts put a "guard" between an oracle and their money. This kit helps check that the guard really refuses bad prices.

**Status: early work in progress.** It has five single-oracle attacks, four multi-oracle attacks and one kind of mock oracle (SEP-40). See [What is not done yet](#what-is-not-done-yet).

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

## Live on Stellar testnet

The same mock oracle and demo guards are deployed on testnet. Each row below is a real transaction: the oracle is set to report something, then both guards are asked for a price.

| Contract | Testnet ID |
|---|---|
| Mock oracle | `CCFVLJGWIEOBMRKXZBNS3CHXALXB4K2CAYCMMORH77PMCNUW6MTO5YC5` |
| WeakGuard | `CDHMUKOM7BLQEIOLRSZFFQNINVC24DDXV7QYN65XHNQGHJWARMIPX4NA` |
| SafeGuard | `CD3QC2NIRABLILWUK6JLDUBF3GAH74MBTB2GWJDODAHEWNQ764OLXJF7` |

| Oracle reports | WeakGuard | SafeGuard |
|---|---|---|
| Fresh price (control) | returned a price ([tx](https://stellar.expert/explorer/testnet/tx/1d7d7cfa51efb7de6d40057419b17758d9d2bc69915714892fc00214e8535862)) | returned a price ([tx](https://stellar.expert/explorer/testnet/tx/ac6d62c757681cbbdc13c3b3137faa288faead4a9b866b9387e573e8d74b517a)) |
| Stale price | returned a price ([tx](https://stellar.expert/explorer/testnet/tx/e38673796af0f926f8bf74ab5016155dfd9608921a9d1cbe37b0a19889763c53)) | refused ([tx](https://stellar.expert/explorer/testnet/tx/a3a9956ab9f05024b321af9428fe4be23525316a9b184cd4160dec4a3827b317)) |
| Future timestamp | returned a price ([tx](https://stellar.expert/explorer/testnet/tx/0dd1137d0118cd98a84a58612dc3efc22bc7e2d03e239a0c2423f2ffa2778e2b)) | refused ([tx](https://stellar.expert/explorer/testnet/tx/8c0e1036c0f993ada7cfca77c9547709ff0fdba0483835c64546a4bdf8821266)) |
| Missing price | refused ([tx](https://stellar.expert/explorer/testnet/tx/33fdebc3a132f0e316fe7f2b2ede6a39c0b2b4de8706616c17daaf45a83fb94b)) | refused ([tx](https://stellar.expert/explorer/testnet/tx/1cb55866047f88bf87d6e4274b4dd26a42afbc58570762b49b14e0b4879a785a)) |
| Zero price | returned a price ([tx](https://stellar.expert/explorer/testnet/tx/3c3101e137ce1ec735fc27b6f8e04ea2de6c510a28417d61ff532fc2b01f9e0f)) | refused ([tx](https://stellar.expert/explorer/testnet/tx/6550d62f87972933079b8c92d06502d4a3b2558dde94ba117e9570c081d94afc)) |
| Negative price | returned a price ([tx](https://stellar.expert/explorer/testnet/tx/9631d5a14f107ccd989f286f1109818549db92b78eee9d0a7d79e628608ed191)) | refused ([tx](https://stellar.expert/explorer/testnet/tx/8572993a12b3e62eef68cc75a3b893c8a92b0322248f436e7fb8f6c818aa3de6)) |

To run it yourself (needs the [Stellar CLI](https://developers.stellar.org/docs/tools/cli) and `rustup target add wasm32v1-none`):

```sh
bash demo/testnet.sh
```

The script creates and funds a testnet key if you do not have one, deploys fresh contracts, and writes the tables to `target/testnet/result.md`. Testnet is reset from time to time, so old IDs can disappear.

The mock oracle lets anyone set prices. It and `WeakGuard` are for demos only.

## When several oracles disagree

A guard can reject every obviously bad price and still fail when one oracle lies and the others tell the truth. These attacks give the guard three mock oracles. It passes if it refuses, or if it stays within 5% of the answer it gave when all three were honest.

| Attack | What happens | `AverageGuard` | `QuorumGuard` |
|---|---|---|---|
| `OneSpike` | one oracle reports 10x the price | Vulnerable | Passed |
| `OneCrash` | one oracle reports a tenth of the price | Vulnerable | Passed |
| `LoneSurvivor` | two go stale, the only fresh one reports 10x | Vulnerable | Passed |
| `Split` | one is gone, the other two disagree completely | Vulnerable | Passed |

`AverageGuard` checks age and sign on every price, then averages what is left. `QuorumGuard` also needs two fresh prices that agree. Both are in `tests/multi.rs` and run only locally; they are not deployed.

```sh
cargo test --test multi -- --nocapture --test-threads=1
```

To test your own guard, implement `multi::MultiTarget`. It is the same as `Target`, but `setup` receives three oracle addresses.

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
| `src/multi.rs` | the `MultiTarget` adapter trait and the four multi-oracle attacks |
| `demo/` | deployable mock oracle, `WeakGuard`, `SafeGuard` and the testnet script |

The mock implements `lastprice` and `decimals`, not the whole SEP-40 interface.

## What is not done yet

- Attacks for decimal changes and slow price manipulation
- A RedStone mock

A `Passed` verdict covers only the attack that ran. It is not a security audit.

## Related work

[OracleDrill](https://github.com/oracledrill-labs/oracledrill-contracts) also tests how Stellar contracts handle bad oracle data, using its own demo consumers and scenario reports. This project aims at a different use: a Rust dev-dependency that runs attacks against your own contract from `cargo test`.
