use cccp::release::{execute_release_tag, generate_changelog, ReleaseTagOptions};
use std::fs;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn test_generate_changelog_groups_conventional_commits() {
    let commits = vec![
        "feat(core): nova funcionalidade de busca",
        "fix(ui): corrigir alinhamento de botoes",
        "docs(readme): atualizar guia de instalacao",
        "chore(deps): atualizar dependencias",
        "feat(api)!: breaking change na rota de usuarios",
    ];

    let changelog = generate_changelog("0.4.0", "2026-10-14", &commits);

    assert!(changelog.contains("## [0.4.0] - 2026-10-14"));
    assert!(changelog.contains("### Features"));
    assert!(changelog.contains("- **core:** nova funcionalidade de busca"));
    assert!(changelog.contains("- **api:** breaking change na rota de usuarios"));
    assert!(changelog.contains("### Bug Fixes"));
    assert!(changelog.contains("- **ui:** corrigir alinhamento de botoes"));
    assert!(changelog.contains("### Documentation"));
    assert!(changelog.contains("- **readme:** atualizar guia de instalacao"));
}

#[test]
fn test_execute_release_tag_end_to_end() {
    let dir = tempdir().expect("tempdir");
    let repo_dir = dir.path();

    // Inicia um repo git temporário hermético
    Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(repo_dir)
        .output()
        .expect("git init");
    Command::new("git")
        .args(["config", "user.name", "Gosplan Test"])
        .current_dir(repo_dir)
        .output()
        .expect("config name");
    Command::new("git")
        .args(["config", "user.email", "test@gosplan.su"])
        .current_dir(repo_dir)
        .output()
        .expect("config email");

    // Cria commit inicial
    fs::write(repo_dir.join("VERSION"), "0.3.0-dev.10\n").expect("write version");
    Command::new("git")
        .args(["add", "VERSION"])
        .current_dir(repo_dir)
        .output()
        .expect("add");
    Command::new("git")
        .args(["commit", "-m", "feat: initial commit"])
        .current_dir(repo_dir)
        .output()
        .expect("commit");

    let options = ReleaseTagOptions {
        version: Some("0.4.0".to_string()),
        title: Some("Calendario e releases estaveis".to_string()),
        message: None,
        no_v: false,
        sign: false,
        publish: false,
    };

    let result = execute_release_tag(repo_dir, &options);
    assert!(
        result.is_ok(),
        "Execução de release tag deve suceder: {:?}",
        result.err()
    );

    // 1. VERSION deve conter versão limpa (sem -dev)
    let version_content = fs::read_to_string(repo_dir.join("VERSION")).expect("read VERSION");
    assert_eq!(version_content.trim(), "0.4.0");

    // 2. CHANGELOG.md deve existir e conter a versão
    let changelog_content =
        fs::read_to_string(repo_dir.join("CHANGELOG.md")).expect("read CHANGELOG");
    assert!(changelog_content.contains("## [0.4.0]"));

    // 3. A tag Git v0.4.0 deve existir
    let tag_output = Command::new("git")
        .args(["tag", "-l", "v0.4.0"])
        .current_dir(repo_dir)
        .output()
        .expect("git tag -l");
    let tag_name = String::from_utf8_lossy(&tag_output.stdout)
        .trim()
        .to_string();
    assert_eq!(tag_name, "v0.4.0");
}

