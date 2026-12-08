# ScanBridge contracts

Soroban smart contracts for **ScanBridge**, an open network that gets medical
scans and tracings (X-ray, ECG, then ultrasound, echo, CT, MRI) read by verified
specialists anywhere in the world. Agents handle intake, matching and follow up;
Stellar handles escrow, instant cross border payouts and the public record of
who read what.

| Repo | What it holds |
|---|---|
| **scanbridge-contracts** (this repo) | Registry and case escrow contracts (Rust, Soroban) |
| [scanbridge-backend](https://github.com/ProbuilderLabs/scanbridge-backend) | API, agents, indexer |
| [scanbridge-frontend](https://github.com/ProbuilderLabs/scanbridge-frontend) | Facility portal, reader workstation, public site |

## Status

Milestone 1: the registry (readers, facilities, eligibility, reputation) and
the full case lifecycle (escrow, shortlists, claims, reports, payouts, expiry,
disputes) are built and tested, including a property test on the escrow
balance. Both contracts are deployed on testnet, and a full case has run
through them end to end with the backend's agents and indexer.

## Contracts

- **registry**: verified specialists (modalities, license jurisdictions, expiry),
  verified facilities, and each specialist's track record.
- **cases**: a case is opened and funded in USDC, claimed by an eligible
  specialist, reported, then paid out or refunded. Every deadline function is
  public, so funds can never be trapped even if the platform goes offline.
- **shared**: modality flags, roles, urgency and status types used by both.

Admin, roles, pausing and upgrades use the audited
[OpenZeppelin Stellar Contracts](https://github.com/OpenZeppelin/stellar-contracts) 0.8.

See [docs/CONTRACTS.md](docs/CONTRACTS.md) for every function and error, and
[ARCHITECTURE.md](ARCHITECTURE.md) for how the pieces fit.

## Deployments

| Network | registry | cases |
|---|---|---|
| testnet | [`CBGYJ4IZ...SEB5VXSW`](https://stellar.expert/explorer/testnet/contract/CBGYJ4IZRCXSBH37LJGBG5SCCXYIUEZ2DSOG3YYSZNLOZIGSSEB5VXSW) | [`CCGMK2WT...JFBU5DSE`](https://stellar.expert/explorer/testnet/contract/CCGMK2WTKCU5NJB4X4UU6XI2KYLOTNDJCPKIXPDJV6GEQGOJJFBU5DSE) |

Full addresses, the token and the commit they were built from are in
[deployments/testnet.json](deployments/testnet.json). On testnet the admin and
treasury are a single deployer key; mainnet will use a multisig.

Contract IDs are always read from [`deployments/`](deployments), never copied by hand.

## TypeScript package

[`js/`](js) is the npm package `@probuilderlabs/scanbridge-contracts`: typed
clients for both contracts and the deployed addresses, for the backend and
frontend to depend on.

```ts
import { CasesClient, deployments } from "@probuilderlabs/scanbridge-contracts";
import { CasesError } from "@probuilderlabs/scanbridge-contracts/cases";

const cases = new CasesClient({
  contractId: deployments.testnet.cases,
  networkPassphrase: "Test SDF Network ; September 2015",
  rpcUrl: "https://soroban-testnet.stellar.org",
});
```

The clients in `js/src/generated` come from the release WASM through the
binding generator in `@stellar/stellar-sdk`, and the addresses from
`deployments/`. After changing a contract or deploying, regenerate them:

```bash
stellar contract build
pnpm --dir js install
./scripts/bindings.sh
pnpm --dir js build && pnpm --dir js test
```

CI fails if the committed files are out of date. A breaking contract change
means a major version of the package.

To try a full case on testnet, `ADMIN_IDENTITY=<deployer identity>
./scripts/seed-testnet.sh` creates a facility, a reader and a router agent as
stellar CLI identities, grants the router and verifier roles, registers and
verifies both accounts, and adds the USDC trustlines the payout needs. It can
be run again safely. The facility then needs testnet USDC, for example from
[Circle's faucet](https://faucet.circle.com).

## Quick start

Requirements: Rust (the version in `rust-toolchain.toml` installs itself through
rustup) and [Stellar CLI](https://developers.stellar.org/docs/tools/cli) 25.2 or newer.

```bash
make test     # unit tests
make lint     # clippy, warnings are errors
make build    # WASM into target/wasm32v1-none/release
make budget   # CPU and memory per call, measured on the release WASM
make e2e-local # a paid and a cancelled case on a local network
make check    # everything CI runs
```

`make e2e-local` needs a local network first:

```bash
docker run --rm -p 8000:8000 stellar/quickstart --local
```

It deploys both contracts with a test USDC, runs one case through to payout
and cancels another, and checks every balance through RPC. CI runs it on each
push.

## Versions

| Tool | Version |
|---|---|
| soroban-sdk | 28.0.0 (pinned to match OpenZeppelin 0.8; move to 30 with OpenZeppelin 0.9) |
| OpenZeppelin Stellar Contracts | 0.8.0 |
| Network | Stellar Protocol 30 |

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md). Issues labelled for Drips Wave have
clear acceptance criteria and a complexity tier.

## License

[Apache 2.0](LICENSE)
