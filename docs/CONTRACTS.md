# Contract reference

Status: milestone 1. The registry and the full case lifecycle are in place.
Times are ledger timestamps in seconds. Amounts are token units (USDC has 7
decimals, so 1 USDC is `10_000_000`).

## Shared (`scanbridge-shared`)

| Item | Values |
|---|---|
| Modality flags | `XRAY 1`, `ECG 2`, `ULTRASOUND 4`, `ECHO 8`, `CT 16`, `MRI 32`, `MAMMOGRAM 64`, `EEG 128` |
| Roles | `verifier`, `router`, `arbiter`, `cases` |
| `Urgency` | `Routine`, `Urgent`, `Stat` |
| `CaseStatus` | `Open`, `Claimed`, `Reported`, `Disputed`, `Paid`, `Refunded`, `Split` (the last three are terminal) |
| `Outcome` | `Completed`, `ClaimExpired`, `DisputeLost`, `DisputeWon` |

The backend and frontend mirror these values. Changing them is a breaking change.

## Roles

| Role | Held by | Grants |
|---|---|---|
| admin | ScanBridge multisig | Pause, upgrade, settings, granting roles, suspending anyone |
| `verifier` (registry) | Credential reviewers | Verify readers and facilities, suspend them |
| `cases` (registry) | The cases contract | Record case outcomes |
| `router` (cases) | Router agent key | Shortlist readers for a case |
| `arbiter` (cases) | Independent senior specialists | Rule on disputes |

## registry

### Readers

| Function | Auth | Notes |
|---|---|---|
| `register_reader(reader, enc_pubkey, profile_hash)` | reader | Starts `Pending`. Blocked while paused |
| `rotate_key(reader, enc_pubkey)` | reader | New X25519 key for reports and studies |
| `set_availability(reader, available)` | reader | Off means no new cases |
| `verify_reader(verifier, reader, modalities, jurisdictions, license_expiry, credential_hash)` | verifier | Sets `Active`. Up to 8 jurisdictions; expiry must be in the future. Blocked while paused |
| `suspend_reader(caller, reader, reason)` | verifier or admin | Works while paused |
| `get_reader(reader) -> Option<Reader>` | none | |
| `is_eligible(reader, modality, jurisdiction) -> bool` | none | Active, available, licence not expired, holds the modality and the jurisdiction |

### Facilities

| Function | Auth | Notes |
|---|---|---|
| `register_facility(facility, profile_hash, country)` | facility | Starts `Pending`. Blocked while paused |
| `verify_facility(verifier, facility)` | verifier | Sets `Active`. Blocked while paused |
| `suspend_facility(caller, facility, reason)` | verifier or admin | Stops new cases; open ones still settle |
| `get_facility(facility) -> Option<Facility>` | none | |
| `is_facility(facility) -> bool` | none | Active facilities only |

### Reputation

| Function | Auth | Notes |
|---|---|---|
| `record_outcome(caller, reader, outcome)` | `cases` role | Works while paused so cases always settle |
| `reader_stats(reader) -> ReaderStats` | none | Counts of completed, claim expired, disputes lost and won |

### Admin

`version()`, `pause(caller)`, `unpause(caller)`, `paused()`,
`upgrade(new_wasm_hash, operator)` and the OpenZeppelin access control
functions (`grant_role`, `revoke_role`, `has_role`, `get_admin`, two step admin
transfer, ...).

Errors: `Unauthorized 1`, `AlreadyRegistered 2`, `NotRegistered 3`,
`InvalidModalities 4`, `InvalidJurisdictions 5`, `LicenseExpired 6`.

Events: `reader_registered`, `reader_key_rotated`, `reader_availability_changed`,
`reader_verified`, `reader_suspended`, `facility_registered`, `facility_verified`,
`facility_suspended`, `outcome_recorded`. The second topic is the reader or
facility address.

## cases

### Configuration

`__constructor(admin, config)` where `Config` is:

| Field | Meaning | Limits |
|---|---|---|
| `registry` | Registry contract | |
| `token` | USDC Stellar Asset Contract | |
| `treasury` | Receives the platform fee | |
| `fee_bps` | Fee on the reader's earnings | At most 2000 (20%) |
| `min_price` | Smallest case price | Above zero |
| `review_window` | Seconds the facility has to accept or dispute | 5 minutes to 30 days |

Admin setters: `set_fee`, `set_treasury`, `set_min_price`, `set_review_window`.
The fee is frozen on each case when it opens; the treasury and review window in
force at payout or report time are used.

### Lifecycle

| Function | Auth | From | To | Notes |
|---|---|---|---|---|
| `open_case(facility, modality, jurisdiction, urgency, price, study_hash, claim_window, report_window) -> u64` | facility | | `Open` | Active facility, one modality, price at least `min_price`, windows 5 minutes to 30 days. Escrows `price`. Blocked while paused |
| `offer(router, case_id, readers, until)` | router | `Open` | `Open` | 1 to 10 readers. Until `until` only they can claim |
| `claim(reader, case_id)` | reader | `Open` | `Claimed` | Before the claim deadline, eligible in the registry, not the facility, on the shortlist while one is live. Blocked while paused |
| `submit_report(case_id, report_hash)` | reader | `Claimed` | `Reported` | Before the report deadline. Starts the review window |
| `accept(case_id)` | facility | `Reported` | `Paid` | Pays reader and fee |
| `finalize(case_id)` | anyone | `Reported` | `Paid` | After the review window |
| `dispute(case_id, reason_hash)` | facility | `Reported` | `Disputed` | Inside the review window |
| `resolve(arbiter, case_id, reader_share_bps)` | arbiter | `Disputed` | `Paid`, `Refunded` or `Split` | Arbiter is neither party. Fee only on the reader's share |
| `cancel_case(case_id)` | facility | `Open` | `Refunded` | Full refund |
| `expire_open(case_id)` | anyone | `Open` | `Refunded` | After the claim deadline |
| `expire_claim(case_id)` | anyone | `Claimed` | `Open` | After the report deadline. Fresh claim window; counts against the reader |

Only `open_case` and `claim` stop while paused. Refunds, payouts, expiries and
rulings always work, so money is never stuck.

`Case.deadline` means claim by (`Open`), report by (`Claimed`) or review ends
(`Reported`); it is zero once disputed or settled.

Getters: `get_case(case_id)`, `get_offer(case_id)`, `case_count()`, `config()`,
`version()`.

Errors: `Unauthorized 1`, `InvalidFee 2`, `InvalidPrice 3`, `InvalidWindow 4`,
`NotFacility 5`, `InvalidModality 6`, `CaseNotFound 7`, `WrongStatus 8`,
`DeadlinePassed 9`, `NotEligible 10`, `NotOffered 11`, `ConflictOfInterest 12`,
`InvalidOffer 13`, `DeadlineNotReached 14`, `InvalidShare 15`.

Events (first topic is the name, second the `case_id`): `case_opened`,
`case_offered`, `case_claimed`, `report_submitted`, `case_paid`,
`case_cancelled`, `case_expired`, `claim_lapsed`, `case_disputed`,
`dispute_resolved`.

## Invariants

Checked by the property test in `contracts/cases/src/test/invariants.rs` after
every step of random call sequences:

1. The contract's token balance equals the sum of prices of all non terminal cases.
2. Tokens are conserved across the facility, readers, treasury and escrow.
3. An `Open` case never has a reader.
