//! What Quire does with this module's manifest and an edited copy of it.
//!
//! - The copy without the `semantic` block, the `version` and the
//!   `data_schema` references (the legacy form a consumer that predates the
//!   semantic contract sees) still validates every skeleton: the block is
//!   additive.
//! - A `semantic` block the contract forbids is refused at load; the unedited
//!   copy is the control.
//! - The shipped module loads with no import diagnostic, and an import no data
//!   schema references is reported unused.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use support::{copy_tree, quire, root, scratch};

const ISO: &str = "agent-ix/spec-artifacts-iso";

fn module() -> PathBuf {
    root().join("spec_artifacts_app")
}

fn manifest() -> String {
    fs::read_to_string(module().join("manifest.yaml")).expect("manifest.yaml")
}

/// A copy of the module payload, carrying `manifest`.
fn module_copy(name: &str, manifest: &str) -> PathBuf {
    let dir = scratch(name).join("spec_artifacts_app");
    copy_tree(&module(), &dir);
    fs::write(dir.join("manifest.yaml"), manifest).expect("write manifest");
    dir
}

/// `quire validate --strict` of one skeleton with the upstream modules and
/// `module` in place of this one.
fn validate(module: &Path, skeleton: &str) -> Output {
    let mut args = support::module_args();
    let own = args.len() - 1;
    args[own] = module.display().to_string();
    std::process::Command::new(quire())
        .args(["validate", "--strict"])
        .args(args)
        .arg(root().join("spec_artifacts_app/skeletons").join(skeleton))
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()))
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The manifest without the `semantic` block, the `version` and every
/// `data_schema` reference.
fn legacy(manifest: &str) -> String {
    let mut out = String::new();
    let mut lines = manifest.lines().peekable();
    while let Some(line) = lines.next() {
        if line == "semantic:" {
            while lines
                .peek()
                .is_some_and(|next| next.is_empty() || next.starts_with([' ', '#']))
            {
                lines.next();
            }
            continue;
        }
        if line.starts_with("version:") {
            continue;
        }
        if line.trim() == "data_schema:" {
            lines.next();
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Implements: FR-003-AC-7, FR-003-CON-1, IT-002-AC-1.
#[test]
fn the_manifest_without_the_semantic_block_validates_every_skeleton() {
    let text = legacy(&manifest());
    for gone in [
        "semantic:",
        "\nversion:",
        "data_schema:",
        "schemas/ApplicationSpec.json",
    ] {
        assert!(!text.contains(gone), "{gone} is still in the legacy copy");
    }
    assert!(text.contains("artifact_types:") && text.contains("- name: ApplicationSpec"));
    let copy = module_copy("legacy", &text);
    for skeleton in ["application-spec.md", "application-spec.sysml.md"] {
        let output = validate(&copy, skeleton);
        assert!(output.status.success(), "{skeleton}: {}", stderr(&output));
    }
}

/// Implements: FR-003-AC-6.
#[test]
fn a_semantic_block_the_contract_forbids_is_refused_at_load() {
    let control = module_copy("control", &manifest());
    let output = validate(&control, "application-spec.md");
    assert!(
        output.status.success(),
        "the control does not load: {}",
        stderr(&output)
    );
    for (name, from, to, refusal) in [
        (
            "unknown-key",
            "  legacy_forms: warning\n",
            "  legacy_forms: warning\n  foo: 1\n",
            "semantic.unknown-key",
        ),
        (
            "bad-package",
            "  package: agent-ix/spec-artifacts-app\n",
            "  package: ix://agent-ix/x\n",
            "semantic.invalid-package",
        ),
        (
            "unregistered-target",
            "  targets: [json-schema, markdown]\n",
            "  targets: [go]\n",
            "semantic.unknown-target",
        ),
    ] {
        let text = manifest();
        assert!(text.contains(from), "{name}: the manifest lacks {from:?}");
        let copy = module_copy(name, &text.replacen(from, to, 1));
        let output = validate(&copy, "application-spec.md");
        let message = stderr(&output);
        assert!(!output.status.success(), "{name} loaded anyway");
        assert!(
            message.contains("module load failed") && message.contains(refusal),
            "{name}: {message}"
        );
    }
}

/// Implements: FR-003-AC-4.
#[test]
fn every_import_is_used_and_an_unreferenced_one_is_reported() {
    let shipped = stderr(&validate(&module(), "application-spec.md"));
    assert!(!shipped.contains("semantic.unused-import"), "{shipped}");
    assert!(
        !shipped.contains("semantic.unknown-import-type"),
        "{shipped}"
    );

    // Drop the one `$ref` into the imported package: the import is now pinned
    // and listed but referenced by nothing.
    let copy = module_copy("unreferenced", &manifest());
    let path = copy.join("schemas/RequirementRef.json");
    let mut schema: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).expect("RequirementRef.json"))
            .expect("JSON");
    assert!(
        schema
            .as_object_mut()
            .expect("object")
            .remove("$defs")
            .is_some(),
        "RequirementRef.json has no $defs"
    );
    fs::write(&path, schema.to_string()).expect("write schema");
    let message = stderr(&validate(&copy, "application-spec.md"));
    assert!(
        message.contains("semantic.unused-import") && message.contains(ISO),
        "{message}"
    );
}
