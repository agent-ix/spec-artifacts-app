---
id: FR-003
title: "The manifest declares the semantic block, references each data schema, and declares its imports"
type: FR
relationships:
  - target: "ix://agent-ix/spec-artifacts-app/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-artifacts-app/FR-001"
    type: "depends_on"
  - target: "ix://agent-ix/spec-artifacts-app/FR-002"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-070"
    type: "implements"
  - target: "ix://agent-ix/quoin/FR-073"
    type: "implements"
---
# FR-003: The manifest declares the semantic block, references each data schema, and declares its imports

## Description

The module manifest (`spec_artifacts_app/manifest.yaml`) SHALL carry one
`semantic` block under the quoin FR-070 contract (`contract_version: 1.0.0`).

The manifest SHALL reference, on every artifact type
[FR-002](./FR-002-semantic-data-schemas.md) gives a model, the emitted schema by
module-relative path (`data_schema: { schema: schemas/<Model>.json }`).

The manifest SHALL declare, in `semantic.imports`, every module whose types this
module's artifacts reference, so that a missing import and a cross-module cycle
are both detectable from the manifest alone.

## Inputs

- `spec_artifacts_app/manifest.yaml` with its existing `archetypes`, `grammars`,
  `artifact_types`, `doc_kinds`, and `frontmatter_schema_ref` values.
- The emitted schemas of [FR-002](./FR-002-semantic-data-schemas.md) and the
  export-name to model map fixed there.
- The module-manifest schema of filament-core-service FR-035, as its owner
  applies it at activation and as `quoin` and `quire` apply it at install and
  load. This module names no revision of that schema and bundles no copy of it:
  a copy held here could only be validated against itself, so it would stay
  green after the real schema moved. The engines that read this manifest are
  the oracle for every criterion below.
- The quire engine the suite runs against: the Quire CLI (`@agent-ix/quire-cli`
  0.57.0) pinned in `tools/package.json` and installed by `make modules`. The
  tests **fail** rather than skip when the CLI is absent.
- The `spec-artifacts-iso` module the engine resolves the import to: the
  published npm package pinned in `tools/package.json` (0.30.0), passed to the
  engine by path and never taken from a machine's installed module root.

## Outputs

- The `semantic` block: `contract_version: 1.0.0`, `package: agent-ix/spec-artifacts-app`, `exports: [ApplicationSpec]`, `imports` naming `agent-ix/spec-artifacts-iso`, `import_types` listing the
  types this module's artifacts reference from it, `targets: [json-schema,
  markdown]`, `mappings: [frontmatter, section, typed-table, sysml-fence,
  ocl-clause, provenance]`, `compatibility_posture: additive`, and
  `legacy_forms: warning`.
- One `data_schema` reference per exported artifact type, beside its
  `frontmatter_schema_ref`, using the FR-002 map.
- A legacy form of this manifest, built by the test suite from the shipped
  manifest: the `semantic` block, the `version` and every `data_schema`
  removed, which CON-1 uses to prove the module still validates and loads for a consumer that
  predates the block. This is the compatibility fixture the ticket asks for.
- Dynamic-module fixtures (retired 2026-12-20): the synthesized import-graph
  manifests of AC-5 were built by the Python import-graph analysis, removed with
  the module's Python tooling.

## Behavior

- The `semantic` block SHALL carry exactly the nine keys listed in Outputs.
  `sweep_report` is absent because `legacy_forms` is `warning`: this module's own
  documents author no legacy `## Properties` form, so `warning` is the value that
  changes nothing, and promoting it to `error` is what would demand a
  `sweep_report`.
- The manifest SHALL carry no inline `data_schema` object on any artifact type;
  the reference form is the only form.
