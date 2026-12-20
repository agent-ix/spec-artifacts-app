---
id: NFR-001
title: "Schema projection is reproducible and offline"
type: NFR
quality_attribute: maintainability
relationships:
  - target: "ix://agent-ix/spec-artifacts-app/FR-002"
    type: "constrains"
  - target: "ix://agent-ix/spec-artifacts-app/FR-003"
    type: "constrains"
  - target: "ix://agent-ix/spec-artifacts-app/FR-005"
    type: "constrains"
---
# NFR-001: Schema projection is reproducible and offline

## Statement

The module SHALL reproduce its emitted schema bundle byte-for-byte from the
committed TypeSpec source and lockfile on any machine that satisfies the
toolchain and npm-configuration preconditions of Scope, and SHALL resolve every
`$ref` of that bundle with no network read.

## Scope

- Applies to: `make schemas`, `make schemas-check`, and every `$ref` resolution the test suite performs.
- Operational context: a clean clone with `npm ci` (`make install`) and
  `npm ci --prefix tools` (`make modules`), which installs the pinned Quire CLI;
  the only network access is the package install itself.
- Toolchain preconditions: Node 20 or later and a Rust toolchain for
  `cargo test`. There is no Python.
- npm-configuration precondition: none. `@agent-ix/semantic-core` 0.4.5
  resolves from public npm (`registry.npmjs.org`), and the repository carries no
  `.npmrc` (FR-002-CON-3). Until 2026-12-20 the pinned 0.3.2 resolved only from
  GitHub Packages, so a machine whose npm configuration did not route the
  `@agent-ix` scope could not reproduce the bundle.
- Engine floor: the tests run against the Quire CLI pinned in
  `tools/package.json` and fail rather than skip when it is absent.
- Line endings: the repository pins LF via `.gitattributes`, so the emitted
  bundle is checkout-independent.

## Rationale

If the projection drifted with the machine that produced it, every consumer would
see a different bundle for the same source. Offline resolution is the
FR-073-CON-1 boundary quoin and quire both enforce.

## Measurement and Evaluation

| Metric | Target | Threshold | Method |
|--------|--------|-----------|--------|
| Byte differences between two consecutive `make schemas` runs on one tree | 0 files | 0 files | Test (two `make schemas` runs compared byte-for-byte) |
| Wall time of `make schemas-check` | 10 s | 30 s | Test (performance benchmark: `time make schemas-check`) |

## Verification

A test regenerates the bundle into a scratch directory and compares every file to
the committed one.

## Acceptance Criteria

<!-- This NFR is measurable, so the Measurement table above carries the
     obligations. The criteria below exist because each metric needs an
     addressable id for the Test Matrix to trace to and for `quire coverage` to
     bind a test symbol against; each row restates one metric's pass condition
     and nothing else. -->

| ID | Criteria | Verification |
|----|----------|--------------|
| NFR-001-AC-1 | Two consecutive `make schemas` runs on one tree leave `spec_artifacts_app/schemas` and `spec_artifacts_app/manifest.yaml` byte-identical — `git status --porcelain` over both reports zero files. | Test (TC-030) |
| NFR-001-AC-4 | `make schemas-check` completes within 30 s. | Test (TC-033) |

## Dependencies

- **Upstream**: [FR-002](../functional/FR-002-semantic-data-schemas.md), [FR-003](../functional/FR-003-semantic-manifest-contract.md), [FR-005](../functional/FR-005-executable-skeletons.md)
- **Downstream**: the release gauntlet of this module
