//! Tests for the Phase 4 Red Proof engine (cccp#207, spec docs/spec-207).
//! Validates diff test-name extraction, the verifiable `Red-Proof:` trailer
//! format/parse roundtrip, and structural verification from branch history.

use cccp::ddtdd::{
    extract_test_names_from_diff, format_red_proof_trailer, is_test_file_path,
    parse_red_proof_trailer, test_run_proves_pass, verify_red_proof_from_history, HistoryCommit,
    RedProofRecord,
};

#[test]
fn test_extract_names_from_added_test_attributes() {
    let diff = "\
diff --git a/tests/dobro_test.rs b/tests/dobro_test.rs
--- a/tests/dobro_test.rs
+++ b/tests/dobro_test.rs
@@ -0,0 +1,4 @@
+#[test]
+fn test_dobro() {
+    assert_eq!(fixture::dobro(3), 6);
+}
";
    let names = extract_test_names_from_diff(diff);
    assert_eq!(names, vec!["test_dobro".to_string()]);
}

#[test]
fn test_extract_names_from_tokio_test_attribute() {
    let diff = "\
@@ -0,0 +1,3 @@
+#[tokio::test]
+async fn test_async_flow() {
+}
";
    let names = extract_test_names_from_diff(diff);
    assert_eq!(names, vec!["test_async_flow".to_string()]);
}

#[test]
fn test_extract_names_from_hunk_header_context() {
    // Teste existente modificado: nenhum #[test] novo, mas o cabeçalho do hunk
    // nomeia a função que envolve a alteração.
    let diff = "\
diff --git a/tests/existing_test.rs b/tests/existing_test.rs
--- a/tests/existing_test.rs
+++ b/tests/existing_test.rs
@@ -10,7 +10,7 @@ fn test_somar_existente() {
     let a = 1;
-    assert_eq!(somar(a, 2), 3);
+    assert_eq!(somar(a, 2), 4);
 }
";
    let names = extract_test_names_from_diff(diff);
    assert_eq!(names, vec!["test_somar_existente".to_string()]);
}

