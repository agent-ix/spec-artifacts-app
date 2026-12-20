//! The shipped skeletons, and this repository's own application spec, are
//! valid documents of this module.
//!
//! - `ApplicationSpec` ships `application-spec.md` and the
//!   `application-spec.sysml.md` alternate Properties form; the valid corpus
//!   holds the table form byte for byte, so the strict corpus run validates it.
//! - Each skeleton validates alone with no error, and the alternate validates
//!   under `--strict` in place of the table form.
//! - `spec/spec.md` is an instance of the contract this module publishes.

mod support;

use std::fs;
use std::path::Path;
use std::process::Command;

use support::{
    copy_tree, corpus_findings, extract_semantic, fixtures, module_args, quire, root, scratch,
    validate,
};

fn skeleton_dir() -> std::path::PathBuf {
    root().join("spec_artifacts_app/skeletons")
}

/// Errors `quire validate` reports for one document, beside its exit status.
fn validate_alone(path: &Path) -> (bool, Vec<String>) {
    let output = Command::new(quire())
        .arg("validate")
        .args(module_args())
        .arg(path)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
    let shown = path.display().to_string();
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let errors = text
        .lines()
        .filter(|line| line.contains(&shown) && !line.starts_with("warning:"))
        .map(str::to_string)
        .collect();
    (output.status.success(), errors)
}

/// Implements: FR-005-AC-1.
#[test]
fn the_artifact_type_ships_its_skeleton_and_alternate_and_the_corpus_holds_it() {
    let mut names: Vec<String> = fs::read_dir(skeleton_dir())
        .expect("skeletons/")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    assert_eq!(names, ["application-spec.md", "application-spec.sysml.md"]);
    let shipped = fs::read(skeleton_dir().join("application-spec.md")).expect("skeleton");
    let corpus =
        fs::read(fixtures().join("valid/spec/application-spec.md")).expect("corpus document");
    assert!(
        shipped == corpus,
        "valid/spec/application-spec.md differs from the skeleton"
    );
}

/// Implements: FR-005-AC-1, StR-001-VC-2.
#[test]
fn every_skeleton_validates_alone_with_no_error() {
    for name in ["application-spec.md", "application-spec.sysml.md"] {
        let (success, errors) = validate_alone(&skeleton_dir().join(name));
        assert!(success && errors.is_empty(), "{name}: {errors:?}");
    }
}

/// Implements: FR-005-AC-2.
#[test]
fn the_sysml_alternate_validates_in_place_of_the_table_form() {
    let corpus = scratch("sysml");
    copy_tree(&fixtures().join("valid"), &corpus);
    fs::copy(
        skeleton_dir().join("application-spec.sysml.md"),
        corpus.join("spec/application-spec.md"),
    )
    .expect("swap in the sysml skeleton");
    let findings = corpus_findings(&validate(&corpus).lines, &corpus);
    let _ = fs::remove_dir_all(&corpus);
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}

/// Implements: FR-005-AC-1.
#[test]
fn this_repositorys_own_application_spec_is_an_instance_of_the_contract() {
    let document = root().join("spec/spec.md");
    let (success, errors) = validate_alone(&document);
    assert!(success && errors.is_empty(), "spec/spec.md: {errors:?}");

    let corpus = scratch("own-spec");
    fs::create_dir_all(corpus.join("spec")).expect("spec dir");
    fs::copy(&document, corpus.join("spec/spec.md")).expect("copy spec.md");
    let semantic = extract_semantic(&corpus, "spec/spec.md");
    let _ = fs::remove_dir_all(&corpus);
    let errors: Vec<&serde_json::Value> = semantic["diagnostics"]
        .as_array()
        .expect("diagnostics")
        .iter()
        .filter(|d| d["severity"] == "error")
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(semantic["fieldsForm"], "table");
}
