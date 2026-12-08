# Architecture

How the ScanBridge contracts are put together, who may do what, how money
moves, and why it is built this way. Function by function detail lives in
[docs/CONTRACTS.md](docs/CONTRACTS.md).

## Contents

- [System overview](#system-overview)
- [Components](#components)
- [Roles and permissions](#roles-and-permissions)
- [Case lifecycle](#case-lifecycle)
- [Money flow](#money-flow)
- [Data onchain and offchain](#data-onchain-and-offchain)
- [Storage and events](#storage-and-events)
- [Design decisions](#design-decisions)
- [Trust model](#trust-model)
- [Failure modes](#failure-modes)
- [Testing strategy](#testing-strategy)
- [Release flow](#release-flow)
- [Known limits and next steps](#known-limits-and-next-steps)

## System overview

```mermaid
flowchart LR
  subgraph Stellar
    REG[registry]
    CASES[cases]
    USDC[USDC asset contract]
    CASES -->|eligibility, outcomes| REG
    CASES -->|escrow transfers| USDC
  end
  FW[Facility wallet] -->|open_case, accept, dispute| CASES
  RW[Reader wallet] -->|claim, submit_report| CASES
  RW -->|register, availability| REG
  BE[scanbridge-backend] -->|router: offer, keeper: deadlines| CASES
  BE -.->|indexer reads events| CASES
  BE -.->|indexer reads events| REG
  FE[scanbridge-frontend] -->|signs in the user's wallet| FW
  FE --> RW
```

The contracts are the source of truth for who is verified, where every case
stands and where its money is. The backend projects their events into a
database for fast reads, and its agents call the contracts like any other
account; they hold no special power over funds. Facilities and readers sign
their own calls in their own wallets.

## Components

| Contract   | Responsibility                                                                                     | Depends on              |
| ---------- | -------------------------------------------------------------------------------------------------- | ----------------------- |
| `registry` | Specialists (modalities, jurisdictions, license expiry, encryption key, availability), facilities, verification, suspension, track record | OpenZeppelin access control and pausing |
| `cases`    | Case lifecycle, USDC escrow, shortlists, deadlines, disputes, fees                                 | `registry`, the USDC asset contract |
| `shared`   | Modality bit flags, roles, `Urgency`, `CaseStatus`, `Outcome`                                      | none (a library crate)  |

`cases` asks the registry whether a facility is verified and whether a reader
is eligible for a modality and jurisdiction right now, and reports each
outcome back so the track record stays complete. The registry only accepts
outcomes from an address holding its `cases` role.

## Roles and permissions

```mermaid
flowchart TB
  Admin[admin] -->|grants roles, pauses, upgrades, settings| REG[registry]
  Admin --> CASES[cases]
  V[verifier] -->|verify and suspend| REG
  C[cases role, held by the cases contract] -->|record_outcome| REG
  R[router] -->|offer| CASES
  A[arbiter] -->|resolve| CASES
```

| Role       | Contract | Held by                          | Can                                               | Cannot                                  |
| ---------- | -------- | -------------------------------- | ------------------------------------------------- | --------------------------------------- |
| admin      | both     | Deployer key on testnet; a two of three multisig on mainnet | Grant roles, pause, upgrade, change fee (capped at 20%), minimum price, review window, treasury | Move escrowed funds or change a case's outcome |
| verifier   | registry | Credential reviewers             | Verify and suspend readers and facilities         | Touch cases or money                    |
| cases      | registry | The cases contract               | Record case outcomes                              | Anything else                           |
| router     | cases    | The backend's router agent       | Shortlist up to 10 readers for an open case       | Claim, pay or refund                    |
| arbiter    | cases    | Independent senior specialists   | Split a disputed case                             | Rule on a case they are party to        |
| facility   | cases    | Any verified facility            | Open, cancel, accept and dispute its own cases    | Claim its own case                      |
| reader     | cases    | Any eligible specialist          | Claim and report cases                            | Be paid without the facility accepting or the review window ending |
| anyone     | cases    | Any account, the keeper included | Enforce a deadline that has passed                | Act before the deadline                 |

Roles use OpenZeppelin `stellar-access`: granting and revoking are admin
only, and handing over the admin itself takes the audited two step transfer.

## Case lifecycle

```mermaid
stateDiagram-v2
  [*] --> Open: open_case
  Open --> Claimed: claim
  Open --> Refunded: cancel_case or expire_open
  Claimed --> Open: expire_claim
  Claimed --> Reported: submit_report
  Reported --> Paid: accept or finalize
  Reported --> Disputed: dispute
  Disputed --> Paid: resolve
  Disputed --> Refunded: resolve
  Disputed --> Split: resolve
```

Each live case has one deadline, and its meaning follows the status:

| Status     | Deadline means | When it passes, anyone may call | Result                                            |
| ---------- | -------------- | ------------------------------- | ------------------------------------------------- |
| `Open`     | claim by       | `expire_open`                   | Full refund to the facility                       |
| `Claimed`  | report by      | `expire_claim`                  | Back to `Open` with a fresh claim window; counts against the reader |
| `Reported` | review ends    | `finalize`                      | Reader paid as if the facility had accepted       |
| `Disputed` | none           | only the arbiter can move it    | Paid, Refunded or Split                           |

Claim and report windows are chosen by the facility per case, between 5
minutes and 30 days. The review window is a contract setting.

## Money flow

```mermaid
sequenceDiagram
  participant F as Facility
  participant C as cases
  participant R as Reader
  participant T as Treasury
  F->>C: open_case (price moves into escrow)
  R->>C: claim, then submit_report
  alt accepted, or review window ends
    C->>R: price minus fee
    C->>T: fee
  else disputed and split
    C->>R: share minus fee on that share
    C->>T: fee on the reader's share
    C->>F: the rest
  else cancelled or never claimed
    C->>F: full price
  end
```

- `fee = price * fee_bps / 10_000`, using the fee recorded on the case when it
  was opened, so a later fee change never affects an open case.
- Refunds are always 100%. The fee is charged only on what the reader receives.
- Prices must be at least the minimum price; all arithmetic is checked.
- Invariant, checked by a property test after every step of random call
  sequences: the contract's USDC balance equals the sum of prices of all non
  terminal cases, and tokens are conserved across all parties.

## Data onchain and offchain

| Data                                                         | Where                          | Why                                                    |
| ------------------------------------------------------------ | ------------------------------ | ------------------------------------------------------ |
| Verification status, modalities, jurisdictions, license expiry | Onchain, registry            | Public trust that facilities and the contract can check |
| Track record (completed, lapsed, disputes)                   | Onchain, registry              | Reputation nobody can edit quietly                     |
| Case money, status, deadlines, price, urgency                | Onchain, cases                 | The reason to use Stellar                              |
| Study hash and report hash                                   | Onchain, cases                 | Proves what was sent and reported, and when, without the content |
| Scans and report text                                        | Offchain, encrypted by the backend | Medical data never goes onchain, not even encrypted |
| Patient name and identifiers                                 | Never leave the facility's browser | Strongest privacy position                         |
| License documents                                            | Offchain; only their hash onchain | The verifier sees documents, the public sees the attestation |

Reports carry the specialist's name for medical accountability, so there is
nothing to hide about who read a case. That is why ScanBridge does not use
zero knowledge proofs.

## Storage and events

- Cases, offers, readers, facilities and stats live in persistent storage
  keyed by id or address. Configuration lives in instance storage.
- Every write extends the entry's TTL to 60 days once it drops under 30, so
  fees stay predictable and live cases never get archived mid flow.
- Every state change emits an event. Case events carry the `case_id` as their
  second topic so the indexer can filter cheaply. Event names and payloads are
  pinned by tests because the backend decodes them.

| Contract | Events                                                                                                       |
| -------- | ------------------------------------------------------------------------------------------------------------ |
| registry | `reader_registered`, `reader_key_rotated`, `reader_availability_changed`, `reader_verified`, `reader_suspended`, `facility_registered`, `facility_verified`, `facility_suspended`, `outcome_recorded` |
| cases    | `case_opened`, `case_offered`, `case_claimed`, `report_submitted`, `case_paid`, `case_cancelled`, `case_expired`, `claim_lapsed`, `case_disputed`, `dispute_resolved` |

## Design decisions

| Decision                                              | Why                                                                                                 |
| ----------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| Every deadline function is public                     | If the platform disappears, facilities still recover funds and readers still get paid by calling the contract directly |
| Pausing stops only `open_case`, `claim`, registration and verification | An emergency stop must never trap money already in escrow                          |
| OpenZeppelin for roles, pausing and upgrades          | Audited building blocks instead of hand rolled access control                                      |
| Two contracts instead of one                          | The registry is useful on its own (verification, reputation) and changes less often than the escrow |
| One modality per case, flags per reader               | Eligibility is a single bit check; a reader can hold several modalities                             |
| Fee stored on each case                               | Fee changes apply only to new cases                                                                 |
| Shortlists expire                                     | The router gets first refusal for its best matches without leaving a case unread                    |
| The facility cannot claim its own case, the arbiter cannot rule on a case they are in | Conflicts of interest are rejected by the contract, not by policy             |
| Hashes onchain, content offchain                      | Proof of what was sent and reported without putting medical data on a public ledger                 |

## Trust model

| If this is compromised                 | Worst case                                                                                   | Limit                                                     |
| -------------------------------------- | -------------------------------------------------------------------------------------------- | --------------------------------------------------------- |
| Router key                             | Poor shortlists for a while                                                                  | Shortlists expire; it cannot move money                   |
| Keeper (or nobody runs it)             | Deadlines enforced late                                                                      | Anyone can call the same functions                        |
| A verifier                             | Unqualified readers verified, or good ones suspended                                         | Admin can revoke the role; outcomes stay on the record    |
| An arbiter                             | Unfair split of the cases they rule on                                                       | Only disputed cases, never their own                      |
| Admin                                  | Pause new cases, raise the fee up to 20% for new cases, upgrade the code                     | Cannot touch escrow directly; mainnet admin is a multisig, with a timelock planned |
| The backend as a whole                 | Studies unavailable, offers stop                                                             | Escrow and deadlines keep working onchain                 |

## Failure modes

| Situation                          | What happens                                                                                  |
| ---------------------------------- | --------------------------------------------------------------------------------------------- |
| Nobody claims a case               | After the claim window anyone calls `expire_open`; the facility gets everything back          |
| A reader claims and goes silent    | After the report window anyone calls `expire_claim`; the case reopens and the lapse is recorded |
| The facility never reviews         | After the review window anyone calls `finalize`; the reader is paid                           |
| Contract paused during an incident | New cases, claims and verifications stop; refunds, payouts, expiries and rulings still work   |
| Reader has no USDC trustline       | The payout transfer fails and the case stays where it was until the reader adds one          |
| Storage archived                   | Protocol 23 and later restore entries automatically when touched; TTL is extended on every write anyway |

## Testing strategy

| Layer          | Where                                  | What it proves                                                    |
| -------------- | -------------------------------------- | ----------------------------------------------------------------- |
| Unit           | `contracts/*/src/test`                 | Every function, error and auth path                               |
| Events         | `contracts/*/src/test/events.rs`       | Names, topics and payloads the indexer decodes                    |
| Property       | `contracts/cases/src/test/invariants.rs` | Escrow balance and token conservation over random call sequences |
| Budget         | `contracts/cases/src/test/budget.rs`   | CPU and memory per call on the release WASM stay under fixed ceilings |
| Local network  | `scripts/e2e-local.sh`                 | Deploy, a paid and a cancelled case, balances read over RPC       |
| Testnet        | backend `e2e:testnet`                  | The whole product flow against the deployed contracts             |

## Release flow

```mermaid
flowchart LR
  A[Change merged] --> B[stellar contract build]
  B --> C[scripts/deploy.sh]
  C --> D[deployments/network.json]
  D --> E[scripts/bindings.sh]
  E --> F[js package version bump]
  F --> G[backend and frontend pin the new version]
```

Compatible changes use `upgrade` and keep the contract IDs. A change to the
shape of stored data needs a fresh deployment and a new major version of the
package.

## Known limits and next steps

- The testnet admin is a single key; mainnet needs the multisig, and an
  OpenZeppelin timelock in front of `upgrade` is planned.
- The TypeScript package is not published yet, so the backend and frontend
  still carry the contract IDs themselves.
- Deployment runs from `scripts/deploy.sh` on a maintainer machine; the
  manual CI deploy workflow is ready but has not been used.
- Planned contract work: a `case_guard` policy so a facility's agent key can
  only call `open_case`, a dispute bond, and minimum prices per modality.
- soroban-sdk stays on 28 until OpenZeppelin 0.9 is stable.
