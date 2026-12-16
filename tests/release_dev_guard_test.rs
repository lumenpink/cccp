//! Fase 4 (vermelho) — ticket #211: guarda de release contra dependência dev.
//!
//! Unidade das peças puras (detecção de prerelease, varredura de manifesto,
//! ordem topológica) e integração da guarda em diretórios fixture, incluindo
//! a recusa do `execute_release_tag` antes de qualquer efeito colateral.

use cccp::release::{
    guard_release_against_dev_deps, manifest_internal_deps, manifest_package_name,
    scan_manifest_dev_deps, stabilization_order, version_req_is_prerelease, DevDependency,
};
use std::fs;
use std::path::PathBuf;

const MANIFESTO_DEV: &str = r#"
[package]
name = "app-exemplo"
version = "0.1.0"

[dependencies]
joaju = { version = "0.3.0-dev.22", registry = "gambi" }
serde = "1.0"
interna = { path = "../interna", version = "0.2.0" }
"#;

const MANIFESTO_ESTAVEL: &str = r#"
[package]
name = "app-exemplo"
version = "0.1.0"

[dependencies]
joaju = { version = "0.3.0", registry = "gambi" }
serde = "1.0"
"#;

#[test]
fn test_version_req_is_prerelease_detects_dev_suffix() {
    assert!(version_req_is_prerelease("0.3.0-dev.22"));
    assert!(version_req_is_prerelease("^0.3.0-dev.22"));
    assert!(version_req_is_prerelease("1.0.0-alpha.1"));
    assert!(version_req_is_prerelease(">=0.2.0-dev, <0.3"));
}

#[test]
fn test_version_req_is_prerelease_accepts_stable() {
    assert!(!version_req_is_prerelease("0.3.0"));
    assert!(!version_req_is_prerelease("^1.0"));
    assert!(!version_req_is_prerelease(">=0.2, <0.3"));
    assert!(!version_req_is_prerelease("*"));
}

#[test]
fn test_scan_finds_gambi_dev_dependency() {
    let found = scan_manifest_dev_deps(MANIFESTO_DEV);
    assert_eq!(found.len(), 1, "ofensores: {found:?}");
    assert_eq!(found[0].name, "joaju");
    assert_eq!(found[0].version_req, "0.3.0-dev.22");
}

#[test]
fn test_scan_ignores_stable_and_external() {
    assert!(scan_manifest_dev_deps(MANIFESTO_ESTAVEL).is_empty());
}

#[test]
fn test_scan_ignores_dev_dependencies_section() {
    let text = r#"
[package]
name = "app"
version = "0.1.0"

[dev-dependencies]
joaju = { version = "0.3.0-dev.22", registry = "gambi" }
"#;
    assert!(
        scan_manifest_dev_deps(text).is_empty(),
        "dev-dependencies não entram no grafo publicado"
    );
}

#[test]
fn test_manifest_package_name_and_internal_deps() {
    assert_eq!(
        manifest_package_name(MANIFESTO_DEV).as_deref(),
        Some("app-exemplo")
    );
    let deps = manifest_internal_deps(MANIFESTO_DEV);
    assert!(deps.contains(&"joaju".to_string()), "deps: {deps:?}");
    assert!(deps.contains(&"interna".to_string()), "deps: {deps:?}");
    assert!(!deps.contains(&"serde".to_string()), "deps: {deps:?}");
}

#[test]
fn test_stabilization_order_dependencies_first() {
    // app -> joaju -> base ; app -> base
    let graph: Vec<(String, Vec<String>)> = vec![
        (
            "app".to_string(),
            vec!["joaju".to_string(), "base".to_string()],
        ),
        ("joaju".to_string(), vec!["base".to_string()]),
        ("base".to_string(), vec![]),
    ];
    let order = stabilization_order(&graph);
    let pos = |n: &str| order.iter().position(|x| x == n).unwrap();
    assert!(pos("base") < pos("joaju"), "ordem: {order:?}");
    assert!(pos("joaju") < pos("app"), "ordem: {order:?}");
}

fn fixture(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cccp-guard211-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for (path, content) in files {
        let full = dir.join(path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, content).unwrap();
    }
    dir
}

#[test]
fn test_guard_refuses_dev_dep_with_order() {
    let dir = fixture("dev", &[("Cargo.toml", MANIFESTO_DEV)]);
    let err = guard_release_against_dev_deps(&dir).expect_err("dev deve ser recusado");
    assert!(err.contains("ERR_RELEASE_DEV_DEPENDENCY"), "erro: {err}");
    assert!(
        err.contains("joaju"),
        "erro deve nomear a dependência: {err}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_guard_accepts_stable_and_non_rust() {
    let dir = fixture("estavel", &[("Cargo.toml", MANIFESTO_ESTAVEL)]);
    assert!(guard_release_against_dev_deps(&dir).is_ok());
    let _ = fs::remove_dir_all(&dir);

    let dir = fixture("sem-rust", &[("README.md", "# x\n")]);
    assert!(
        guard_release_against_dev_deps(&dir).is_ok(),
        "sem Cargo.toml a guarda não se aplica"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_guard_scans_workspace_members() {
    let root = r#"
[workspace]
members = ["app", "libdev"]
"#;
    let app = r#"
[package]
name = "app"
version = "0.1.0"

[dependencies]
libdev = { path = "../libdev", version = "0.1.0" }
"#;
    let libdev = r#"
[package]
name = "libdev"
version = "0.1.0"

[dependencies]
joaju = { version = "0.4.0-dev.3", registry = "gambi" }
"#;
    let dir = fixture(
        "ws",
        &[
            ("Cargo.toml", root),
            ("app/Cargo.toml", app),
            ("libdev/Cargo.toml", libdev),
        ],
    );
    let err = guard_release_against_dev_deps(&dir).expect_err("membro com dev deve recusar");
    assert!(err.contains("joaju"), "erro: {err}");
    assert!(
        err.contains("libdev"),
        "erro deve nomear quem declara: {err}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_execute_release_tag_refuses_before_side_effects() {
    // Repo git mínimo com dependência dev: a recusa vem antes de VERSION/tag.
    let dir = fixture("e2e", &[("Cargo.toml", MANIFESTO_DEV)]);
    let git = |args: &[&str]| {
        std::process::Command::new("git")
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    git(&["init", "-b", "main"]);
    git(&["config", "user.email", "t@t.t"]);
    git(&["config", "user.name", "T"]);
    git(&["add", "-A"]);
    git(&["commit", "-m", "chore: base"]);

    let options = cccp::release::ReleaseTagOptions {
        version: Some("1.0.0".to_string()),
        ..Default::default()
    };
    let err = cccp::release::execute_release_tag(&dir, &options)
        .expect_err("release com dependência dev deve ser recusada");
    assert!(err.contains("ERR_RELEASE_DEV_DEPENDENCY"), "erro: {err}");
    assert!(
        !dir.join("VERSION").exists(),
        "VERSION não pode ser escrito antes da guarda"
    );
    let tags = git(&["tag", "--list"]);
    assert!(
        String::from_utf8_lossy(&tags.stdout).trim().is_empty(),
        "nenhuma tag pode ser criada"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_dev_dependency_struct_carries_context() {
    let d = DevDependency {
        name: "joaju".to_string(),
        version_req: "0.3.0-dev.22".to_string(),
        declared_by: "app-exemplo".to_string(),
    };
    assert_eq!(d.name, "joaju");
    assert_eq!(d.declared_by, "app-exemplo");
}
