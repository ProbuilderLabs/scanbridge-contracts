#!/usr/bin/env bash
# Deploys registry and cases to a network and writes deployments/<network>.json.
#
# Usage: ADMIN=G... STELLAR_ACCOUNT=<identity name or secret> ./scripts/deploy.sh testnet
#
# STELLAR_ACCOUNT must be the ADMIN key, because the script also grants the
# cases contract its role on the registry.
#
# Optional: TREASURY (defaults to ADMIN), FEE_BPS (defaults to 1000),
#           MIN_PRICE in token units (defaults to 1 USDC),
#           REVIEW_WINDOW in seconds (defaults to 2 days),
#           TOKEN (defaults to Circle USDC on testnet).
set -euo pipefail

NETWORK="${1:?network required, e.g. testnet}"
: "${ADMIN:?ADMIN address required}"
: "${STELLAR_ACCOUNT:?STELLAR_ACCOUNT (identity or secret key) required}"
TREASURY="${TREASURY:-$ADMIN}"
FEE_BPS="${FEE_BPS:-1000}"
MIN_PRICE="${MIN_PRICE:-10000000}"
REVIEW_WINDOW="${REVIEW_WINDOW:-172800}"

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
  -- --admin "$ADMIN" \
     --config "{\"registry\":\"$REGISTRY_ID\",\"token\":\"$TOKEN\",\"treasury\":\"$TREASURY\",\"fee_bps\":$FEE_BPS,\"min_price\":\"$MIN_PRICE\",\"review_window\":$REVIEW_WINDOW}")

echo "Granting the cases role on the registry"
stellar contract invoke --id "$REGISTRY_ID" --network "$NETWORK" \
  -- grant_role --account "$CASES_ID" --role cases --caller "$ADMIN"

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
