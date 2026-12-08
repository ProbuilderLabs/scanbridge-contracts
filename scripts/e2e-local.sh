#!/usr/bin/env bash
# Runs one paid case and one cancelled case on a local Stellar network and
# checks every balance through RPC. Needs a running quickstart:
#
#   docker run --rm -p 8000:8000 stellar/quickstart --local
#   stellar contract build
#   ./scripts/e2e-local.sh
#
# Identities live in a throwaway config directory, so nothing is added to your
# own stellar keys. Optional: RPC_URL (default http://localhost:8000/rpc).
set -euo pipefail

RPC_URL="${RPC_URL:-http://localhost:8000/rpc}"
PASSPHRASE="Standalone Network ; February 2017"
USDC=10000000
PRICE=$((5 * USDC))
FEE=$((PRICE / 10))
ZEROS="0000000000000000000000000000000000000000000000000000000000000000"

XDG_CONFIG_HOME=$(mktemp -d)
export XDG_CONFIG_HOME
trap 'rm -rf "$XDG_CONFIG_HOME"' EXIT

echo "Waiting for $RPC_URL"
for _ in $(seq 1 90); do
  health=$(curl -sf -X POST "$RPC_URL" -H 'Content-Type: application/json' \
    -d '{"jsonrpc":"2.0","id":1,"method":"getHealth"}' || true)
  if grep -q '"healthy"' <<<"$health"; then
    break
  fi
  sleep 2
done
stellar network add local --rpc-url "$RPC_URL" --network-passphrase "$PASSPHRASE"
NET=(--network local)

for name in admin issuer facility reader treasury; do
  # Friendbot comes up a little after RPC reports healthy.
  for _ in $(seq 1 30); do
    stellar keys generate "$name" "${NET[@]}" --fund >/dev/null 2>&1 && break
    stellar keys rm "$name" >/dev/null 2>&1 || true
    sleep 2
  done
  stellar keys address "$name" >/dev/null
done
addr() { stellar keys address "$1"; }
ADMIN=$(addr admin)
FACILITY=$(addr facility)
READER=$(addr reader)
TREASURY=$(addr treasury)

echo "Issuing a test USDC and its asset contract"
ASSET="USDC:$(addr issuer)"
TOKEN=$(stellar contract asset deploy "${NET[@]}" --source-account issuer --asset "$ASSET")
for name in facility reader treasury; do
  stellar tx new change-trust "${NET[@]}" --source-account "$name" --line "$ASSET" >/dev/null
done
stellar contract invoke "${NET[@]}" --id "$TOKEN" --source-account issuer -- \
  mint --to "$FACILITY" --amount $((100 * USDC)) >/dev/null

ADMIN="$ADMIN" STELLAR_ACCOUNT=admin TOKEN="$TOKEN" TREASURY="$TREASURY" \
  ./scripts/deploy.sh local
REGISTRY=$(jq -r .contracts.registry deployments/local.json)
CASES=$(jq -r .contracts.cases deployments/local.json)

call() {
  local id="$1" who="$2"
  shift 2
  stellar contract invoke "${NET[@]}" --id "$id" --source-account "$who" -- "$@"
}
balance() { call "$TOKEN" admin balance --id "$1" | tr -d '"'; }
status() { call "$CASES" admin get_case --case_id "$1" | jq -r .status; }
expect() {
  if [ "$2" != "$3" ]; then
    echo "FAIL: $1 is $2, expected $3" >&2
    exit 1
  fi
  echo "ok: $1 = $2"
}

echo "Verifying the facility and the reader"
call "$REGISTRY" admin grant_role --account "$ADMIN" --role verifier --caller "$ADMIN" >/dev/null
call "$REGISTRY" facility register_facility \
  --facility "$FACILITY" --profile_hash "$ZEROS" --country NG >/dev/null
call "$REGISTRY" admin verify_facility --verifier "$ADMIN" --facility "$FACILITY" >/dev/null
call "$REGISTRY" reader register_reader \
  --reader "$READER" --enc_pubkey "$ZEROS" --profile_hash "$ZEROS" >/dev/null
call "$REGISTRY" admin verify_reader --verifier "$ADMIN" --reader "$READER" --modalities 1 \
  --jurisdictions '["NG"]' --license_expiry $(($(date +%s) + 365 * 86400)) \
  --credential_hash "$ZEROS" >/dev/null
call "$REGISTRY" reader set_availability --reader "$READER" --available true >/dev/null

open_case() {
  call "$CASES" facility open_case --facility "$FACILITY" --modality 1 --jurisdiction NG \
    --urgency Routine --price "$PRICE" --study_hash "$ZEROS" \
    --claim_window 3600 --report_window 3600 | tr -d '"'
}

echo "Case 1: open, claim, report, accept"
PAID=$(open_case)
expect "escrow after open" "$(balance "$CASES")" "$PRICE"
call "$CASES" reader claim --reader "$READER" --case_id "$PAID" >/dev/null
call "$CASES" reader submit_report --case_id "$PAID" --report_hash "$ZEROS" >/dev/null
expect "case $PAID status" "$(status "$PAID")" Reported
call "$CASES" facility accept --case_id "$PAID" >/dev/null
expect "case $PAID status" "$(status "$PAID")" Paid
expect "reader balance" "$(balance "$READER")" $((PRICE - FEE))
expect "treasury balance" "$(balance "$TREASURY")" "$FEE"
expect "escrow" "$(balance "$CASES")" 0

echo "Case 2: open, then cancel for a full refund"
CANCELLED=$(open_case)
call "$CASES" facility cancel_case --case_id "$CANCELLED" >/dev/null
expect "case $CANCELLED status" "$(status "$CANCELLED")" Refunded
expect "facility balance" "$(balance "$FACILITY")" $((100 * USDC - PRICE))
expect "escrow" "$(balance "$CASES")" 0
expect "reader completed" "$(call "$REGISTRY" admin reader_stats --reader "$READER" | jq -r .completed)" 1

echo "End to end passed"