#[test]
fn test_pre_commit_respects_cccp_release_tag_guard() {
    let dir = tempdir().expect("tempdir");
    let repo_dir = dir.path();

    Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(repo_dir)
        .output()
        .expect("git init");
    Command::new("git")
        .args(["config", "user.name", "Gosplan Test"])
        .current_dir(repo_dir)
        .output()
        .expect("config name");
    Command::new("git")
        .args(["config", "user.email", "test@gosplan.su"])
        .current_dir(repo_dir)
        .output()
        .expect("config email");

    fs::write(repo_dir.join("VERSION"), "3.2.0\n").expect("write VERSION");
    fs::write(
        repo_dir.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"3.2.0\"\nedition = \"2021\"\n",
    )
    .expect("write Cargo.toml");
    Command::new("git")
        .args(["add", "VERSION", "Cargo.toml"])
        .current_dir(repo_dir)
        .output()
        .expect("git add");
    Command::new("git")
        .args(["commit", "-m", "feat: initial commit"])
        .current_dir(repo_dir)
        .output()
        .expect("git commit");

    // Com CCCP_RELEASE_TAG=1, pre-commit deve preservar VERSION e Cargo.toml limpos
    let out_guard = Command::new(env!("CARGO_BIN_EXE_cccp"))
        .args(["hook", "pre-commit"])
        .env("CCCP_MAESTRO_ACTIVE", "1")
        .env("CCCP_RELEASE_TAG", "1")
        .current_dir(repo_dir)
        .output()
        .expect("run cccp hook pre-commit with guard");
    assert!(
        out_guard.status.success(),
        "pre-commit com CCCP_RELEASE_TAG=1 deve suceder: {}",
        String::from_utf8_lossy(&out_guard.stderr)
    );
    assert_eq!(
        fs::read_to_string(repo_dir.join("VERSION"))
            .expect("read VERSION")
            .trim(),
        "3.2.0",
        "VERSION deve permanecer limpa com CCCP_RELEASE_TAG=1"
    );
    assert!(
        fs::read_to_string(repo_dir.join("Cargo.toml"))
            .expect("read Cargo.toml")
            .contains("version = \"3.2.0\""),
        "Cargo.toml deve permanecer limpo com CCCP_RELEASE_TAG=1"
    );

    // Contraste/mutação: sem CCCP_RELEASE_TAG, pre-commit continua gerando -dev.
    let out_dev = Command::new(env!("CARGO_BIN_EXE_cccp"))
        .args(["hook", "pre-commit"])
        .env("CCCP_MAESTRO_ACTIVE", "1")
        .env_remove("CCCP_RELEASE_TAG")
        .current_dir(repo_dir)
        .output()
        .expect("run cccp hook pre-commit without guard");
    assert!(out_dev.status.success());
    assert!(
        fs::read_to_string(repo_dir.join("VERSION"))
            .expect("read VERSION")
            .contains("-dev."),
        "Sem CCCP_RELEASE_TAG, pre-commit deve manter o comportamento normal de gerar -dev."
    );
}

#[test]
fn test_execute_release_tag_with_active_pre_commit_hook_preserves_clean_version() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempdir().expect("tempdir");
    let repo_dir = dir.path();

    Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(repo_dir)
        .output()
        .expect("git init");
    Command::new("git")
        .args(["config", "user.name", "Gosplan Test"])
        .current_dir(repo_dir)
        .output()
        .expect("config name");
    Command::new("git")
        .args(["config", "user.email", "test@gosplan.su"])
        .current_dir(repo_dir)
        .output()
        .expect("config email");

    fs::write(repo_dir.join("VERSION"), "0.3.0-dev.1\n").expect("write VERSION");
    fs::write(
        repo_dir.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.3.0-dev.1\"\nedition = \"2021\"\n",
    )
    .expect("write Cargo.toml");
    Command::new("git")
        .args(["add", "VERSION", "Cargo.toml"])
        .current_dir(repo_dir)
        .output()
        .expect("git add");
    Command::new("git")
        .args(["commit", "-m", "feat: initial commit"])
        .current_dir(repo_dir)
        .output()
        .expect("git commit");

    // Instala hook pre-commit ativo invocando o binário cccp compilado neste build
    let hook_path = repo_dir.join(".git/hooks/pre-commit");
    let hook_script = format!(
        "#!/bin/sh\nexec \"{}\" hook pre-commit \"$@\"\n",
        env!("CARGO_BIN_EXE_cccp")
    );
    fs::write(&hook_path, hook_script).expect("write pre-commit hook");
    let mut perms = fs::metadata(&hook_path).expect("metadata").permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&hook_path, perms).expect("chmod +x pre-commit hook");

    let options = ReleaseTagOptions {
        version: Some("0.4.0".to_string()),
        title: Some("Release limpa".to_string()),
        message: None,
        no_v: false,
        sign: false,
        publish: false,
    };

    let result = execute_release_tag(repo_dir, &options);
    assert!(
        result.is_ok(),
        "execute_release_tag com pre-commit ativo deve suceder: {:?}",
        result.err()
    );

    let tag_version = Command::new("git")
        .args(["show", "v0.4.0^{commit}:VERSION"])
        .current_dir(repo_dir)
        .output()
        .expect("git show VERSION");
    assert_eq!(
        String::from_utf8_lossy(&tag_version.stdout).trim(),
        "0.4.0",
        "Commit da tag v0.4.0 deve registrar VERSION limpa (sem -dev)"
    );

    let tag_cargo = Command::new("git")
        .args(["show", "v0.4.0^{commit}:Cargo.toml"])
        .current_dir(repo_dir)
        .output()
        .expect("git show Cargo.toml");
    let cargo_str = String::from_utf8_lossy(&tag_cargo.stdout);
    assert!(
        cargo_str.contains("version = \"0.4.0\"") && !cargo_str.contains("-dev."),
        "Commit da tag v0.4.0 deve registrar Cargo.toml limpo, mas tinha:\n{}",
        cargo_str
    );
}
