//! Fase 4 (vermelho) — ticket #208: fase 7 obrigatória para `fix` e domínio.
//!
//! Testes de unidade das funções puras da guarda e do validador de fechamento.

use cccp::ddtdd::{is_domain_file, phase7_required, validate_phase7_before_close};

#[test]
fn test_is_domain_file_accepts_production_paths() {
    assert!(is_domain_file("src/lib.rs"));
    assert!(is_domain_file("src/ddtdd.rs"));
    assert!(is_domain_file("lib/core.rs"));
}

#[test]
fn test_is_domain_file_rejects_tests_and_docs() {
    assert!(!is_domain_file("src/foo_test.rs"));
    assert!(!is_domain_file("src/test_utils.rs"));
    assert!(!is_domain_file("tests/phase7_guard_test.rs"));
    assert!(!is_domain_file("docs/spec.md"));
    assert!(!is_domain_file("Cargo.toml"));
}

#[test]
fn test_phase7_required_always_for_fix() {
    assert!(phase7_required("fix", &[]));
    assert!(phase7_required("fix", &["docs/a.md"]));
}

#[test]
fn test_phase7_required_for_domain_diff() {
    assert!(phase7_required("feat", &["src/lib.rs"]));
    assert!(phase7_required("refactor", &["lib/x.rs", "docs/a.md"]));
}

#[test]
fn test_phase7_not_required_outside_scope() {
    assert!(!phase7_required("feat", &["docs/a.md"]));
    assert!(!phase7_required("feat", &["src/foo_test.rs"]));
    assert!(!phase7_required("docs", &[]));
    assert!(!phase7_required("chore", &[".forgejo/workflows/ci.yml"]));
}

#[test]
fn test_validate_close_refuses_fix_without_phase7() {
    let messages = ["feat: algo (ref #901 - ph5)".to_string()];
    let err = validate_phase7_before_close("fix", &[], &messages)
        .expect_err("fix sem ph7 deve ser recusado");
    assert!(err.contains("ERR_PHASE7_REQUIRED"), "erro: {err}");
    assert!(err.contains("ph7"), "erro deve nomear a fase: {err}");
}

#[test]
fn test_validate_close_accepts_fix_with_phase7() {
    let messages = [
        "feat: algo (ref #901 - ph5)".to_string(),
        "test: mutacao (ref #901 - ph7)".to_string(),
    ];
    assert!(validate_phase7_before_close("fix", &[], &messages).is_ok());
}

#[test]
fn test_validate_close_refuses_domain_feat_without_phase7() {
    let messages = ["feat: algo (ref #902 - ph5)".to_string()];
    let err = validate_phase7_before_close("feat", &["src/lib.rs"], &messages)
        .expect_err("domínio sem ph7 deve ser recusado");
    assert!(err.contains("ERR_PHASE7_REQUIRED"), "erro: {err}");
}

#[test]
fn test_validate_close_accepts_non_domain_without_phase7() {
    let messages = ["docs: algo (ref #903 - ph3)".to_string()];
    assert!(validate_phase7_before_close("feat", &["docs/a.md"], &messages).is_ok());
    assert!(validate_phase7_before_close("docs", &[], &messages).is_ok());
}
