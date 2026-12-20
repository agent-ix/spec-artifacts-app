//! What Quire extracts from the application spec with `quire extract
//! --semantic`: the typed Properties fields in either form, and the
//! `## Invariants` clauses with their text carried beside the record. A
//! malformed clause or a second Properties form fails the extraction.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};
use support::{copy_tree, extract_semantic, fixtures, members, module_args, quire, root, scratch};

const DOCUMENT: &str = "spec/application-spec.md";
const UNCHECKED: &str = "semantic.clause-language-unchecked";

fn skeleton(name: &str) -> String {
    fs::read_to_string(root().join("spec_artifacts_app/skeletons").join(name)).expect("skeleton")
}

/// A scratch corpus holding `text` as the application spec.
fn corpus_with(name: &str, text: &str) -> PathBuf {
    let dir = scratch(name);
    copy_tree(&fixtures().join("valid"), &dir);
    fs::write(dir.join(DOCUMENT), text).expect("write document");
    dir
}

/// The diagnostic codes of a semantic extraction other than the advisory that
/// every `ocl` clause draws.
fn codes(semantic: &Value) -> Vec<String> {
    semantic["diagnostics"]
        .as_array()
        .expect("diagnostics")
        .iter()
        .map(|d| d["code"].as_str().expect("code").to_string())
        .filter(|code| code != UNCHECKED)
        .collect()
}

/// Run `quire extract --semantic` over `corpus`, returning whether it
/// succeeded and the diagnostics it printed.
fn extraction(corpus: &Path) -> (bool, String) {
    let mut command = Command::new(quire());
    command
        .args(["--diagnostics-format", "json", "extract"])
        .arg(corpus.join(DOCUMENT))
        .arg("--semantic")
        .args(module_args());
    for (repo, dir) in members() {
        command
            .arg("--repo")
            .arg(format!("{repo}={}", corpus.join(dir).display()));
    }
    let output = command.output().expect("run quire extract");
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

fn field_names(semantic: &Value) -> Vec<String> {
    semantic["fields"]
        .as_array()
        .expect("fields")
        .iter()
        .map(|field| field["name"].as_str().expect("name").to_string())
        .collect()
}

/// Implements: FR-005-AC-1, FR-004-AC-5.
#[test]
fn the_skeleton_extracts_its_fields_and_clauses() {
    let semantic = extract_semantic(&fixtures().join("valid"), DOCUMENT);
    assert_eq!(codes(&semantic), Vec::<String>::new(), "{semantic}");
    assert_eq!(semantic["package"], json!("agent-ix/spec-artifacts-app"));
    assert_eq!(semantic["fieldsForm"], json!("table"));
    assert_eq!(
        field_names(&semantic),
        [
            "application_id",
            "slug",
            "display_name",
            "owning_team",
            "launched_at"
        ]
    );
    let clauses: Vec<(&str, &str)> = semantic["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| {
            (
                clause["language"].as_str().expect("language"),
                clause["clauseId"].as_str().expect("clauseId"),
            )
        })
        .collect();
    assert_eq!(
        clauses,
        [
            ("ocl", "EveryCapabilityNamesAnActor"),
            ("ocl", "DeferredBoundaryCarriesNoInterface"),
        ]
    );
    // The clause text is carried verbatim beside the record, never inside it.
    let text = skeleton("application-spec.md");
    for (id, body) in semantic["clauseText"].as_object().expect("clauseText") {
        let body = body.as_str().expect("clause text");
        assert!(
            text.contains(&format!("```ocl\n{body}\n```")),
            "{id}: {body:?}"
        );
    }
    assert!(
        semantic["clauses"]
            .as_array()
            .expect("clauses")
            .iter()
            .all(|clause| clause.get("text").is_none())
    );
    assert_eq!(
        semantic["availability"],
        json!({
            "fields": {"state": "available", "lossy": false},
            "clauses": {"state": "available", "lossy": true},
            "operations": {"state": "not_applicable", "lossy": false},
        })
    );
}

/// Implements: FR-005-AC-2.
#[test]
fn the_sysml_alternate_declares_the_same_fields_in_the_same_order() {
    let table = extract_semantic(&fixtures().join("valid"), DOCUMENT);
    let corpus = corpus_with("sysml", &skeleton("application-spec.sysml.md"));
    let fence = extract_semantic(&corpus, DOCUMENT);
    let _ = fs::remove_dir_all(&corpus);
    assert_eq!(codes(&fence), Vec::<String>::new(), "{fence}");
    assert_eq!(fence["fieldsForm"], json!("fence"));
    assert_eq!(table["fields"], fence["fields"]);
}

/// Implements: FR-004-AC-5, FR-004-AC-6, FR-005-AC-4.
#[test]
fn a_malformed_clause_or_a_second_properties_form_fails_the_extraction() {
    let text = skeleton("application-spec.md");
    let cases = [
        (
            "clause-owns-two-fences",
            format!("{text}\n```ocl\ncontext ApplicationSpec\ninv Second: true\n```\n"),
            "semantic.clause-multiple-bodies",
        ),
        (
            "orphan-ocl-fence",
            text.replacen(
                "## Invariants\n",
                "## Invariants\n\n```ocl\ncontext ApplicationSpec\ninv Orphan: true\n```\n",
                1,
            ),
            "semantic.clause-without-id",
        ),
        (
            "properties-both-forms",
            text.replacen(
                "\n## Boundaries\n",
                "\n```sysml\nattribute application_id : UUID[1..1] { identity }\n```\n\n## Boundaries\n",
                1,
            ),
            "semantic.properties-both-forms",
        ),
        (
            "clause-id-not-identifier",
            text.replacen(
                "### EveryCapabilityNamesAnActor\n",
                "### not-an-identifier\n",
                1,
            ),
            "semantic.clause-id-not-identifier",
        ),
        (
            "clause-fence-language",
            text.replacen(
                "```ocl\ncontext ApplicationSpec\ninv EveryCapability",
                "```tla\ncontext ApplicationSpec\ninv EveryCapability",
                1,
            ),
            "semantic.clause-language-invalid",
        ),
        (
            "clause-id-repeated",
            text.replacen(
                "### DeferredBoundaryCarriesNoInterface\n",
                "### EveryCapabilityNamesAnActor\n",
                1,
            ),
            "semantic.duplicate-clause-id",
        ),
    ];
    let mut failures = Vec::new();
    for (name, document, code) in cases {
        assert_ne!(document, text, "{name}: the mutation did not apply");
        let corpus = corpus_with(name, &document);
        let (success, stderr) = extraction(&corpus);
        let _ = fs::remove_dir_all(&corpus);
        if success || !stderr.contains(code) {
            failures.push(format!(
                "{name}: expected {code} (exit ok: {success})\n{stderr}"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Implements: FR-004-AC-5.
#[test]
fn a_prose_invariants_section_carries_no_clause_and_does_not_fail() {
    let text = skeleton("application-spec.md");
    let start = text.find("\n## Invariants\n").expect("## Invariants");
    let prose = format!(
        "{}\n## Invariants\n\nThe clauses this would enforce, still in prose.\n",
        &text[..start]
    );
    let corpus = corpus_with("prose-invariants", &prose);
    let semantic = extract_semantic(&corpus, DOCUMENT);
    let _ = fs::remove_dir_all(&corpus);
    assert_eq!(codes(&semantic), Vec::<String>::new(), "{semantic}");
    assert_eq!(semantic["clauses"], json!([]), "{semantic}");
    assert_eq!(semantic["clauseText"], json!({}), "{semantic}");
}
