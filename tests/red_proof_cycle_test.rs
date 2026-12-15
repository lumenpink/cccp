//! Acceptance test for cccp#207 (spec docs/spec-207): drives the compiled
//! binary through a real DD-TDD cycle in a fixture Rust crate and proves:
//! - a test that is born green is BARRED at phase 4;
//! - a legitimately red test ADVANCES at phase 4 and leaves a verifiable
//!   `Red-Proof:` trailer in the commit;
//! - phase 5 is BARRED while the test is still red and ADVANCES once green.

use std::fs;
use std::path::Path;
use std::process::Command;

fn cccp_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_cccp"))
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git falhou ao executar");
    assert!(
        out.status.success(),
        "git {:?} falhou: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn cccp(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = cccp_bin()
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .expect("cccp falhou ao executar");
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    (out.status.success(), text)
}

fn write(dir: &Path, rel: &str, content: &str) {
    let path = dir.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("criar diretório pai");
    }
    fs::write(&path, content).expect("escrever arquivo");
}

#[test]
fn test_red_proof_cycle_bars_born_green_and_advances_legit_red() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    // --- Fixture: crate Rust mínimo com git ---
    git(dir, &["init", "--initial-branch=main"]);
    git(dir, &["config", "user.name", "Test Comrade"]);
    git(dir, &["config", "user.email", "comrade@gosplan.su"]);
    write(
        dir,
        "Cargo.toml",
        "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(
        dir,
        "src/lib.rs",
        "pub fn somar(a: i32, b: i32) -> i32 {\n    a + b\n}\n",
    );
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-m", "chore: init fixture"]);
    git(dir, &["checkout", "-b", "feat/999-prova-de-vermelho"]);

    // --- Fase 3 via binário ---
    write(dir, "docs/spec.md", "# Spec do ciclo de prova\n");
    git(dir, &["add", "docs/spec.md"]);
    let (ok, out) = cccp(dir, &["commit", "-p", "3", "spec do ciclo de prova"]);
    assert!(ok, "ph3 deve avançar: {}", out);
    let ph3_sha = git(dir, &["rev-parse", "HEAD"]);

    // --- Fase 4 com teste que já nasce verde: deve ser BARRADO ---
    write(
        dir,
        "tests/verde_test.rs",
        "#[test]\nfn test_somar_ok() {\n    assert_eq!(fixture::somar(2, 2), 4);\n}\n",
    );
    git(dir, &["add", "tests/verde_test.rs"]);
    let (ok, out) = cccp(dir, &["commit", "-p", "4", "teste que nasce verde"]);
    assert!(!ok, "ph4 com teste verde deve ser barrado: {}", out);
    assert!(
        out.contains("ERR_RED_PROOF_BORN_GREEN"),
        "saída deve nomear o erro: {}",
        out
    );
    assert_eq!(
        git(dir, &["rev-parse", "HEAD"]),
        ph3_sha,
        "nenhum commit pode ser gravado quando a prova barra"
    );
    git(dir, &["reset", "-q"]);
    fs::remove_file(dir.join("tests/verde_test.rs")).expect("remover teste verde");

    // --- Fase 4 com teste vermelho legítimo: deve AVANÇAR com trailer ---
    write(
        dir,
        "tests/dobro_test.rs",
        "#[test]\nfn test_dobro() {\n    assert_eq!(fixture::dobro(3), 6);\n}\n",
    );
    git(dir, &["add", "tests/dobro_test.rs"]);
    let (ok, out) = cccp(dir, &["commit", "-p", "4", "teste do dobro"]);
    assert!(ok, "ph4 com teste vermelho deve avançar: {}", out);
    let ph4_sha = git(dir, &["rev-parse", "HEAD"]);
    assert_ne!(ph4_sha, ph3_sha);
    let ph4_msg = git(dir, &["log", "-1", "--format=%B"]);
    assert!(
        ph4_msg.contains("Red-Proof:"),
        "commit ph4 deve carregar o trailer: {}",
        ph4_msg
    );
    assert!(
        ph4_msg.contains("failed=test_dobro"),
        "trailer deve listar o teste vermelho: {}",
        ph4_msg
    );
    assert!(
        ph4_msg.contains(&format!("pre={}", &ph3_sha[..12])),
        "trailer deve apontar o pai (árvore anterior): {}",
        ph4_msg
    );

    // --- Fase 5 ainda vermelha: deve ser BARRADA ---
    write(
        dir,
        "src/lib.rs",
        "pub fn somar(a: i32, b: i32) -> i32 {\n    a + b\n}\n\n// comentario sem implementar o dobro\n",
    );
    git(dir, &["add", "src/lib.rs"]);
    let (ok, out) = cccp(dir, &["commit", "-p", "5", "implementacao parcial"]);
    assert!(!ok, "ph5 com teste ainda vermelho deve barrar: {}", out);
    assert!(
        out.contains("ERR_RED_PROOF_STILL_RED"),
        "saída deve nomear o erro: {}",
        out
    );
    assert_eq!(git(dir, &["rev-parse", "HEAD"]), ph4_sha);
    git(dir, &["reset", "-q"]);
    git(dir, &["checkout", "--", "src/lib.rs"]);

    // --- Fase 5 verde: deve AVANÇAR ---
    write(
        dir,
        "src/lib.rs",
        "pub fn somar(a: i32, b: i32) -> i32 {\n    a + b\n}\n\npub fn dobro(x: i32) -> i32 {\n    x * 2\n}\n",
    );
    git(dir, &["add", "src/lib.rs"]);
    let (ok, out) = cccp(dir, &["commit", "-p", "5", "implementa o dobro"]);
    assert!(ok, "ph5 com teste verde deve avançar: {}", out);
    assert_ne!(git(dir, &["rev-parse", "HEAD"]), ph4_sha);
}
