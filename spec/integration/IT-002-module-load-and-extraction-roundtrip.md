---
id: IT-002
title: "Module load and semantic extraction roundtrip against the Quire engine"
type: IT
relationships:
  - target: "ix://agent-ix/spec-artifacts-app/FR-003"
    type: "verifies"
  - target: "ix://agent-ix/spec-artifacts-app/FR-005"
    type: "verifies"
---
# IT-002: Module load and semantic extraction roundtrip

## Objective

Verify the integration boundary between this Module and the Quire engine: with
the `semantic` block and the reference-form `data_schema` values present, the
engine loads the Module with every declared artifact type, validates each shipped
template, and extracts a semantic record from it. This exercises
[FR-003](../functional/FR-003-semantic-manifest-contract.md) AC-3 and
[FR-005](../functional/FR-005-executable-templates.md) AC-1.

## Target Integration

The system under test is the Quire engine consuming this Module. The integration
exercised is the Quire CLI loading the Module beside `spec-artifacts-iso`:
`quire validate` and `quire extract --semantic` over each shipped template, so that the Module's `body_extraction` asserts and its `semantic` block
drive load, validation, and extraction from one declaration.

## Preconditions

The Quire CLI pinned in `tools/package.json` is installed (`make modules`),
and this Module's `spec_artifacts_app/` source tree — manifest, schemas, templates,
mappings — is present. When the CLI is absent the rows **fail**; they never
skip, because a skipped row is not coverage.

## Inputs

The Module source tree; each shipped template under
`spec_artifacts_app/templates/`; the negative cases under
`tests/fixtures/invalid/` and in `tests/records.rs`; and the legacy form of the
manifest, carrying neither the `semantic` block nor any `data_schema`, which the
suite builds from the shipped manifest.

## Test Procedure

Each step performs one discrete action and has its own success criterion.

1. Load the Module with `quire validate --module` beside `spec-artifacts-iso`.
   - IT-002-SC-01: the Module loads with every artifact type the manifest
     declares registered.
2. Run `quire validate` over each shipped template.
   - IT-002-SC-02: it exits zero with no error for every template.
3. Run `quire extract --semantic` over each shipped template and inspect the returned
   record.
   - IT-002-SC-03: a record is returned for every template, and the Module's
     reference-form `data_schema` is reported verbatim rather than resolved into
     a stored snapshot (filament-core-service#23).
4. Load the legacy form of the manifest, which carries neither the `semantic`
   block nor any `data_schema`.
   - IT-002-SC-04: every template still validates, so adding the block
     breaks no consumer that ignores it.
6. Run `quire validate --okf --strict` and `quire extract --semantic` over each
   negative case.
   - IT-002-SC-06: each case is refused by the check it names, and no case is
     accepted.

## Expected Results

The Module loads with every declared artifact type; every template validates and
extracts; the legacy form of the manifest validates every template; every
negative case is refused by the check it names.

## Metadata

- Priority: High
- Target Integration: Quire engine module loader, validator, and semantic
  extraction surface
- Automation: Automated

## Acceptance Criteria

| ID | Criteria |
|----|----------|
| IT-002-AC-1 | Steps 1-4 pass with the `semantic` block and the `data_schema` references present |
| IT-002-AC-3 | Step 6 refuses every negative case by the check it names |

## Dependencies

**Upstream**: [FR-003](../functional/FR-003-semantic-manifest-contract.md) and
[FR-005](../functional/FR-005-executable-templates.md), whose criteria this test
discharges at the engine boundary. **Downstream**: none.

## Traceability

This integration test verifies the manifest semantic contract and the executable
templates, and exercises the stakeholder need for application composite specs
that consumers can read consistently.
