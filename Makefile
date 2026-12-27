# =============================================================================
# spec-artifacts-app
# =============================================================================
# The types are defined once, in typespec/main.tsp, and emitted to JSON Schema
# by the official TypeSpec emitter. The tests are Rust: `cargo test` runs the
# Quire CLI over the fixture corpus. Node is used only to run the emitter and
# to install the pinned Quire CLI and upstream modules from npm.
# =============================================================================

CARGO ?= cargo

# Native declaration packages are checked and packaged from the local tree.
FCD_REV := ced6fc616ac2394c6494105d583f9f4e2d4e3c92
FCD_REPOSITORY ?= https://github.com/agent-ix/filament-core-data.git
FCD_DIR := tools/native
NATIVE_BIN := tools/native-bin
MODULE_PACKAGE := $(NATIVE_BIN)/bin/module-package
NATIVE_WORK := dist/native-work
NATIVE_OUT := dist/native

.PHONY: help
help:
	@echo "make install        - npm ci: the pinned TypeSpec compiler, emitter and semantic-core"
	@echo "make schemas        - emit spec_artifacts_app/schemas/ from typespec/main.tsp"
	@echo "make schemas-check  - fail when the committed schemas differ from the source"
	@echo "make semantic-install - same as make install"
	@echo "make modules        - install the pinned Quire CLI and upstream modules into tools/"
	@echo "make test           - cargo test: strict Quire validation of the fixture corpus"
	@echo "make lint           - schemas-check, cargo fmt --check and clippy"
	@echo "make format         - cargo fmt"
	@echo "make ci             - everything CI runs"
	@echo "make native-setup   - build the packing tool from filament-core-data at FCD_REV and install its tools"
	@echo "make native-lower   - check the native declarations and their samples"
	@echo "make native         - build and verify native packages from the working tree into dist/native/"
	@echo "make pack           - npm pack --dry-run"
	@echo "make clean          - remove installed tools and build output"

.PHONY: install semantic-install
install semantic-install:
	npm ci --ignore-scripts --no-audit --no-fund

.PHONY: schemas
schemas:
	node scripts/generate-schemas.mjs

.PHONY: schemas-check
schemas-check:
	node scripts/generate-schemas.mjs --check

.PHONY: modules
modules:
	npm ci --prefix tools --ignore-scripts --no-audit --no-fund

.PHONY: test
test:
	$(CARGO) test --locked

.PHONY: lint
lint: schemas-check
	$(CARGO) fmt --all --check
	$(CARGO) clippy --locked --all-targets -- -D warnings

.PHONY: format
format:
	$(CARGO) fmt --all

# The packing tool and the generator it runs. Needs Git and Rust only.
.PHONY: native-compiler
native-compiler:
	test -d $(FCD_DIR)/.git || git init --quiet $(FCD_DIR)
	git -C $(FCD_DIR) fetch --quiet --depth 1 $(FCD_REPOSITORY) $(FCD_REV)
	git -C $(FCD_DIR) checkout --quiet --detach $(FCD_REV)
	cd $(FCD_DIR) && CARGO_NET_OFFLINE=false CARGO_TARGET_DIR=target $(CARGO) install --locked \
		--path crates/semantic-compiler --root $(CURDIR)/$(NATIVE_BIN)

# Packing also needs the compiler's locked Node and Python tools, and the
# presence codec's crates.
.PHONY: native-setup
native-setup: install modules native-compiler
	cd $(FCD_DIR) && pnpm install --frozen-lockfile
	cd $(FCD_DIR) && poetry env use python3.13 && poetry install
	cd $(FCD_DIR) && CARGO_NET_OFFLINE=false $(CARGO) fetch --locked --manifest-path crates/module-dataclass/Cargo.toml

.PHONY: native-lower
native-lower: install modules native-compiler
	$(MODULE_PACKAGE) check --repository . --module spec_artifacts_app

.PHONY: native-work
native-work:
	rm -rf $(NATIVE_WORK) $(NATIVE_OUT)
	mkdir -p $(NATIVE_WORK)/npm
	$(MODULE_PACKAGE) codec --out $(NATIVE_WORK)/codec

.PHONY: native
native: install modules native-work
	npm pack --pack-destination $(NATIVE_WORK)/npm
	$(MODULE_PACKAGE) build --repository . --archive $(NATIVE_WORK)/npm/*.tgz \
		--codec $(NATIVE_WORK)/codec/*.whl --out $(NATIVE_OUT)
	$(MODULE_PACKAGE) verify --repository . --archive $(NATIVE_WORK)/npm/*.tgz \
		--codec $(NATIVE_WORK)/codec/*.whl --bundle $(NATIVE_OUT)

.PHONY: ci
ci: install modules lint test

.PHONY: pack
pack:
	npm pack --dry-run

.PHONY: clean
clean:
	rm -rf node_modules tools/node_modules target dist $(FCD_DIR) $(NATIVE_BIN)
