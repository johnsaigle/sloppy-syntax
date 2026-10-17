use std::process::Command;

fn run(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_sloppy-syntax"))
        .args(args)
        .output()
        .expect("binary should run");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("stdout should be utf-8")
}

#[test]
fn list_patterns_shows_ids_and_names() {
    let out = run(&["--list-patterns"]);

    assert!(out.contains("Available patterns:"));
    assert!(out.contains("no-chain"));
    assert!(out.contains("\"No X, no Y\" chains"));
}

#[test]
fn json_output_reports_score_and_matches() {
    let out = run(&["--json", "No fluff, no filler. Sit with that."]);

    let value: serde_json::Value = serde_json::from_str(&out).expect("valid JSON");
    assert_eq!(value["score"], 4);
    assert_eq!(value["stats"]["total_matches"], 2);
}

#[test]
fn display_shows_score_and_pattern_names() {
    let out = run(&["No fluff, no filler. Sit with that."]);

    assert!(out.contains("Score: 4/5"), "{out}");
    assert!(out.contains("Score"), "display must print the score");
    assert!(
        out.contains("\"No X, no Y\" chains"),
        "pattern label should use the pattern name, not the id: {out}"
    );
    assert!(out.contains("No fluff"), "flagged sentence is echoed");
}

#[test]
fn display_omits_chain_items_when_none() {
    let out = run(&["Sit with that for a moment."]);

    assert!(out.contains("Score: 2/5"), "{out}");
    assert!(!out.contains("Chain items"), "{out}");
}

#[test]
fn display_shows_chain_items_when_present() {
    let out = run(&["No fluff, no filler."]);

    assert!(out.contains("Chain items: 2"), "{out}");
}

#[test]
fn display_uses_the_matching_pattern_name_for_a_single_match() {
    let out = run(&["Sit with that for a moment."]);

    assert!(out.contains("\"Sit with that\""), "{out}");
    assert!(!out.contains("  1  sit-with"), "{out}");
}

#[test]
fn display_reports_no_matches_for_clean_text() {
    let out = run(&["A perfectly ordinary sentence about database indexes."]);

    assert!(out.contains("No cliches detected."), "{out}");
}
