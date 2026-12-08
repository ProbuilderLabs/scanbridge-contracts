#!/usr/bin/env bash
# Sets up demo accounts on testnet for an end to end run: a facility, a
# reader and a router agent, each a stellar CLI identity funded by friendbot.
# Safe to run again: every step checks what is already there.
#
# Usage: ADMIN_IDENTITY=scanbridge-deployer ./scripts/seed-testnet.sh
#
# Optional: FACILITY, READER, ROUTER (identity names, default scanbridge-*),
#           TREASURY (identity receiving the fee, default ADMIN_IDENTITY),
#           JURISDICTION (default NG), MODALITIES (bit flags, default 3:
#           X-ray and ECG).
#
# The facility still needs testnet USDC afterwards, e.g. from
# https://faucet.circle.com (Stellar testnet), sent to the address printed.
set -euo pipefail

ADMIN_IDENTITY="${ADMIN_IDENTITY:?ADMIN_IDENTITY (the deployer identity) required}"
FACILITY="${FACILITY:-scanbridge-facility}"
READER="${READER:-scanbridge-reader}"
ROUTER="${ROUTER:-scanbridge-router}"
JURISDICTION="${JURISDICTION:-NG}"
MODALITIES="${MODALITIES:-3}"
USDC_ISSUER="GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5"

DEPLOYMENT="deployments/testnet.json"
REGISTRY_ID=$(jq -r .contracts.registry "$DEPLOYMENT")
CASES_ID=$(jq -r .contracts.cases "$DEPLOYMENT")
TOKEN_ID=$(jq -r .token "$DEPLOYMENT")
NET=(--network testnet)

invoke() { stellar contract invoke "${NET[@]}" "$@"; }
# Read only calls are simulated and never sent.
view() { stellar contract invoke "${NET[@]}" --send no "$@" 2>/dev/null; }
address() { stellar keys address "$1"; }
zeros="0000000000000000000000000000000000000000000000000000000000000000"

for name in "$FACILITY" "$READER" "$ROUTER"; do
  if stellar keys address "$name" >/dev/null 2>&1; then
    echo "Identity $name exists"
  else
    echo "Creating and funding $name"
    stellar keys generate "$name" "${NET[@]}" --fund
  fi
done

ADMIN=$(address "$ADMIN_IDENTITY")
FACILITY_ADDR=$(address "$FACILITY")
READER_ADDR=$(address "$READER")
ROUTER_ADDR=$(address "$ROUTER")

grant() {
  local contract="$1" account="$2" role="$3"
  if [ "$(view --id "$contract" --source-account "$ADMIN_IDENTITY" -- has_role --account "$account" --role "$role")" != "null" ]; then
    echo "$role role already held by $account"
  else
    echo "Granting $role to $account"
    invoke --id "$contract" --source-account "$ADMIN_IDENTITY" -- \
      grant_role --account "$account" --role "$role" --caller "$ADMIN"
  fi
}
grant "$CASES_ID" "$ROUTER_ADDR" router
grant "$REGISTRY_ID" "$ADMIN" verifier

if [ "$(view --id "$REGISTRY_ID" --source-account "$FACILITY" -- get_facility --facility "$FACILITY_ADDR")" = "null" ]; then
  echo "Registering the facility"
  invoke --id "$REGISTRY_ID" --source-account "$FACILITY" -- register_facility \
    --facility "$FACILITY_ADDR" --profile_hash "$zeros" --country "$JURISDICTION"
fi
if [ "$(view --id "$REGISTRY_ID" --source-account "$FACILITY" -- is_facility --facility "$FACILITY_ADDR")" != "true" ]; then
  echo "Verifying the facility"
  invoke --id "$REGISTRY_ID" --source-account "$ADMIN_IDENTITY" -- verify_facility \
    --verifier "$ADMIN" --facility "$FACILITY_ADDR"
fi

if [ "$(view --id "$REGISTRY_ID" --source-account "$READER" -- get_reader --reader "$READER_ADDR")" = "null" ]; then
  echo "Registering the reader"
  invoke --id "$REGISTRY_ID" --source-account "$READER" -- register_reader \
    --reader "$READER_ADDR" --enc_pubkey "$zeros" --profile_hash "$zeros"
fi
eligible=$(view --id "$REGISTRY_ID" --source-account "$READER" -- \
  is_eligible --reader "$READER_ADDR" --modality 1 --jurisdiction "$JURISDICTION" || true)
if [ "$eligible" != "true" ]; then
  echo "Verifying the reader for $JURISDICTION and marking them available"
  expiry=$(($(date +%s) + 365 * 24 * 3600))
  invoke --id "$REGISTRY_ID" --source-account "$ADMIN_IDENTITY" -- verify_reader \
    --verifier "$ADMIN" --reader "$READER_ADDR" --modalities "$MODALITIES" \
    --jurisdictions "[\"$JURISDICTION\"]" --license_expiry "$expiry" --credential_hash "$zeros"
  invoke --id "$REGISTRY_ID" --source-account "$READER" -- set_availability \
    --reader "$READER_ADDR" --available true
fi

# The facility pays in USDC; the reader and the treasury are paid in it.
TREASURY="${TREASURY:-$ADMIN_IDENTITY}"
for name in "$FACILITY" "$READER" "$TREASURY"; do
  if [ -z "$(view --id "$TOKEN_ID" --source-account "$name" -- balance --id "$(address "$name")")" ]; then
    echo "Adding a USDC trustline to $name"
    stellar tx new change-trust "${NET[@]}" --source-account "$name" --line "USDC:$USDC_ISSUER"
  fi
done

balance=$(view --id "$TOKEN_ID" --source-account "$FACILITY" -- balance --id "$FACILITY_ADDR" | tr -d '"')
cat <<OUT

Facility  $FACILITY_ADDR  USDC balance $balance (7 decimals)
Reader    $READER_ADDR
Router    $ROUTER_ADDR
OUT
if [ "${balance:-0}" = "0" ]; then
  echo "Send testnet USDC to the facility before opening a case."
fi
