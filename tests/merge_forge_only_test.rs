//! Fase 4 (vermelho) — ticket #212: merge é ato exclusivo da forja.
//!
//! Unidade da mensagem de recusa e e2e dirigindo o binário: `cccp merge` e
//! `cccp epic finish` recusam sem tocar em nada; `cccp inbox accept` recusa
//! na main, mas segue funcionando numa branch de trabalho.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn test_merge_forge_only_error_names_code_and_forge() {
    let err = cccp::governance::merge_forge_only_error("cccp merge feat/1-x");
    assert!(err.contains("ERR_MERGE_FORGE_ONLY"), "erro: {err}");
    assert!(err.contains("Forgejo"), "erro deve apontar a forja: {err}");
    assert!(err.contains("cccp merge feat/1-x"), "erro: {err}");
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git deve executar");
    assert!(
        out.status.success(),
        "git {args:?} falhou: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn run_cccp(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_cccp"))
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

fn commit_file(dir: &Path, path: &str, content: &str, message: &str) {
    fs::write(dir.join(path), content).unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-m", message]);
}

/// Repo com main, uma branch de feature fechada (closes) e uma inbox.
fn fixture(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cccp-merge212-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-b", "main"]);
    git(&dir, &["config", "user.email", "t@t.t"]);
    git(&dir, &["config", "user.name", "T"]);
    git(&dir, &["config", "commit.gpgsign", "false"]);
    commit_file(&dir, "README.md", "# fixture\n", "chore: base");

    git(&dir, &["checkout", "-b", "feat/900-exemplo"]);
    commit_file(
        &dir,
        "feature.txt",
        "feature\n",
        "feat: exemplo (closes #900 - ph9)",
    );
    git(&dir, &["checkout", "main"]);

    git(&dir, &["checkout", "-b", "inbox/pr-1"]);
    commit_file(
        &dir,
        "contrib.txt",
        "contrib\n",
        "feat: contribuicao externa",
    );
    git(&dir, &["checkout", "main"]);

    git(&dir, &["checkout", "-b", "epic/teste"]);
    commit_file(&dir, "epic.txt", "epic\n", "feat: parte do epico");
    git(&dir, &["checkout", "main"]);
    dir
}

fn head(dir: &Path) -> String {
    git(dir, &["rev-parse", "HEAD"])
}

fn current_branch(dir: &Path) -> String {
    git(dir, &["branch", "--show-current"])
}

#[test]
fn test_cccp_merge_refuses_and_preserves_main() {
    let dir = fixture("merge");
    let before = head(&dir);
    let (ok, output) = run_cccp(&dir, &["merge", "feat/900-exemplo"]);
    assert!(!ok, "cccp merge deve recusar: {output}");
    assert!(
        output.contains("ERR_MERGE_FORGE_ONLY"),
        "saída deve nomear o erro: {output}"
    );
    assert_eq!(head(&dir), before, "a main não pode mudar");
    assert!(
        !dir.join("feature.txt").exists(),
        "nada pode ser integrado localmente"
    );

    // Nem com --force.
    let (ok2, output2) = run_cccp(&dir, &["merge", "feat/900-exemplo", "--force"]);
    assert!(!ok2, "cccp merge --force também deve recusar: {output2}");
    assert!(output2.contains("ERR_MERGE_FORGE_ONLY"), "saída: {output2}");
    assert_eq!(head(&dir), before);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_epic_finish_refuses_without_checkout() {
    let dir = fixture("epic");
    let before = head(&dir);
    let (ok, output) = run_cccp(&dir, &["epic", "finish", "teste"]);
    assert!(!ok, "epic finish deve recusar: {output}");
    assert!(output.contains("ERR_MERGE_FORGE_ONLY"), "saída: {output}");
    assert_eq!(head(&dir), before);
    assert_eq!(
        current_branch(&dir),
        "main",
        "nenhum checkout pode acontecer antes da recusa"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_inbox_accept_refuses_on_main_but_works_on_work_branch() {
    let dir = fixture("inbox");
    let before = head(&dir);
    let (ok, output) = run_cccp(&dir, &["inbox", "accept", "pr-1"]);
    assert!(!ok, "inbox accept na main deve recusar: {output}");
    assert!(output.contains("ERR_MERGE_FORGE_ONLY"), "saída: {output}");
    assert_eq!(head(&dir), before);
    assert!(!dir.join("contrib.txt").exists());

    // Numa branch de trabalho, o accept segue funcionando (fluxo local).
    git(&dir, &["checkout", "-b", "feat/901-revisao"]);
    let (ok2, output2) = run_cccp(&dir, &["inbox", "accept", "pr-1"]);
    assert!(ok2, "inbox accept fora da main deve funcionar: {output2}");
    assert!(
        dir.join("contrib.txt").exists(),
        "a contribuição deve ser integrada na branch de trabalho"
    );
    let _ = fs::remove_dir_all(&dir);
}
