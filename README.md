# spec-artifacts-app

[![Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?logo=discord&logoColor=white)](https://discord.gg/k8DVhuYBR2)

> Filament Module: application/composite spec artifact templates (ApplicationSpec); `master-requirements` is imported from `spec-artifacts-iso`

Agent-IX Filament module loaded by [`quire-cli`](https://github.com/agent-ix/quire-cli) and [`quoin`](https://github.com/agent-ix/quoin).

## Installing quire-cli

`@agent-ix` packages are published to public npm. Install the CLI globally:

```bash
npm install -g @agent-ix/quire-cli
```

See https://github.com/agent-ix/quire-cli#install for details.

## Install this module via npm

This module is also published as a config-only npm package: `@agent-ix/spec-artifacts-app`.
The package root **is** the Filament module (`manifest.yaml` + schemas/templates),
so it works directly as a `--module` target or via quoin's `package:` source.

```bash
npm install @agent-ix/spec-artifacts-app
```

```bash
# quoin — resolve the module from npm by name
quoin plugin install package:@agent-ix/spec-artifacts-app

# or point any tool at the installed package root
quire validate spec/**/*.md --module node_modules/@agent-ix/spec-artifacts-app
```

## The semantic contract

This module declares a **semantic data model per artifact type**, so a
consumer can read an application composite as a typed record instead of
re-parsing its prose:

- `typespec/main.tsp` is the source, importing `@agent-ix/semantic-core`.
- `schemas/<Model>.json` is the emitted JSON Schema 2020-12 bundle.
- `manifest.yaml` carries the quoin FR-070 `semantic` block, and every artifact
  type references its schema by path.
- `mappings.yaml` declares, per record property, which Markdown form fills it and
  whether that form round-trips byte-for-byte.
- `templates/` are executable fixtures: a typed `## Properties` table, a `sysml`
  fence as its alternate form, and `ocl` clauses under `## Invariants`.

An application composite **references** what other modules own rather than
restating it: an aggregated requirement or a data source is an
`{module, type}` pair plus an id, never a copy of the imported type's fields.

## What's in this module

This module gives you the top-level document kinds for specifying a whole application — the documents that gather requirements together and describe the system as a whole. They sit above the individual requirement artifacts (`StR`, `FR`, `NFR`, …) and tie them into one specification.

| Kind | Type | What it's for |
|:-----|:-----|:--------------|
| `ApplicationSpec` | Application Spec | The top-level document for an application — describes the system as a whole and gathers together the requirements and specs that make it up. |

## How this module is used

### With quoin (recommended)

```bash
quoin plugin install path:../spec-artifacts-app
quoin catalog list
quoin catalog show ApplicationSpec
quoin write . --types ApplicationSpec
quoin review
```

See https://github.com/agent-ix/quoin.

### With quire-cli directly

```bash
quire schema ApplicationSpec --module ./spec_artifacts_app
quire validate spec/**/*.md --module ./spec_artifacts_app
quire extract <DOC> --module ./spec_artifacts_app --archetype ApplicationSpec
```

See https://github.com/agent-ix/quire-cli#usage-instructions.

## Contract assets

- `typespec/main.tsp` is the only definition of the record types. It builds on
  `@agent-ix/semantic-core` and never redeclares its grammar items.
- `spec_artifacts_app/schemas/<Model>.json` is what the official
  `@typespec/json-schema` emitter writes from it (`make schemas`). Never edit
  those by hand; `make schemas-check` fails when they drift from the source.
  `schemas/applicationspec-frontmatter.schema.json` is the hand-written
  frontmatter contract and is not emitted.
- `spec_artifacts_app/manifest.yaml` and `spec_artifacts_app/mappings.yaml` are
  written by hand. Keep the column lists, locator names and id patterns in
  `mappings.yaml` equal to the manifest's locators when either changes: no
  Quire command reads `mappings.yaml`, so no test checks it.
- `spec_artifacts_app/templates/` holds `application-spec.md` and its
  `application-spec.sysml.md` alternate Properties form.

## Development

The tooling is the official TypeSpec compiler for the types and Rust for the
tests. There is no Python.

```bash
make install        # npm ci: TypeSpec compiler, JSON Schema emitter, semantic-core
make schemas        # emit spec_artifacts_app/schemas/ from typespec/main.tsp
make modules        # npm ci in tools/: the pinned Quire CLI and spec-artifacts-iso
make test           # cargo test: strict Quire validation of tests/fixtures
make lint           # schemas-check, cargo fmt --check, clippy
make pack           # npm pack --dry-run
```

`cargo test` runs four suites. `corpus` validates the application spec in
`tests/fixtures/valid/` (the shipped template, one member
`example-org/example-kb`) with `quire validate --okf --strict` and expects no
findings; each case in `invalid/<case>/` replaces that document and must raise
every diagnostic its `expected-diagnostic.txt` names. `templates` checks that
each template, and this repository's own `spec/spec.md`, validates, and that
the `sysml` alternate validates in place of the table form. `records` checks
what `quire extract --semantic` reads (the Properties fields in both forms and
the `ocl` clauses) and the clause and Properties defects that fail extraction.
`manifest` checks that the manifest without its `semantic` block still
validates every template, that a forbidden `semantic` block is refused at load,
and that the `spec-artifacts-iso` import is used. The Quire CLI and
`spec-artifacts-iso` are pinned in `tools/package.json`. The Cargo package is
test-only: it is never published and is not in the npm package.

CI (`.github/workflows/ci.yml`) runs the same targets and is dispatched
manually.
