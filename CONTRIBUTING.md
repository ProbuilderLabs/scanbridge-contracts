# Contributing

Thanks for helping. This repo holds the ScanBridge Soroban contracts.

## Setup

1. Install Rust with rustup. The toolchain in `rust-toolchain.toml` installs automatically.
2. Install the Stellar CLI, version 25.2 or newer (`cargo install --locked stellar-cli`).
3. Run `make check`. It must pass before you open a pull request.

## Picking an issue

- Comment on the issue before starting so two people do not do the same work.
- Issues have a complexity tier (Trivial, Medium, High) and acceptance criteria.
  Meet every criterion; reviewers check them one by one.

## Rules for contract code

- Every new function needs tests for the happy path, every error, and auth.
- Use `require_auth` on the address that is spending or acting, and check roles
  with OpenZeppelin access control.
- Checked arithmetic only. No `unwrap` on user controlled values.
- New errors are appended to the error enum; never renumber existing ones.
- Changes to `shared` are breaking for the backend and frontend. Say so in the PR.

## Commits and pull requests

- Conventional Commits: `feat: add claim deadline`, `fix: reject zero price`, `test: cover dispute window`.
- One topic per pull request. Fill in the template.
- Never commit secret keys, `.env` files or real patient data.