- The manifest SHALL NOT declare an artifact type, an export, or a doc kind for
  `master-requirements`. `spec-artifacts-iso` owns that type (it is the root
  document of the ISO spec); this module references it only through
  `composition.expected_artifacts` and `semantic.import_types`, spelled
  `master-requirements`. A type name has one owning module, so a reference to it
  resolves to one emitted schema whatever order modules load in
  (agent-ix/quoin#338, PLAT-214).
- The manifest SHALL add no new required key at the manifest root or on any
  artifact-type entry.
- If the manifest declares a `semantic` key outside the admitted set, a
  `package` that is not `<org>/<repo>`, or a `targets` value outside the
  registry, then quire SHALL refuse the manifest at load: the module's
  archetypes do not register. Refusal is observed at the consumer, which applies
  the FR-035 schema itself.
- An ambiguous `data_schema` on an *artifact* type — the reference form mixed
  with another key — is admitted upstream, because `ArtifactTypeEntry.data_schema`
  is typed `{type: object}` while only `ObjectTypeEntry.data_schema` carries the
  FR-073 `oneOf` (agent-ix/quoin#341). Closing that gap is the schema owner's;
  FR-003-CON-2 is this module's own obligation to carry no inline form.

Imports, cycles, and missing references:

- `semantic.imports` SHALL map each imported module reference
  (`^[a-z0-9][a-z0-9._-]*/[a-z0-9][a-z0-9._-]*$`) to that package's exact
  version, which is the only shape the FR-035 schema and the quire loader admit.
- The manifest SHALL NOT carry a per-package *type* list under
  `semantic.imports`; the contract has no place for one.
- The module SHALL declare, in the manifest under `semantic.import_types`, the
  types it references from each imported package; each must be among that
  package's exports, or the engine refuses the module with
  `semantic.unknown-import-type`. The module SHALL also carry at least one `$ref`
  in its own data schemas under each imported package's schema base, because the
  engine counts an import as used only through such a `$ref`; otherwise it
  reports `semantic.unused-import`. That `$ref` SHALL sit in a `$defs` entry that
  no property references, because the engine rewrites every `$ref` under an
  imported package into a schema that accepts anything, so on a property it
  would weaken that property.
- Retired (2026-12-20): the suite checks of `ImportedTypeRef` cells against
  `semantic.imports` and `semantic.import_types` (an undeclared module or type),
  of an over-declared import, of a self-import, and of import-graph cycles over
  synthesized dynamic-module fixtures were implemented by a Python import
  analysis removed with the module's Python tooling. No Quire command performs
  them; Quire reports `semantic.unknown-import-type` and
  `semantic.unused-import` at module load, and the suite checks those.

Evidence, not obligation:

- Adding the `semantic` block and the `data_schema` references breaks no consumer
  that ignores them: the legacy form of the manifest and the current manifest
  both load under quire and validate every skeleton (TC-034).
- The Quire CLI names what a module load refused (`module load failed:
  semantic.unknown-key`, `semantic.invalid-package`, `semantic.unknown-target`);
  FR-003-AC-6 claims the refusal and the suite also checks the name.
- Resolving a reference-form `data_schema` into a stored snapshot at activation
  is filament-core-service#23; until it lands the service stores the reference
  verbatim, which is what [IT-002](../integration/IT-002-module-load-and-extraction-roundtrip.md) asserts.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-003-CON-1 | The manifest SHALL add no new required key at the manifest root or on any artifact-type entry, so that a consumer that ignores the `semantic` block loads the module as before; the legacy form of the manifest loads under quire and validates every skeleton. | Compatibility | Test (TC-034) |
| FR-003-CON-2 | The manifest SHALL carry no inline `data_schema` object on any artifact type; the reference form is the only form. | Integrity | Test (TC-012) |
| FR-003-CON-3 | `semantic.imports` SHALL NOT name this module's own `package`. | Integrity | Test (TC-014) |
| FR-003-CON-4 | The manifest SHALL declare no artifact type, export, or doc kind named `master-requirements` or `MasterRequirements`; the type is owned by `spec-artifacts-iso`. | Integrity | Test (TC-045) |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-003-AC-1 | The `semantic` block's key set equals exactly `{contract_version, package, exports, imports, import_types, targets, mappings, compatibility_posture, legacy_forms}` with the values of Outputs, and the manifest carrying it loads under quire with every declared artifact type registered. | Test (TC-011, TC-034) |
| FR-003-AC-2 | For each exported artifact type, `data_schema.schema` names an existing file under `spec_artifacts_app/schemas/` per the FR-002 map, and `exports` equals the set of artifact types carrying a reference. | Test (TC-012) |
| FR-003-AC-3 | With the block and the references present, `quire validate` loads the module beside `spec-artifacts-iso` and passes every shipped skeleton, and the strict validation of the fixture corpus validates each artifact type's document — the block breaks no consumer. | Test (TC-013) |
| FR-003-AC-4 | `semantic.imports` names `agent-ix/spec-artifacts-iso` and carries no type list; `semantic.import_types` names the types referenced from it, each exported by the provider, and the module's data schemas carry a `$ref` into the package so the engine reports no `semantic.unused-import`; and removing that `` makes the engine report `semantic.unused-import` naming the package. The `ImportedTypeRef`, over-declared-import and self-import checks were retired on 2026-12-20 with the Python import analysis. | Test (TC-014) |
| FR-003-AC-5 | Retired (2026-12-20): the Python import-graph analysis that found cycles over synthesized dynamic-module fixtures was removed with the module's Python tooling; no Quire command builds an import graph across modules. | Inspection |
| FR-003-AC-6 | A copy of the module whose `semantic` block carries an unknown key, a `package` that is not `<org>/<repo>`, or an unregistered `targets` value is refused at load: `quire validate` exits non-zero with `module load failed` naming the refusal, while the unmutated copy loads. | Test (TC-016) |
| FR-003-AC-9 | The manifest declares no artifact type, export, or doc kind spelled `master-requirements` or `MasterRequirements`; `composition.expected_artifacts` names `master-requirements`, and `semantic.import_types` lists it under `agent-ix/spec-artifacts-iso`, which `semantic.imports` pins. | Test (TC-045) |
| FR-003-AC-7 | The legacy form of the manifest (no `semantic` block, no `version`, no `data_schema`) loads under quire and validates every skeleton, as the current manifest does. | Test (TC-034, TC-043) |

## Dependencies

- **Upstream**: [FR-001](./FR-001-module-manifest-activates.md) (activation), [FR-002](./FR-002-semantic-data-schemas.md) (the referenced files), quoin FR-070 and FR-073 (agent-ix/quoin#293), quire-rs FR-069 (agent-ix/quire-rs#388)
- **Blocked downstream**: `quoin module install` of this module cannot succeed once quoin's FR-070 reader ships, because it resolves `semantic.exports` and `data_schema` against `object_types` only and this module exports artifact types (agent-ix/quoin#336). The manifest keeps the exports as specified rather than bend to it; the amendment is quoin's.
- **Downstream**: [FR-004](./FR-004-markdown-mappings-and-imports.md), [IT-002](../integration/IT-002-module-load-and-extraction-roundtrip.md)
