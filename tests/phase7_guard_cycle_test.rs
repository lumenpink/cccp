//! Fase 4 (vermelho) — ticket #208: e2e da guarda de fase 7 no fechamento.
//!
//! Dirige o binário `cccp` num repositório fixture: `fix` sem commit ph7 é
//! recusado no `cccp close`; com ph7 fecha; `feat` com diff em domínio sem
//! ph7 é recusado; `docs` sem ph7 fecha.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LAUDO: &str = "[Summary]\nFechamento de teste do ciclo da guarda de fase sete obrigatoria para fix e dominio.\n\n[Solution]\nCorpo de laudo sintetico usado apenas para exercitar o portao do fechamento no fixture.\n\n[Validation]\nOs testes de ciclo verificam a recusa sem a fase sete e o fechamento com ela presente.";

fn git(dir: &Path, args: &[&str]) {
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
}

fn fixture(name: &str, branch: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "cccp-phase7-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::create_dir_all(dir.join("docs")).unwrap();
    git(&dir, &["init", "-b", "main"]);
    git(&dir, &["config", "user.email", "t@t.t"]);
    git(&dir, &["config", "user.name", "T"]);
    git(&dir, &["config", "commit.gpgsign", "false"]);
    fs::write(dir.join("README.md"), "# fixture\n").unwrap();
    fs::write(dir.join("src/lib.rs"), "pub fn base() {}\n").unwrap();
    fs::write(dir.join("docs/a.md"), "# a\n").unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-m", "chore: base"]);
    git(&dir, &["checkout", "-b", branch]);
    dir
}

fn commit_file(dir: &Path, path: &str, content: &str, message: &str) {
    fs::write(dir.join(path), content).unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-m", message]);
}

fn head(dir: &Path) -> String {
    let out = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(dir)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn run_close(dir: &Path) -> (bool, String) {
    let body = dir.join("laudo.txt");
    fs::write(&body, LAUDO).unwrap();
    // Mudança staged: o commit de fechamento precisa de conteúdo.
    fs::write(dir.join("README.md"), "# fixture\nfechamento\n").unwrap();
    git(dir, &["add", "README.md"]);
    let out = Command::new(env!("CARGO_BIN_EXE_cccp"))
        .args(["close", "--body-file", body.to_str().unwrap()])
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

#[test]
fn test_close_refuses_fix_without_phase7() {
    let dir = fixture("fix-sem", "fix/901-corrige-algo");
    commit_file(
        &dir,
        "src/lib.rs",
        "pub fn base() {}\npub fn fix1() {}\n",
        "fix: corrige (ref #901 - ph5)",
    );
    let before = head(&dir);
    let (ok, output) = run_close(&dir);
    assert!(!ok, "close de fix sem ph7 devia falhar: {output}");
    assert!(
        output.contains("ERR_PHASE7_REQUIRED"),
        "saída deve nomear o erro: {output}"
    );
    assert_eq!(head(&dir), before, "nenhum commit pode ser gravado");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_close_accepts_fix_with_phase7() {
    let dir = fixture("fix-com", "fix/902-corrige-outro");
    commit_file(
        &dir,
        "src/lib.rs",
        "pub fn base() {}\npub fn fix2() {}\n",
        "fix: corrige (ref #902 - ph5)",
    );
    commit_file(
        &dir,
        "src/lib.rs",
        "pub fn base() {}\npub fn fix2() {}\npub fn m() {}\n",
        "test: mutacao do fix (ref #902 - ph7)",
    );
    let before = head(&dir);
    let (ok, output) = run_close(&dir);
    assert!(ok, "close de fix com ph7 devia fechar: {output}");
    assert_ne!(head(&dir), before, "o commit ph9 deve ser gravado");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_close_refuses_domain_feat_without_phase7() {
    let dir = fixture("feat-dom", "feat/903-nova-regra");
    commit_file(
        &dir,
        "src/lib.rs",
        "pub fn base() {}\npub fn regra() {}\n",
        "feat: nova regra (ref #903 - ph5)",
    );
    let before = head(&dir);
    let (ok, output) = run_close(&dir);
    assert!(!ok, "close de feat em domínio sem ph7 devia falhar: {output}");
    assert!(output.contains("ERR_PHASE7_REQUIRED"), "saída: {output}");
    assert_eq!(head(&dir), before);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_close_accepts_docs_without_phase7() {
    let dir = fixture("docs", "docs/904-ajusta-texto");
    commit_file(
        &dir,
        "docs/a.md",
        "# a\nrevisado\n",
        "docs: ajusta texto (ref #904 - ph3)",
    );
    let before = head(&dir);
    let (ok, output) = run_close(&dir);
    assert!(ok, "close de docs sem ph7 devia fechar: {output}");
    assert_ne!(head(&dir), before);
    let _ = fs::remove_dir_all(&dir);
}
