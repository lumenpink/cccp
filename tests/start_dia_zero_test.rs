//! Fase 4 (vermelho) — ticket #209: e2e do `cccp start` em repo vazio.
//!
//! Repo recém-iniciado (HEAD não nascida): o start abre o ciclo do ticket #1
//! antes de qualquer arquivo/commit, é idempotente e falha sem estado
//! parcial quando o ticket não pode ser verificado.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git deve executar");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn run_start(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_cccp"))
        .arg("start")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("cccp deve executar");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// Repo vazio com o cache local de tickets presente mas excluído do status
/// (via .git/info/exclude), como num init recém-feito.
fn empty_fixture(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cccp-dia-zero-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join(".antigravity")).unwrap();
    git(&dir, &["init", "-b", "main"]);
    git(&dir, &["config", "user.email", "t@t.t"]);
    git(&dir, &["config", "user.name", "T"]);
    fs::write(
        dir.join(".antigravity/tickets.md"),
        "## [#1] chore(init): inaugura o app\n",
    )
    .unwrap();
    fs::write(dir.join(".git/info/exclude"), ".antigravity/\n").unwrap();
    dir
}

fn head_ref(dir: &Path) -> String {
    git(dir, &["symbolic-ref", "HEAD"])
}

#[test]
fn test_start_opens_cycle_in_empty_repo_and_is_idempotent() {
    let dir = empty_fixture("abre");
    assert_eq!(head_ref(&dir), "refs/heads/main");

    let (ok, output) = run_start(&dir, &["1"]);
    assert!(ok, "start em repo vazio devia abrir o ciclo: {output}");
    assert_eq!(head_ref(&dir), "refs/heads/chore/1-inaugura-o-app");
    // Nenhum commit foi criado: o ciclo abre antes do primeiro arquivo.
    let rev = Command::new("git")
        .args(["rev-parse", "--verify", "HEAD"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(!rev.status.success(), "HEAD deve seguir não nascida");

    // Idempotência: repetir o start retorna sucesso sem mudar o estado.
    let (ok2, output2) = run_start(&dir, &["1"]);
    assert!(ok2, "segundo start devia ser idempotente: {output2}");
    assert_eq!(head_ref(&dir), "refs/heads/chore/1-inaugura-o-app");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_start_unknown_ticket_fails_without_partial_state() {
    let dir = empty_fixture("desconhecido");
    let (ok, output) = run_start(&dir, &["2"]);
    assert!(!ok, "ticket sem cache nem forja deve falhar: {output}");
    assert!(
        output.contains("ERR_START_FORGE_UNREACHABLE"),
        "saída deve nomear o erro: {output}"
    );
    assert_eq!(
        head_ref(&dir),
        "refs/heads/main",
        "nenhuma branch pode ser criada"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_start_rejects_half_params() {
    let dir = empty_fixture("params");
    let (ok, output) = run_start(&dir, &["1", "--forge", "gambi.2lp.in"]);
    assert!(!ok, "--forge sem --repo deve falhar: {output}");
    assert!(
        output.contains("ERR_START_PARAMS"),
        "saída deve nomear o erro: {output}"
    );
    assert_eq!(head_ref(&dir), "refs/heads/main");
    let _ = fs::remove_dir_all(&dir);
}
