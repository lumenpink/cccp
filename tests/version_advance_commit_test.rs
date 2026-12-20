//! Ticket #228 — o caminho de commit do cccp avança o VERSION sem depender
//! de hook (spec-228). Estes testes exercitam `execute_commit` (usado por
//! `cccp commit`, pelo assistente interativo e por `handle_close`) em repos
//! temporários, com e sem hook pre-commit instalado.

use cccp::cli::CloseArgs;
use cccp::commit_exec::{execute_commit, CommitOptions};
use cccp::cultural::Theme;
use cccp::ddtdd::handle_close;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;
use tempfile::TempDir;

// As variáveis de ambiente das guardas (CCCP_RELEASE_TAG / HOOK_ACTIVE) são
// globais ao processo: os testes desta suíte rodam serializados.
static ENV_LOCK: Mutex<()> = Mutex::new(());

fn env_lock() -> std::sync::MutexGuard<'static, ()> {
    ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn git(p: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(p)
        .output()
        .unwrap_or_else(|e| panic!("git {:?} falhou: {}", args, e));
    assert!(
        out.status.success(),
        "git {:?} -> {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn setup_repo() -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path();
    git(p, &["init", "-b", "main"]);
    git(p, &["config", "user.name", "Gosplan Auditor"]);
    git(p, &["config", "user.email", "auditor@gosplan.su"]);
    git(p, &["config", "commit.gpgsign", "false"]);
    dir
}

/// Repo com um commit inicial carregando VERSION + package.json em dev.1.
fn seed_initial_commit(p: &Path) {
    fs::write(p.join("VERSION"), "0.1.0-dev.1\n").unwrap();
    fs::write(
        p.join("package.json"),
        "{\n  \"name\": \"fixture\",\n  \"version\": \"0.1.0-dev.1\"\n}\n",
    )
    .unwrap();
    git(p, &["add", "VERSION", "package.json"]);
    git(p, &["commit", "-m", "chore: initial setup"]);
}

fn stage_change(p: &Path) {
    fs::write(p.join("file.txt"), "hello\n").unwrap();
    git(p, &["add", "file.txt"]);
}

fn commit_opts(p: &Path) -> CommitOptions {
    CommitOptions {
        all: false,
        sign: false,
        no_sign: true,
        dry_run: false,
        force: false,
        dir: Some(p.to_path_buf()),
    }
}

fn head_version(p: &Path) -> String {
    git(p, &["show", "HEAD:VERSION"])
}

fn head_files(p: &Path) -> String {
    git(p, &["show", "--name-only", "--pretty=format:", "HEAD"])
}

fn commit_count(p: &Path) -> String {
    git(p, &["rev-list", "--count", "HEAD"])
}

fn clean_guard_env() {
    std::env::remove_var("CCCP_RELEASE_TAG");
    std::env::remove_var("HOOK_ACTIVE");
}

/// (a) Sem hooks (`core.hooksPath=/dev/null`), o commit via cccp avança o
/// VERSION exatamente um dev.<N> e leva VERSION + manifesto no mesmo commit.
#[test]
fn test_commit_without_hook_advances_version_once() {
    let _guard = env_lock();
    clean_guard_env();
    let repo = setup_repo();
    let p = repo.path();
    git(p, &["config", "core.hooksPath", "/dev/null"]);
    seed_initial_commit(p);
    stage_change(p);

    let theme = Theme::init(true);
    let code = execute_commit("feat: nova capacidade", &commit_opts(p), &theme).unwrap();
    assert_eq!(code, 0);

    let version = head_version(p);
    assert!(
        version.contains("dev.2"),
        "VERSION deveria avançar para dev.2, veio: {}",
        version
    );
    assert!(
        !version.contains("dev.3"),
        "VERSION não pode pular número: {}",
        version
    );
    let files = head_files(p);
    assert!(files.contains("VERSION"), "commit sem VERSION: {}", files);
    assert!(
        files.contains("package.json"),
        "commit sem manifesto sincronizado: {}",
        files
    );
    let manifest = git(p, &["show", "HEAD:package.json"]);
    assert!(
        manifest.contains("dev.2"),
        "package.json não sincronizou: {}",
        manifest
    );
    assert_eq!(commit_count(p), "2");
}

/// (b) Com hook presente, comando + hook produzem um único avanço
/// (idempotência), sem commit extra nem número pulado.
///
/// Nota de ambiente: nesta VM o git nunca executa hooks de repositório
/// (é exatamente a condição do ticket), então o hook é representado pela
/// invocação direta do seu ponto de entrada, `run_pre_commit`, na ordem
/// em que o git o chamaria em relação ao commit do comando.
#[test]
fn test_commit_with_hook_advances_version_exactly_once() {
    let _guard = env_lock();
    clean_guard_env();
    std::env::set_var("CCCP_MAESTRO_ACTIVE", "1");
    let repo = setup_repo();
    let p = repo.path();
    seed_initial_commit(p);
    stage_change(p);

    // O hook roda primeiro sobre o mesmo estado pré-commit (como o git
    // faria ao executar o commit disparado por outro caminho)...
    let theme = Theme::init(true);
    let git_repo = cccp::git::GitRepo::open(Some(p)).unwrap();
    let code = cccp::hook_runner::run_pre_commit(&git_repo, &theme, 0).unwrap();
    assert_eq!(code, 0);

    // ...e o caminho de commit do cccp roda em seguida: o segundo avanço
    // tem de ser no-op, com o commit saindo uma única vez.
    let code = execute_commit("feat: nova capacidade", &commit_opts(p), &theme).unwrap();
    assert_eq!(code, 0);

    let version = head_version(p);
    assert!(
        version.contains("dev.2") && !version.contains("dev.3"),
        "com hook, o avanço deve ser único (dev.2): {}",
        version
    );
    assert_eq!(commit_count(p), "2", "não pode existir commit extra");
    std::env::remove_var("CCCP_MAESTRO_ACTIVE");
}

/// (c) `cccp close` (ph9) avança o VERSION pelo mesmo caminho de commit.
#[test]
fn test_close_advances_version_via_same_path() {
    let _guard = env_lock();
    clean_guard_env();
    let repo = setup_repo();
    let p = repo.path();
    git(p, &["config", "core.hooksPath", "/dev/null"]);
    seed_initial_commit(p);
    git(p, &["checkout", "-b", "feat/999-fechamento-teste"]);
    stage_change(p);

    let theme = Theme::init(true);
    let args = CloseArgs {
        summary: "conclui a capacidade de teste".to_string(),
        body: Some(
            "[Summary]:\nFechamento do ticket de teste.\n\n[Solution]:\nCapacidade implementada e coberta por testes automatizados.\n\n[Validation]:\nSuíte executada com sucesso no repositório de teste."
                .to_string(),
        ),
        editor: false,
    };
    let code = handle_close(&args, Some(p), &theme);
    assert_eq!(code, std::process::ExitCode::SUCCESS);

    let subject = git(p, &["log", "-1", "--pretty=format:%s"]);
    assert!(
        subject.contains("(closes #999 - ph9)"),
        "commit de fechamento inesperado: {}",
        subject
    );
    let version = head_version(p);
    assert!(
        version.contains("dev.2") && !version.contains("dev.3"),
        "close deveria avançar para dev.2: {}",
        version
    );
    assert!(head_files(p).contains("VERSION"));
}

/// (e) Falha no avanço (stage impossível: `.git/index.lock` presente)
/// aborta o commit com erro — nada de commitar em silêncio com a versão
/// errada no caminho canônico.
#[test]
fn test_commit_aborts_when_version_advance_fails() {
    let _guard = env_lock();
    clean_guard_env();
    let repo = setup_repo();
    let p = repo.path();
    git(p, &["config", "core.hooksPath", "/dev/null"]);
    seed_initial_commit(p);
    stage_change(p);

    // Trava o índice: o `git add` do avanço vai falhar (Failed).
    fs::write(p.join(".git/index.lock"), "").unwrap();

    let theme = Theme::init(true);
    let result = execute_commit("feat: nao deveria commitar", &commit_opts(p), &theme);
    assert!(
        result.is_err(),
        "falha de avanço deve abortar com Err, veio: {:?}",
        result
    );
    assert_eq!(commit_count(p), "1", "nenhum commit pode nascer");
}

/// (d) Com `CCCP_RELEASE_TAG=1`, o commit via cccp preserva a versão limpa
/// gravada pelo `cccp tag` (a guarda vale também fora do hook).
#[test]
fn test_commit_with_release_tag_guard_preserves_version() {
    let _guard = env_lock();
    clean_guard_env();
    std::env::set_var("CCCP_RELEASE_TAG", "1");
    let repo = setup_repo();
    let p = repo.path();
    git(p, &["config", "core.hooksPath", "/dev/null"]);
    seed_initial_commit(p);
    stage_change(p);

    let theme = Theme::init(true);
    let code = execute_commit("chore: release fixture", &commit_opts(p), &theme).unwrap();
    assert_eq!(code, 0);

    std::env::remove_var("CCCP_RELEASE_TAG");
    assert_eq!(
        head_version(p),
        "0.1.0-dev.1",
        "CCCP_RELEASE_TAG=1 deve preservar o VERSION sem avanço"
    );
    assert!(!head_files(p).contains("VERSION"));
}
