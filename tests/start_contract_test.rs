//! Fase 4 (vermelho) — ticket #209: contrato do `cccp start` para o Dia Zero.
//!
//! Testes de unidade da classificação da consulta à forja e da montagem das
//! coordenadas a partir de `--forge`/`--repo`.

use cccp::ddtdd::{classify_ticket_lookup, is_not_found_error, validate_ticket_open};
use cccp::forges::{forge_info_from_parts, ForgeIssue, ForgeType};

fn issue(state: &str) -> ForgeIssue {
    ForgeIssue {
        number: 1,
        title: "chore(init): inaugura o app".to_string(),
        state: state.to_string(),
        author: "lumen".to_string(),
        labels: vec![],
        body: String::new(),
        html_url: String::new(),
        created_at: String::new(),
        comments: vec![],
    }
}

#[test]
fn test_validate_ticket_open_accepts_open() {
    assert!(validate_ticket_open("open").is_ok());
}

#[test]
fn test_validate_ticket_open_refuses_closed_with_distinct_code() {
    let err = validate_ticket_open("closed").expect_err("ticket fechado deve ser recusado");
    assert!(err.contains("ERR_START_TICKET_CLOSED"), "erro: {err}");
}

#[test]
fn test_is_not_found_error_matches_forge_404_message() {
    assert!(is_not_found_error("Issue #9 not found on gambi.2lp.in"));
    assert!(!is_not_found_error(
        "HTTP request to https://gambi.2lp.in failed: connection refused"
    ));
}

#[test]
fn test_is_not_found_error_matches_ureq_status_404_message() {
    // Formato real do ureq 3.4: o call() erra com Error::StatusCode(404) e a
    // mensagem produzida pelo fetch_single_issue não contém "not found".
    assert!(is_not_found_error(
        "HTTP request to https://gambi.2lp.in/api/v1/repos/lumen/repo/issues/99 failed: http status: 404"
    ));
}

#[test]
fn test_is_not_found_error_rejects_5xx_and_network_failures() {
    // 5xx não é 404: a forja respondeu, mas não é "ticket inexistente".
    assert!(!is_not_found_error(
        "HTTP request to https://gambi.2lp.in/api/v1/repos/lumen/repo/issues/99 failed: http status: 500"
    ));
    // Falha de rede de verdade não é 404.
    assert!(!is_not_found_error(
        "HTTP request to https://gambi.2lp.in failed: timed out"
    ));
}

#[test]
fn test_classify_ureq_404_message_is_not_found() {
    let err = classify_ticket_lookup(Err(
        "HTTP request to https://gambi.2lp.in/api/v1/repos/lumen/repo/issues/99 failed: http status: 404"
            .to_string(),
    ))
    .expect_err("404 do transporte deve ser ticket inexistente");
    assert!(err.contains("ERR_START_TICKET_NOT_FOUND"), "erro: {err}");
}

#[test]
fn test_classify_5xx_message_is_unreachable() {
    let err = classify_ticket_lookup(Err(
        "HTTP request to https://gambi.2lp.in/api/v1/repos/lumen/repo/issues/99 failed: http status: 500"
            .to_string(),
    ))
    .expect_err("5xx não pode virar ticket inexistente");
    assert!(err.contains("ERR_START_FORGE_UNREACHABLE"), "erro: {err}");
}

#[test]
fn test_classify_open_issue_returns_title() {
    let title = classify_ticket_lookup(Ok(issue("open"))).expect("ticket aberto deve passar");
    assert_eq!(title, "chore(init): inaugura o app");
}

#[test]
fn test_classify_closed_issue_is_distinct_error() {
    let err = classify_ticket_lookup(Ok(issue("closed"))).expect_err("fechado deve falhar");
    assert!(err.contains("ERR_START_TICKET_CLOSED"), "erro: {err}");
}

#[test]
fn test_classify_not_found_is_distinct_error() {
    let err = classify_ticket_lookup(Err("Issue #9 not found on gambi.2lp.in".to_string()))
        .expect_err("inexistente deve falhar");
    assert!(err.contains("ERR_START_TICKET_NOT_FOUND"), "erro: {err}");
}

#[test]
fn test_classify_transport_error_is_unreachable() {
    let err = classify_ticket_lookup(Err(
        "HTTP request to https://gambi.2lp.in/api/v1 failed: timed out".to_string(),
    ))
    .expect_err("falha de transporte deve falhar");
    assert!(err.contains("ERR_START_FORGE_UNREACHABLE"), "erro: {err}");
}

#[test]
fn test_forge_info_from_parts_forgejo_host() {
    let info = forge_info_from_parts("gambi.2lp.in", "lumen", "repo-novo")
        .expect("coordenadas válidas devem montar o info");
    assert_eq!(info.provider, ForgeType::Forgejo);
    assert_eq!(info.host, "gambi.2lp.in");
    assert_eq!(info.owner, "lumen");
    assert_eq!(info.repo, "repo-novo");
}

#[test]
fn test_forge_info_from_parts_github_host() {
    let info = forge_info_from_parts("github.com", "octo", "repo")
        .expect("coordenadas válidas devem montar o info");
    assert_eq!(info.provider, ForgeType::GitHub);
}

#[test]
fn test_forge_info_from_parts_rejects_empty() {
    assert!(forge_info_from_parts("", "lumen", "repo").is_none());
    assert!(forge_info_from_parts("gambi.2lp.in", "", "repo").is_none());
    assert!(forge_info_from_parts("gambi.2lp.in", "lumen", "").is_none());
}
