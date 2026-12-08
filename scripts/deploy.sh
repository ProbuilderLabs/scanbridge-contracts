#!/usr/bin/env bash
# Deploys registry and cases to a network and writes deployments/<network>.json.
#
# Usage: ADMIN=G... STELLAR_ACCOUNT=<identity name or secret> ./scripts/deploy.sh testnet
#
# Optional: TREASURY (defaults to ADMIN), FEE_BPS (defaults to 1000),
#           TOKEN (defaults to Circle USDC on testnet).
set -euo pipefail

NETWORK="${1:?network required, e.g. testnet}"
: "${ADMIN:?ADMIN address required}"
: "${STELLAR_ACCOUNT:?STELLAR_ACCOUNT (identity or secret key) required}"
TREASURY="${TREASURY:-$ADMIN}"
FEE_BPS="${FEE_BPS:-1000}"

case "$NETWORK" in
  testnet) TOKEN="${TOKEN:-CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA}" ;;
  *) : "${TOKEN:?TOKEN contract address required for network $NETWORK}" ;;
esac

WASM_DIR="target/wasm32v1-none/release"
OUT="deployments/${NETWORK}.json"

echo "Deploying registry to $NETWORK"
REGISTRY_ID=$(stellar contract deploy \
  --wasm "$WASM_DIR/scanbridge_registry.wasm" \
  --network "$NETWORK" \
  -- --admin "$ADMIN")

echo "Deploying cases to $NETWORK"
CASES_ID=$(stellar contract deploy \
  --wasm "$WASM_DIR/scanbridge_cases.wasm" \
  --network "$NETWORK" \
  -- --admin "$ADMIN" --registry "$REGISTRY_ID" --token "$TOKEN" \
     --treasury "$TREASURY" --fee_bps "$FEE_BPS")

cat > "$OUT" <<JSON
{
  "network": "$NETWORK",
  "deployedAt": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "commit": "$(git rev-parse HEAD 2>/dev/null || echo unknown)",
  "contracts": {
    "registry": "$REGISTRY_ID",
    "cases": "$CASES_ID"
  },
  "token": "$TOKEN"
}
JSON

echo "Wrote $OUT"
