# Contract reference

Status: milestone 0. Only admin, pause, upgrade and configuration exist so far.
The full interfaces are specified in the ScanBridge plan (sections 6.2 and 6.3)
and land in milestone 1.

## Shared (`scanbridge-shared`)

| Item | Values |
|---|---|
| Modality flags | `XRAY 1`, `ECG 2`, `ULTRASOUND 4`, `ECHO 8`, `CT 16`, `MRI 32`, `MAMMOGRAM 64`, `EEG 128` |
| Roles | `verifier`, `router`, `arbiter`, `cases` |
| `Urgency` | `Routine`, `Urgent`, `Stat` |
| `CaseStatus` | `Open`, `Claimed`, `Reported`, `Disputed`, `Paid`, `Refunded`, `Split` |

The backend and frontend mirror these values. Changing them is a breaking change.

## registry

| Function | Auth | Notes |
|---|---|---|
| `__constructor(admin)` | none | Sets the OpenZeppelin access control admin |
| `version() -> String` | none | Crate version |
| `pause(caller)`, `unpause(caller)`, `paused()` | admin | OpenZeppelin pausable |
| `upgrade(new_wasm_hash, operator)` | admin | OpenZeppelin upgradeable |
| Access control functions (`grant_role`, `revoke_role`, `has_role`, `get_admin`, two step admin transfer, ...) | as defined by OpenZeppelin | |

Errors: `Unauthorized = 1`.

## cases

| Function | Auth | Notes |
|---|---|---|
| `__constructor(admin, registry, token, treasury, fee_bps)` | none | Rejects `fee_bps` above 2000 (20%) |
| `config() -> Config` | none | Registry, token, treasury, fee |
| `set_fee(caller, fee_bps)` | admin | Same 20% cap |
| `set_treasury(caller, treasury)` | admin | |
| `version() -> String` | none | Crate version |
| `pause`, `unpause`, `paused`, `upgrade`, access control | admin | As in registry |

Errors: `Unauthorized = 1`, `InvalidFee = 2`.
