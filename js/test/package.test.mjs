import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { CasesClient, deployments, RegistryClient } from "@probuilderlabs/scanbridge-contracts";
import { CasesError } from "@probuilderlabs/scanbridge-contracts/cases";
import { RegistryError } from "@probuilderlabs/scanbridge-contracts/registry";

const testnet = JSON.parse(readFileSync(new URL("../../deployments/testnet.json", import.meta.url)));
const options = (contractId) => ({
  contractId,
  networkPassphrase: "Test SDF Network ; September 2015",
  rpcUrl: "https://soroban-testnet.stellar.org",
});

test("testnet addresses match deployments/testnet.json", () => {
  assert.deepEqual(deployments.testnet, {
    registry: testnet.contracts.registry,
    cases: testnet.contracts.cases,
    token: testnet.token,
    commit: testnet.commit,
  });
});

test("the cases client covers the whole case lifecycle", () => {
  const client = new CasesClient(options(deployments.testnet.cases));
  for (const fn of [
    "open_case",
    "cancel_case",
    "offer",
    "claim",
    "submit_report",
    "accept",
    "dispute",
    "resolve",
    "finalize",
    "expire_open",
    "expire_claim",
    "get_case",
  ]) {
    assert.equal(typeof client[fn], "function", `missing ${fn}`);
  }
});

test("the registry client covers readers and facilities", () => {
  const client = new RegistryClient(options(deployments.testnet.registry));
  for (const fn of ["register_reader", "verify_reader", "is_eligible", "is_facility", "reader_stats"]) {
    assert.equal(typeof client[fn], "function", `missing ${fn}`);
  }
});

test("contract errors are exported by code", () => {
  assert.equal(CasesError[8].message, "WrongStatus");
  assert.ok(Object.keys(RegistryError).length > 0);
});
