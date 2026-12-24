---
id: FR-005
title: "Templates are executable typed fixtures with negative counterparts"
type: FR
relationships:
  - target: "ix://agent-ix/spec-artifacts-app/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-artifacts-app/FR-002"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-071"
    type: "implements"
  - target: "ix://agent-ix/quoin/FR-072"
    type: "implements"
---
# FR-005: Templates are executable typed fixtures with negative counterparts

## Description

The module SHALL ship, for each declared artifact type, an authoring template
that is a conformant fixture: it validates against the artifact type's
`body_extraction` locators, maps to a record under
[FR-004](./FR-004-markdown-mappings-and-imports.md), and that record validates
against the artifact type's emitted schema.

Each template SHALL author its typed declarations in the typed `## Properties`
table form (`Field | Type | Multiplicity | Constraints`) as the default, with a
a `sysml`-tagged fence shown as the alternate form of the same declarations in
a separate file, and its clauses as `ocl`-tagged fences under `## Invariants`.

The module SHALL ship, for each rule a template demonstrates, a negative
counterpart fixture that violates exactly that rule and declares in its
frontmatter what it expects to be refused and why.

## Inputs

- The artifact types declared by `spec_artifacts_app/manifest.yaml`
  (`ApplicationSpec`).
- The semantic-core `FieldDecl` and `ClauseRef` grammar the `## Properties` and
  `## Invariants` forms lower to.
- The quoin `Properties` / `Invariants` conventions (quoin FR-071, FR-072).

## Outputs

- `spec_artifacts_app/templates/application-spec.md`, the typed-table form.
- `spec_artifacts_app/templates/application-spec.sysml.md`, the alternate
  `sysml`-fence form of the same declarations.
- `body_extraction` locators on the artifact type: `title` (H1) and `purpose`
  (`## Purpose`) required, and `scope`, `system_overview`, `structure`,
  `properties_table`, `properties_fence`, `requirements_table`, `invariants`,
  `boundaries_table`, `capabilities_table`, `actors_table`, `interfaces_table`,
  `data_dependencies_table`, and `rendering_requirements_table` optional.
- Negative cases under `tests/fixtures/invalid/<case>/`, each holding the
  document it changes and an `expected-diagnostic.txt` naming the diagnostics
  `quire validate --okf --strict` must raise; and the clause and Properties
  defects `quire extract --semantic` must refuse, authored as mutations of the
  template in `tests/records.rs`.
- `spec/spec.md` extended to author the sections that apply to it — every one
  the template demonstrates except `## UI Rendering Requirements`, which this
  Module omits because it renders nothing. Its omission is the demonstration:
  an optional section a document has no use for is absent, not an empty table.

## Behavior

- Every added locator SHALL be `required: false` except `title` and `purpose`,
  which the existing document already carries, so that an application spec valid
  before this change stays valid after it.
- Each template SHALL carry frontmatter satisfying its artifact type's
  `frontmatter_schema_ref`, including `id` matching `^[A-Z]{2,4}-[0-9]+$` and
  `type` equal to the artifact-type name.
- Each template's `## Properties` table SHALL use the header row
  `Field | Type | Multiplicity | Constraints` exactly, and each domain table
  (`## Capabilities`, `## Actors`, `## Interfaces`, `## Data Dependencies`,
  `## UI Rendering Requirements`, `## Requirements`, `## Boundaries`) SHALL use
  the header row the locator's `assert.columns` declares.
- Each template SHALL carry at least one `### <clauseId>` heading under
  `## Invariants`, each owning exactly one `ocl`-tagged fence.
- The `sysml`-fence template SHALL declare the same fields as its typed-table
  counterpart, in the same order, so that the two forms are provably alternates.
- One artifact SHALL carry one form; the alternate is a separate file, never a
  second block in the same artifact.
- Each negative case SHALL name, in `expected-diagnostic.txt` or beside its
  mutation, the diagnostic it is authored to provoke, and SHALL violate exactly
  that one rule.
- If a negative fixture is accepted by the check it names, then the suite SHALL
  fail naming the fixture and the expectation, because a negative fixture that
  passes is a gate that is not gating.
- The template set and the locator set SHALL agree in both directions: every
  asserted heading exists in the template at the asserted level, every asserted
  table's header row is present in the template, and every level-2 heading of the
  template is either asserted or declared prose-only in `mappings.yaml`.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-005-CON-2 | A negative fixture SHALL violate exactly one rule, so that a refusal identifies the rule. | Integrity | Test (TC-026) |
| FR-005-CON-3 | The module SHALL ship no `.md.j2` render template and no `template_ref`; the Markdown files under `templates/` are the authoring source. | Scope | Analysis (TC-027) |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-005-AC-1 | Each declared artifact type ships a template under `spec_artifacts_app/templates/` whose headings and table header rows match its `body_extraction` asserts in both directions, and every template passes `quire validate` for its artifact type with no error. | Test (TC-028) |
| FR-005-AC-2 | The `application-spec.sysml.md` template declares the same field set, in the same order, as the typed `## Properties` table of `application-spec.md`, and `quire extract --semantic` yields the same `fields` from both, with `fieldsForm` `table` and `fence`. | Test (TC-029) |
| FR-005-AC-3 | Each template carries at least one `### <clauseId>` heading under `## Invariants` owning exactly one `ocl`-tagged fence, and `quire extract --semantic` of it yields one `ClauseRef` per heading. | Test (TC-019) |
| FR-005-AC-4 | Each negative case is refused by the check it names (`quire validate --okf --strict` for a case under `tests/fixtures/invalid/`, `quire extract --semantic` for a clause or Properties defect), and the refusal carries the named diagnostic; a negative case that is accepted fails the suite naming the case and the expectation. | Test (TC-026) |
| FR-005-AC-6 | The module ships no file matching `*.md.j2` and no `template_ref` key anywhere in `manifest.yaml`. | Analysis (TC-027) |
| FR-005-AC-7 | The negative fixture set covers, one fixture each: a missing required section, a typed table with a wrong column header, a row id with the wrong prefix, a row id repeated in one table, a section carrying both a typed table and a `sysml` fence, an `ImportedTypeRef` naming an undeclared module, a `### <clauseId>` heading owning two fences, and an `ocl` fence owned by no `###` heading. Since 2026-12-20 the two cases only the removed reference mapping refused (a row id repeated in one table, an `ImportedTypeRef` naming an undeclared module) are not exercised, because no Quire command observes them. | Test (TC-026) |

## Dependencies

- **Upstream**: [US-001](../usecase/US-001-consume-application-artifacts-as-records.md), quoin FR-071/FR-072 (the `Properties` and `Invariants` forms), quire-rs FR-032 (`quire validate`)
- **Downstream**: [FR-002](./FR-002-semantic-data-schemas.md) (types what these locators extract), [FR-004](./FR-004-markdown-mappings-and-imports.md) (maps them), [IT-002](../integration/IT-002-module-load-and-extraction-roundtrip.md), agent-ix/quire-contract-ir#52

This requirement is the head of the chain: it authors the Markdown forms and the
locators, FR-002 types them, FR-003 binds them, FR-004 maps them. It depends on
none of the three.
