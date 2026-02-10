.PHONY: build release install uninstall test check fmt lint clean help

# Default target
all: build

## Build & Release
build:                ## Build in debug mode
	cargo build

release:              ## Build in release mode
	cargo build --release

## Install & Uninstall
install: release      ## Install binary to ~/.cargo/bin
	cargo install --path .

uninstall:            ## Uninstall binary
	cargo uninstall spec

## Quality
test:                 ## Run all tests
	cargo test

check:                ## Type-check without building
	cargo check

fmt:                  ## Format code
	cargo fmt

lint:                 ## Run clippy linter
	cargo clippy -- -D warnings

## Misc
clean:                ## Remove build artifacts
	cargo clean

help:                 ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*##' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*## "}; {printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2}'
