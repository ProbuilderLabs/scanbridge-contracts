# ScanBridge contracts

[![CI](https://github.com/ProbuilderLabs/scanbridge-contracts/actions/workflows/ci.yml/badge.svg)](https://github.com/ProbuilderLabs/scanbridge-contracts/actions/workflows/ci.yml)
[![Live demo](https://img.shields.io/badge/demo-live-0F766E.svg)](https://scanbridge-frontend.vercel.app)
[![License: Apache 2.0](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)
[![Stellar testnet](https://img.shields.io/badge/Stellar-testnet-7D00FF.svg)](#deployments)
[![soroban-sdk 28](https://img.shields.io/badge/soroban--sdk-28.0.0-orange.svg)](https://crates.io/crates/soroban-sdk)
[![OpenZeppelin 0.8](https://img.shields.io/badge/OpenZeppelin%20Stellar-0.8.0-4E5EE4.svg)](https://github.com/OpenZeppelin/stellar-contracts)

Soroban smart contracts for **ScanBridge**: the specialist registry and the
USDC escrow behind every case. A facility pays into escrow when it sends a
scan, a verified specialist claims and reports it, and the contract pays them
the moment the report is accepted.

**Live demo:** [scanbridge-frontend.vercel.app](https://scanbridge-frontend.vercel.app)
on Stellar testnet, backed by the API at
[scanbridge-api.onrender.com](https://scanbridge-api.onrender.com/readyz).

| Repo                                                                           | What it holds                                         |
| ------------------------------------------------------------------------------ | ----------------------------------------------------- |
| **scanbridge-contracts** (this repo)                                           | Registry and case escrow contracts (Rust, Soroban)    |
| [scanbridge-backend](https://github.com/ProbuilderLabs/scanbridge-backend)     | API, indexer and the agents that run the network      |
| [scanbridge-frontend](https://github.com/ProbuilderLabs/scanbridge-frontend)   | Facility portal, reader workstation, public site      |

## Contents

- [Why ScanBridge](#why-scanbridge)
- [What the contracts do](#what-the-contracts-do)
- [How a case moves](#how-a-case-moves)
- [Deployments](#deployments)
- [Tech stack](#tech-stack)
- [Repository layout](#repository-layout)
- [Getting started](#getting-started)
- [Testing](#testing)
- [TypeScript package](#typescript-package)
- [Documentation](#documentation)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [Security](#security)
- [License](#license)

## Why ScanBridge

Hospitals across Nigeria and the rest of Africa now own X-ray, ECG and
ultrasound machines, but the specialists who read the results are scarce and
many have emigrated. Scans wait days for a report. Thousands of specialists
abroad could read them in minutes, yet there is no trusted way to connect them
to facilities, and paying small amounts across borders is slow and expensive.

ScanBridge fixes the trust and the payment on Stellar: a public registry of
verified specialists with a track record nobody can edit quietly, and an
escrow that pays in USDC within seconds of a report being accepted.

## What the contracts do

**registry**

- Specialists register with an encryption key and are verified for specific
  modalities (X-ray, ECG, ultrasound and more), license jurisdictions and a
  license expiry.
- Facilities register and are verified before they can open cases.
- Every case outcome (completed, claim lapsed, dispute won or lost) is written
  to the specialist's public track record by the cases contract.
- Verifiers can suspend a specialist or facility at once.

**cases**

- A verified facility opens a case and its USDC moves into escrow.
- The router agent can shortlist up to 10 specialists for first refusal.
- An eligible specialist claims the case, reports it, and the report hash is
  stored onchain.
- The facility accepts, disputes, or lets the review window run out. The
  specialist is paid and the platform fee goes to the treasury.
- An independent arbiter can split a disputed case in any proportion.
- Every deadline (unclaimed, unreported, unreviewed) can be enforced by
  **anyone**, so funds can never be trapped, even if ScanBridge goes offline.

**shared**: modality flags, roles, urgency, status and outcome types used by
both contracts and mirrored by the backend and frontend.

Scans, reports and patient details never go onchain. The contracts hold
hashes, money, deadlines and reputation only.

## How a case moves

```mermaid
stateDiagram-v2
  [*] --> Open: open_case (USDC into escrow)
  Open --> Claimed: claim
  Open --> Refunded: cancel_case or expire_open
  Claimed --> Open: expire_claim
  Claimed --> Reported: submit_report
  Reported --> Paid: accept or finalize
  Reported --> Disputed: dispute
  Disputed --> Paid: resolve (all to reader)
  Disputed --> Refunded: resolve (all to facility)
  Disputed --> Split: resolve (shared)
  Paid --> [*]
  Refunded --> [*]
  Split --> [*]
```

The fee is taken only when the specialist is paid, and on a split only from
their share. Refunds are always in full. See [ARCHITECTURE.md](ARCHITECTURE.md)
for roles, money rules and the trust model.

## Deployments

| Network | registry                                                                                                                                   | cases                                                                                                                                      | Token                                     |
| ------- | ------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------- |
| testnet | [`CBGYJ4IZ...SEB5VXSW`](https://stellar.expert/explorer/testnet/contract/CBGYJ4IZRCXSBH37LJGBG5SCCXYIUEZ2DSOG3YYSZNLOZIGSSEB5VXSW) | [`CCGMK2WT...JFBU5DSE`](https://stellar.expert/explorer/testnet/contract/CCGMK2WTKCU5NJB4X4UU6XI2KYLOTNDJCPKIXPDJV6GEQGOJJFBU5DSE) | Circle USDC (`CBIELTK6...MXQDAMA`) |
| mainnet | not deployed                                                                                                                               | not deployed                                                                                                                               |                                           |

Full addresses and the commit they were built from are in
[deployments/testnet.json](deployments/testnet.json). Contract IDs are always
read from `deployments/` or the [TypeScript package](#typescript-package),
never copied by hand. On testnet the admin and treasury are one deployer key;
mainnet will use a multisig.

A full case has run through the testnet contracts end to end with the
backend's agents and indexer, from upload to the specialist's payout.

## Tech stack

| Area                    | Choice                                                                      |
| ----------------------- | --------------------------------------------------------------------------- |
| Language                | Rust (toolchain pinned in `rust-toolchain.toml`)                            |
| Contract SDK            | soroban-sdk 28.0.0 (move to 30 together with OpenZeppelin 0.9)              |
| Roles, pausing, upgrade | OpenZeppelin Stellar Contracts 0.8.0 (`stellar-access`, `stellar-contract-utils`) |
| Payment token           | Circle USDC through its Stellar Asset Contract (7 decimals)                 |
| Network                 | Stellar Protocol 30                                                         |
| Tooling                 | Stellar CLI 25.2 or newer, `proptest`, shellcheck                           |
| TypeScript clients      | Generated with `@stellar/stellar-sdk` 17                                    |

## Repository layout

```
contracts/
  registry/        specialists, facilities, verification, track record
  cases/           case lifecycle and USDC escrow
    src/test/      unit, event, property and budget tests
  shared/          types both contracts and the other repos rely on
deployments/       contract IDs per network, written by scripts/deploy.sh
docs/CONTRACTS.md  every function, role, error and event
js/                npm package: typed clients and deployed addresses
scripts/
  deploy.sh        deploy both contracts and wire their roles
  seed-testnet.sh  demo facility, reader and router identities on testnet
  e2e-local.sh     a paid and a cancelled case on a local network
  bindings.sh      regenerate js/src/generated
```

## Getting started

### Prerequisites

- Rust through rustup (the toolchain in `rust-toolchain.toml` installs itself)
- [Stellar CLI](https://developers.stellar.org/docs/tools/cli) 25.2 or newer
- Docker, for the local network test
- Node 20 or newer and pnpm 10, only for the TypeScript package

### Build and test

```bash
make build    # WASM into target/wasm32v1-none/release
make test     # unit, event and property tests
make check    # everything CI runs on the contracts
```

### Deploy

```bash
stellar contract build
ADMIN=G... STELLAR_ACCOUNT=<admin identity> ./scripts/deploy.sh testnet
```

The script deploys both contracts, grants the cases contract its role on the
registry and writes `deployments/testnet.json`. Fee, minimum price, review
window and treasury can be set through environment variables listed at the
top of the script.

### Try a case on testnet

```bash
ADMIN_IDENTITY=<deployer identity> ./scripts/seed-testnet.sh
```

This creates a facility, a reader and a router agent as stellar CLI
identities, grants roles, verifies both accounts and adds the USDC trustlines
a payout needs. It is safe to run again. Then send the facility testnet USDC
from [Circle's faucet](https://faucet.circle.com) and follow the end to end
guide in the backend README.

## Testing

| Command          | What it checks                                                                         |
| ---------------- | -------------------------------------------------------------------------------------- |
| `make test`      | Every function, error and auth path, event payloads, and a property test that escrow always equals the sum of open cases |
| `make budget`    | CPU and memory of every case call, measured on the release WASM against fixed ceilings |
| `make e2e-local` | Deploys to a local network, runs a paid and a cancelled case, checks balances over RPC |
| `make lint`      | Clippy with warnings as errors                                                         |

`make e2e-local` needs a local network running first:

```bash
docker run --rm -p 8000:8000 stellar/quickstart --local
```

CI runs all of it on every push and pull request, plus shellcheck on the
scripts and a check that the generated TypeScript clients match the
contracts. The heaviest call today uses about 2.2M of the network's 400M
instruction limit.

## TypeScript package

[`js/`](js) is the npm package `@probuilderlabs/scanbridge-contracts`: typed
clients for both contracts and the deployed addresses.

```ts
import { CasesClient, deployments } from "@probuilderlabs/scanbridge-contracts";
import { CasesError } from "@probuilderlabs/scanbridge-contracts/cases";

const cases = new CasesClient({
  contractId: deployments.testnet.cases,
  networkPassphrase: "Test SDF Network ; September 2015",
  rpcUrl: "https://soroban-testnet.stellar.org",
});
```

After changing a contract or deploying, regenerate and check it:

```bash
stellar contract build
pnpm --dir js install
./scripts/bindings.sh
pnpm --dir js build && pnpm --dir js test
```

Never edit `js/src/generated` by hand; CI fails if it is out of date. A
breaking contract change means a major version of the package. The package
is not published to npm yet.

## Documentation

| Document                               | What it covers                                                  |
| -------------------------------------- | --------------------------------------------------------------- |
| [ARCHITECTURE.md](ARCHITECTURE.md)     | Components, roles, money flow, trust model, design decisions    |
| [docs/CONTRACTS.md](docs/CONTRACTS.md) | Every function with its auth, every error code and event        |
| [CONTRIBUTING.md](CONTRIBUTING.md)     | Setup, picking an issue, rules for contract code                |
| [SECURITY.md](SECURITY.md)             | How to report a vulnerability                                   |

## Roadmap

| Milestone | Scope                                                                              | Status                          |
| --------- | ---------------------------------------------------------------------------------- | ------------------------------- |
| 1         | Registry, full case lifecycle with disputes, property tests, testnet               | Done                            |
| 2         | Thin end to end slice with the backend and frontend, X-ray only                    | Contracts done, app in progress |
| 3         | Facility smart accounts with an agent budget, `case_guard` policy                  | Next                            |
| 4         | Blind second reads; open issues for a dispute bond and per modality minimum prices | Planned                         |
| Later     | External audit, multisig admin behind a timelock, mainnet                          | Planned                         |

## Contributing

Contributions are welcome, including through
[Drips Wave](https://www.drips.network/wave). Read
[CONTRIBUTING.md](CONTRIBUTING.md) first. Issues carry a complexity tier and
acceptance criteria, and `make check` must pass before a pull request.

## Security

Please report vulnerabilities privately as described in
[SECURITY.md](SECURITY.md), not in a public issue. Everything runs on testnet
with test funds; never use real patient data.

## License

[Apache 2.0](LICENSE)
