#!/usr/bin/env bash
# Deploys the mock oracle and both demo guards to Stellar testnet,
# then feeds bad prices to both guards. Testnet only.
#
#   bash demo/testnet.sh
#
# Needs: Stellar CLI and the wasm32v1-none Rust target.
# KEY=<name> picks the CLI identity (created and funded if missing).
set -euo pipefail
cd "$(dirname "$0")/.."

KEY="${KEY:-gauntlet-demo}"
NET=testnet
OUT=target/testnet
ASSET='{"Other":"XLM"}'
PRICE=10000000000000 # 0.1 with 14 decimals
mkdir -p "$OUT"

stellar keys address "$KEY" >/dev/null 2>&1 ||
    stellar keys generate "$KEY" --network "$NET" --fund

for p in mock-oracle weak-guard safe-guard; do
    stellar contract build --package "$p" >/dev/null
done

deploy() {
    local wasm="target/wasm32v1-none/release/$1.wasm"
    shift
    stellar contract deploy --wasm "$wasm" --source-account "$KEY" --network "$NET" "$@" 2>"$OUT/deploy.log" ||
        { cat "$OUT/deploy.log" >&2; exit 1; }
}

ORACLE=$(deploy mock_oracle -- --decimals 14)
WEAK=$(deploy weak_guard)
SAFE=$(deploy safe_guard)

# invoke <contract> <function> [args]: sends a real transaction.
# Sets RESULT to the return value and TX to the transaction hash.
# Retries, because the public testnet RPC is sometimes busy.
invoke() {
    local id=$1 attempt
    shift
    for attempt in 1 2 3 4 5; do
        if RESULT=$(stellar contract invoke --id "$id" --source-account "$KEY" --network "$NET" --send=yes -- "$@" 2>"$OUT/invoke.log"); then
            TX=$(grep -oE '[0-9a-f]{64}' "$OUT/invoke.log" | head -1 || true)
            return
        fi
        sleep $((attempt * 5))
    done
    cat "$OUT/invoke.log" >&2
    exit 1
}

refused() { [ -z "$RESULT" ] || [ "$RESULT" = null ]; }

attack() {
    local name=$1 line
    line="| $name "
    for guard in "$WEAK" "$SAFE"; do
        invoke "$guard" price --oracle "$ORACLE" --asset "$ASSET"
        if refused; then line+="| refused "; else line+="| returned a price "; fi
        line+="([tx](https://stellar.expert/explorer/testnet/tx/$TX)) "
    done
    echo "$line|" | tee -a "$OUT/result.md"
}

set_price() {
    invoke "$ORACLE" set_price --asset "$ASSET" --price="$1" --timestamp "$2"
}

{
    echo "| Contract | Testnet ID |"
    echo "|---|---|"
    echo "| Mock oracle | \`$ORACLE\` |"
    echo "| WeakGuard | \`$WEAK\` |"
    echo "| SafeGuard | \`$SAFE\` |"
    echo
    echo "| Oracle reports | WeakGuard | SafeGuard |"
    echo "|---|---|---|"
} | tee "$OUT/result.md"

set_price "$PRICE" $(($(date +%s) - 30))
attack "Fresh price (control)"
set_price "$PRICE" $(($(date +%s) - 3600))
attack "Stale price"
set_price "$PRICE" $(($(date +%s) + 3600))
attack "Future timestamp"
invoke "$ORACLE" remove_price --asset "$ASSET"
attack "Missing price"
set_price 0 $(($(date +%s) - 30))
attack "Zero price"
set_price "-$PRICE" $(($(date +%s) - 30))
attack "Negative price"

echo
echo "Saved to $OUT/result.md"
