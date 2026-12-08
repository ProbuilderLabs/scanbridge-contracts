.PHONY: build test fmt fmt-check lint check clean deploy-testnet

build:
	stellar contract build

test:
	cargo test

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

lint:
	cargo clippy --all-targets -- -D warnings

check: fmt-check lint test build

clean:
	cargo clean

# Needs ADMIN and STELLAR_ACCOUNT, see scripts/deploy.sh
deploy-testnet: build
	./scripts/deploy.sh testnet
