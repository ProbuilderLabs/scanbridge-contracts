# Architecture

## Where this repo sits

```mermaid
flowchart LR
  C[scanbridge-contracts] -->|deployments json + TS bindings| B[scanbridge-backend]
  C -->|same package| F[scanbridge-frontend]
  B -->|OpenAPI client| F
```

A release of this repo deploys to testnet, records the contract IDs in
`deployments/testnet.json`, generates TypeScript bindings, and publishes both as
`@probuilderlabs/scanbridge-contracts`. The other repos pin a version of that
package.

## Contracts and roles

```mermaid
flowchart TB
  Admin[Admin smart account, two of three signers]
  V[verifier role] --> REG[registry]
  R[router role] --> CASES[cases]
  A[arbiter role] --> CASES
  CASES -->|record_outcome, cases role| REG
  CASES -->|eligibility checks| REG
  CASES -->|transfer| USDC[USDC Stellar Asset Contract]
  Admin --> REG
  Admin --> CASES
```

## What goes onchain

- Specialist verification status, modalities, jurisdictions, license expiry, track record.
- Case money and state: price, urgency, deadlines, study hash, report hash.

## What never goes onchain

- Scans, reports, patient identifiers, license documents. Only hashes of them.

## Case lifecycle (milestone 1)

```mermaid
stateDiagram-v2
  [*] --> Open: open_case
  Open --> Claimed: claim
  Open --> Refunded: cancel or expire_open
  Claimed --> Open: expire_claim
  Claimed --> Reported: submit_report
  Reported --> Paid: accept or finalize
  Reported --> Disputed: dispute
  Disputed --> Paid: resolve
  Disputed --> Refunded: resolve
  Disputed --> Split: resolve
```

## Design rules

1. Use OpenZeppelin building blocks for access control, pausing and upgrades. Do not hand roll them.
2. Pausing stops new cases and claims; it must never block refunds or payouts of existing cases.
3. Every deadline transition is callable by anyone once the deadline has passed.
4. Invariant: the contract's USDC balance equals the sum of prices of all non terminal cases.
5. Extend TTL on every write to persistent storage.
6. Every state change emits an event with `case_id` as a topic, for the indexer.
