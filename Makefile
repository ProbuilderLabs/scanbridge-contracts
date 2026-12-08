.PHONY: build test budget fmt fmt-check lint check clean deploy-testnet

build:
	stellar contract build

test:
	cargo test

# Resource budgets, measured against the release WASM
budget: build
	cargo test -p scanbridge-cases budget -- --ignored --nocapture

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

lint:
	cargo clippy --all-targets -- -D warnings

check: fmt-check lint test budget

clean:
	cargo clean

# Needs ADMIN and STELLAR_ACCOUNT, see scripts/deploy.sh
deploy-testnet: build
	./scripts/deploy.sh testnet