#[test]
fn test_extract_names_dedupes_and_ignores_production_code() {
    let diff = "\
diff --git a/tests/um_test.rs b/tests/um_test.rs
--- a/tests/um_test.rs
+++ b/tests/um_test.rs
@@ -1,3 +1,4 @@
+#[test]
+fn test_um() {}
+#[test]
+fn test_um() {}
diff --git a/src/lib.rs b/src/lib.rs
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -5,3 +5,4 @@ pub fn dobro(x: i32) -> i32 {
+pub fn triplo(x: i32) -> i32 { x * 3 }
";
    let names = extract_test_names_from_diff(diff);
    assert_eq!(names, vec!["test_um".to_string()]);
}

#[test]
fn test_extract_names_empty_when_no_tests() {
    let diff = "\
diff --git a/docs/spec.md b/docs/spec.md
--- a/docs/spec.md
+++ b/docs/spec.md
@@ -0,0 +1,1 @@
+# Titulo
";
    assert!(extract_test_names_from_diff(diff).is_empty());
}

#[test]
fn test_is_test_file_path() {
    assert!(is_test_file_path("tests/dobro_test.rs"));
    assert!(is_test_file_path("crates/x/tests/integration.rs"));
    assert!(is_test_file_path("src/foo_test.rs"));
    assert!(!is_test_file_path("src/lib.rs"));
    assert!(!is_test_file_path("docs/spec.md"));
}

#[test]
fn test_red_proof_trailer_roundtrip() {
    let record = RedProofRecord {
        pre_sha: "2d40136abcde".to_string(),
        total: 3,
        failed: vec!["test_dobro".to_string(), "test_triplo".to_string()],
    };
    let trailer = format_red_proof_trailer(&record);
    assert_eq!(
        trailer,
        "Red-Proof: pre=2d40136abcde tests=3 failed=test_dobro,test_triplo"
    );

    let message = format!("test: add failing tests (ref #207 - ph4)\n\n{}", trailer);
    let parsed = parse_red_proof_trailer(&message).expect("trailer deve ser parseável");
    assert_eq!(parsed, record);
}

#[test]
fn test_parse_red_proof_trailer_absent_or_malformed() {
    assert!(parse_red_proof_trailer("test: algo (ref #1 - ph4)").is_none());
    assert!(parse_red_proof_trailer("Red-Proof: pre= tests=x failed=").is_none());
    assert!(parse_red_proof_trailer("Red-Proof: outra coisa").is_none());
}

fn history_valid() -> Vec<HistoryCommit> {
    vec![
        HistoryCommit {
            sha: "ccc555".to_string(),
            parent: "bbb444".to_string(),
            message: "feat: implementa dobro (ref #207 - ph5)".to_string(),
        },
        HistoryCommit {
            sha: "bbb444".to_string(),
            parent: "aaa333".to_string(),
            message: "test: teste do dobro (ref #207 - ph4)\n\nRed-Proof: pre=aaa333 tests=1 failed=test_dobro".to_string(),
        },
        HistoryCommit {
            sha: "aaa333".to_string(),
            parent: "000000".to_string(),
            message: "docs: spec (ref #207 - ph3)".to_string(),
        },
    ]
}

#[test]
fn test_verify_history_accepts_valid_proof() {
    let record =
        verify_red_proof_from_history(&history_valid()).expect("histórico válido deve verificar");
    assert_eq!(record.pre_sha, "aaa333");
    assert_eq!(record.failed, vec!["test_dobro".to_string()]);
}

#[test]
fn test_verify_history_rejects_missing_trailer() {
    let mut h = history_valid();
    h[1].message = "test: teste do dobro (ref #207 - ph4)".to_string();
    let err = verify_red_proof_from_history(&h).unwrap_err();
    assert!(err.contains("ERR_RED_PROOF_MISSING"), "erro: {}", err);
}

#[test]
fn test_verify_history_rejects_divergent_pre() {
    let mut h = history_valid();
    h[1].message =
        "test: teste do dobro (ref #207 - ph4)\n\nRed-Proof: pre=zzz999 tests=1 failed=test_dobro"
            .to_string();
    let err = verify_red_proof_from_history(&h).unwrap_err();
    assert!(err.contains("ERR_RED_PROOF_DIVERGENT"), "erro: {}", err);
}

#[test]
fn test_verify_history_rejects_without_ph5() {
    let h = history_valid()[1..].to_vec();
    let err = verify_red_proof_from_history(&h).unwrap_err();
    assert!(err.contains("ERR_RED_PROOF_NO_PH5"), "erro: {}", err);
}

#[test]
fn test_parse_red_proof_trailer_rejects_empty_failed_list() {
    // pre e tests válidos, mas nenhum teste vermelho listado: prova vazia.
    let msg = "test: algo (ref #1 - ph4)\n\nRed-Proof: pre=abc123def456 tests=1 failed=,";
    assert!(parse_red_proof_trailer(msg).is_none());
}

#[test]
fn test_verify_history_rejects_ph5_older_than_ph4() {
    // Ordem newest-first: ph4 aparece ANTES do ph5 na lista = ph5 é mais
    // antigo que o ph4 — não pode conferir uma prova que ainda não existia.
    let h = vec![
        HistoryCommit {
            sha: "bbb444".to_string(),
            parent: "aaa333".to_string(),
            message: "test: teste do dobro (ref #207 - ph4)\n\nRed-Proof: pre=aaa333 tests=1 failed=test_dobro".to_string(),
        },
        HistoryCommit {
            sha: "ccc555".to_string(),
            parent: "ddd666".to_string(),
            message: "feat: implementa dobro (ref #207 - ph5)".to_string(),
        },
    ];
    let err = verify_red_proof_from_history(&h).unwrap_err();
    assert!(err.contains("ERR_RED_PROOF_NO_PH5"), "erro: {}", err);
}

#[test]
fn test_run_proves_pass_requires_real_execution() {
    let ok_run = "running 1 test\ntest test_dobro ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n";
    assert!(test_run_proves_pass(ok_run, true));

    // Filtro que não casa nada: exit 0 mas só "0 passed" — não prova nada.
    let empty_run = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out\n";
    assert!(!test_run_proves_pass(empty_run, true));

    // Processo falhou: nunca é prova de verde, mesmo com linha ok parcial.
    assert!(!test_run_proves_pass(ok_run, false));

    // Suíte com FAILED não contém linha "test result: ok" válida.
    let failed_run =
        "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\n";
    assert!(!test_run_proves_pass(failed_run, true));
}

#[test]
fn test_verify_history_rejects_without_ph4() {
    let h = vec![HistoryCommit {
        sha: "ccc555".to_string(),
        parent: "aaa333".to_string(),
        message: "feat: implementa (ref #207 - ph5)".to_string(),
    }];
    let err = verify_red_proof_from_history(&h).unwrap_err();
    assert!(err.contains("ERR_RED_PROOF_NO_PH4"), "erro: {}", err);
}
