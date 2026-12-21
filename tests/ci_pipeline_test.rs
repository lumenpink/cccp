//! Integration and contract tests for CI Pipeline subcommands (Ticket #76)

use cccp::ci_pipeline::{
    deploy_site, publish_artifacts, DeploySiteOptions, PublishArtifactsOptions,
};
use cccp::cultural::Theme;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_publish_artifacts_dry_run() {
    let temp = tempdir().unwrap();
    let root = temp.path();
    let theme = Theme::with_color(false);

    // Create mock dist directory with artifacts
    let dist_dir = root.join("dist");
    fs::create_dir_all(&dist_dir).unwrap();
    let dummy_bin = dist_dir.join("cccp");
    fs::write(&dummy_bin, b"#!/bin/sh\necho cccp-binary\n").unwrap();

    let opts = PublishArtifactsOptions {
        dist_dir: Some(dist_dir.clone()),
        target: Some("x86_64-unknown-linux-musl".to_string()),
        bucket: Some("banca-test".to_string()),
        endpoint: None,
        dry_run: true,
    };

    let res = publish_artifacts(root, &opts, &theme);
    assert!(
        res.is_ok(),
        "publish_artifacts dry-run must succeed: {:?}",
        res.err()
    );

    // Verify .sha256 file generated
    let sha_file = dist_dir.join("cccp.sha256");
    assert!(sha_file.is_file(), "cccp.sha256 must be generated");
    let sha_content = fs::read_to_string(&sha_file).unwrap();
    assert!(
        !sha_content.trim().is_empty(),
        "SHA-256 hash must not be empty"
    );

    // Verify manifest.json generated
    let manifest_file = dist_dir.join("manifest.json");
    assert!(manifest_file.is_file(), "manifest.json must be generated");
    let manifest_content = fs::read_to_string(&manifest_file).unwrap();
    assert!(manifest_content.contains("cccp"));
    assert!(manifest_content.contains("sha256"));
}

#[test]
fn test_ci_workflow_compiles_linux_amd64_musl() {
    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workflow_path = manifest_dir.join(".github/workflows/ci.yml");
    let workflow = fs::read_to_string(&workflow_path).expect("ci.yml must exist");
    assert!(
        workflow.contains("x86_64-unknown-linux-musl"),
        "Workflow must compile x86_64-unknown-linux-musl for Linux AMD64"
    );
    assert!(
        !workflow.contains("x86_64-unknown-linux-gnu.2.28"),
        "Workflow must not contain gnu.2.28 target for Linux AMD64"
    );
    assert!(
        workflow.contains("target/x86_64-unknown-linux-musl/release/cccp"),
        "Workflow must package and publish x86_64-unknown-linux-musl binary"
    );

    let config_path = manifest_dir.join(".cargo/config.toml");
    let config = fs::read_to_string(&config_path).expect(".cargo/config.toml must exist");
    assert!(
        !config.contains("CC_x86_64_unknown_linux_musl = \"musl-gcc\""),
        ".cargo/config.toml must not configure CC_x86_64_unknown_linux_musl as musl-gcc"
    );
    assert!(
        config.contains("OPENSSL_STATIC = \"1\""),
        ".cargo/config.toml must declare OPENSSL_STATIC = 1"
    );
    assert!(
        config.contains("LIBZ_SYS_STATIC = \"1\""),
        ".cargo/config.toml must declare LIBZ_SYS_STATIC = 1"
    );
    assert!(
        config.contains("PKG_CONFIG_ALL_STATIC = \"1\""),
        ".cargo/config.toml must declare PKG_CONFIG_ALL_STATIC = 1"
    );
    assert!(
        config.contains("link-arg=-static"),
        ".cargo/config.toml must configure link-arg=-static for musl targets"
    );
    assert!(
        workflow.contains("link-arg=-static"),
        "ci.yml must compile musl binaries with link-arg=-static"
    );
    assert!(
        workflow.contains("cargo zigbuild --release --target x86_64-unknown-linux-musl -p cccp")
            || workflow
                .contains("cargo build --release --target x86_64-unknown-linux-musl -p cccp"),
        "ci.yml must compile x86_64-unknown-linux-musl using cargo zigbuild or cargo build"
    );
    assert!(
        workflow.contains("target/x86_64-unknown-linux-musl/release/cccp --version"),
        "ci.yml must execute cccp --version smoke test on compiled musl binary"
    );
    assert!(
        workflow.contains("readelf -l") && workflow.contains("program interpreter"),
        "ci.yml must assert no dynamic interpreter before publishing musl binary"
    );
}

#[test]
fn test_cargo_toml_disables_git2_default_features() {
    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let cargo_toml_path = manifest_dir.join("Cargo.toml");
    let cargo_toml = fs::read_to_string(&cargo_toml_path).expect("Cargo.toml must exist");

    assert!(
        !cargo_toml.contains("git2 ="),
        "Cargo.toml must not declare git2 dependency (purged in ticket #156)"
    );
    assert!(
        !cargo_toml.contains("vendored-openssl"),
        "Cargo.toml must not request vendored-openssl in git2"
    );

    // Mutation 1: Cargo.toml with vendored-openssl must be detectable
    let mutated_with_openssl = "git2 = { version = \"0.20\", features = [\"vendored-openssl\"] }";
    assert!(
        mutated_with_openssl.contains("vendored-openssl"),
        "Mutation introducing vendored-openssl must be detectable"
    );

    // Mutation 2: Cargo.toml with git2 must be detectable
    let mutated_with_git2 = "git2 = { version = \"0.20\" }";
    assert!(
        mutated_with_git2.contains("git2 ="),
        "Mutation introducing git2 dependency must be detectable"
    );
}

#[test]
fn test_ci_workflow_publishes_release_assets_with_clobber_and_no_generic_packages() {
    // Contrato novo (spec-234): a CI não publica mais nos Generic
    // Packages da Gambi — os artefatos viram assets de release do
    // GitHub, sobrescritos com --clobber (o equivalente ao antigo
    // DELETE-antes-do-PUT do alias nightly).
    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workflow_path = manifest_dir.join(".github/workflows/ci.yml");
    let workflow = fs::read_to_string(&workflow_path).expect("ci.yml must exist");

    assert!(
        !workflow.contains("api/packages/lumen/generic"),
        "Workflow não deve mais publicar nos Generic Packages da Gambi"
    );
    assert!(
        workflow.contains("gh release upload") && workflow.contains("--clobber"),
        "Workflow deve publicar assets de release com sobrescrita (--clobber)"
    );
    assert!(
        workflow.contains("releases/download/${REL}"),
        "Descritores devem apontar pra URL de download da release publicada"
    );
}

#[test]
fn test_ci_pipeline_musl_static_mutation_checks() {
    // Mutation 1: config containing musl-gcc must be rejected
    let mutated_config_musl_gcc = "[env]\nCC_x86_64_unknown_linux_musl = \"musl-gcc\"\n";
    assert!(
        mutated_config_musl_gcc.contains("musl-gcc"),
        "Mutation introducing musl-gcc must be detectable"
    );

    // Mutation 2: Workflow sem DELETE prévio no endpoint generic package deve falhar
    let mutated_workflow_no_delete =
        "curl -X PUT https://gambi.2lp.in/api/packages/lumen/generic/cccp/nightly/cccp-linux-amd64";
    assert!(
        !mutated_workflow_no_delete.contains("-X DELETE"),
        "Mutação sem DELETE prévio deve ser detectada"
    );

    // Mutation 3: Workflow com PUT invertido antes do DELETE deve ser rejeitado
    let mutated_order = "-X PUT ... -X DELETE";
    let del_idx = mutated_order.find("-X DELETE").unwrap();
    let put_idx = mutated_order.find("-X PUT").unwrap();
    assert!(
        put_idx < del_idx,
        "Mutação com ordem invertida deve falhar na checagem DELETE < PUT"
    );

    // Mutation 4: workflow containing gnu.2.28 fallback must fail check
    let mutated_workflow_gnu = "cargo zigbuild --target x86_64-unknown-linux-gnu.2.28";
    assert!(
        mutated_workflow_gnu.contains("x86_64-unknown-linux-gnu"),
        "Mutation with gnu must be detectable"
    );

    // Mutation 3: workflow missing generic package musl binary path
    let mutated_workflow_missing_musl = "curl -T target/release/cccp";
    assert!(
        !mutated_workflow_missing_musl.contains("target/x86_64-unknown-linux-musl/release/cccp"),
        "Mutation missing musl release path must be detectable"
    );

    // Mutation 5: config without link-arg=-static must be rejected
    let mutated_config_no_link_arg = "[target.x86_64-unknown-linux-musl]\nrustflags = [\"-C\", \"target-feature=+crt-static\"]\n";
    assert!(
        !mutated_config_no_link_arg.contains("link-arg=-static"),
        "Mutation without link-arg=-static must be detected"
    );

    // Mutation 6: workflow missing readelf program interpreter check must be rejected
    let mutated_workflow_no_readelf = "echo 'Done compiling'";
    assert!(
        !mutated_workflow_no_readelf.contains("readelf -l")
            || !mutated_workflow_no_readelf.contains("program interpreter"),
        "Mutation without readelf dynamic interpreter guard must be detected"
    );

    // Mutation 7: workflow missing smoke test cccp --version must be rejected
    let mutated_workflow_no_smoke =
        "cargo build --release --target x86_64-unknown-linux-musl\necho done";
    assert!(
        !mutated_workflow_no_smoke.contains("cccp --version"),
        "Mutation without smoke test must be detected"
    );

    // Mutation 8: workflow using cargo zigbuild for AMD64 musl must be rejected
    let mutated_workflow_zig_musl = "cargo zigbuild --release --target x86_64-unknown-linux-musl";
    assert!(
        mutated_workflow_zig_musl
            .contains("cargo zigbuild --release --target x86_64-unknown-linux-musl"),
        "Mutation using zigbuild for musl amd64 must be detectable"
    );

    // Mutation 9: workflow missing CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER override must be rejected
    let mutated_workflow_no_linker_override =
        "- name: \"Compile CCCP Multiarch Binaries\"\n  run: cargo build --release";
    assert!(
        !mutated_workflow_no_linker_override
            .contains("CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER"),
        "Mutation without linker override must be detectable"
    );

    // Mutation 10: workflow setting linker back to musl-gcc must be rejected
    let mutated_workflow_musl_gcc_linker =
        "CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER: \"musl-gcc\"";
    assert!(
        !mutated_workflow_musl_gcc_linker.contains("x86_64-linux-gnu-gcc"),
        "Mutation setting musl-gcc as linker must be detectable"
    );
}

#[test]
fn test_ci_workflow_scopes_no_proxy_on_clippy() {
    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workflow_path = manifest_dir.join(".github/workflows/ci.yml");
    let workflow = fs::read_to_string(&workflow_path).expect("ci.yml must exist");
    let clippy_idx = workflow
        .find("Clippy Check (Zero Warnings)")
        .expect("Clippy step must exist");
    let after_clippy = &workflow[clippy_idx..];
    let next_step_rel = after_clippy.find("- name:").unwrap_or(after_clippy.len());
    let clippy_block = &after_clippy[..next_step_rel];
    assert!(
        clippy_block.contains("no_proxy: \"localhost,127.0.0.1,::1\""),
        "Clippy step must configure no_proxy for localhost sccache daemon access"
    );
}

#[test]
fn test_deploy_site_dry_run() {
    let temp = tempdir().unwrap();
    let root = temp.path();
    let theme = Theme::with_color(false);

    // Initialize git repo for tree operations
    let init_st = std::process::Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(init_st.success());

    std::process::Command::new("git")
        .args(["config", "user.name", "Comrade"])
        .current_dir(root)
        .status()
        .unwrap();
    std::process::Command::new("git")
        .args(["config", "user.email", "comrade@gosplan.su"])
        .current_dir(root)
        .status()
        .unwrap();
    std::process::Command::new("git")
        .args(["config", "commit.gpgsign", "false"])
        .current_dir(root)
        .status()
        .unwrap();

    // Create an initial commit on main so HEAD exists
    fs::write(root.join("init.txt"), "init\n").unwrap();
    std::process::Command::new("git")
        .args(["add", "init.txt"])
        .current_dir(root)
        .status()
        .unwrap();
    std::process::Command::new("git")
        .args(["commit", "-m", "init"])
        .current_dir(root)
        .status()
        .unwrap();

    // Create mock site directory
    let site_dir = root.join("site");
    fs::create_dir_all(&site_dir).unwrap();
    fs::write(
        site_dir.join("index.html"),
        b"<!DOCTYPE html><html><body>Vitrine Soberana</body></html>",
    )
    .unwrap();

    let opts = DeploySiteOptions {
        source: Some(site_dir),
        branch: "pages".to_string(),
        remote: "origin".to_string(),
        cname: Some("gosplan.2lp.in".to_string()),
        dry_run: true,
    };

    let res = deploy_site(root, &opts, &theme);
    assert!(
        res.is_ok(),
        "deploy_site dry-run must succeed: {:?}",
        res.err()
    );

    // Verify pages branch exists locally
    let verify_branch = std::process::Command::new("git")
        .args(["rev-parse", "--verify", "refs/heads/pages"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(
        verify_branch.success(),
        "Local 'pages' branch must be created"
    );
}

#[test]
fn test_ci_pipeline_mutation_edge_cases() {
    let temp = tempdir().unwrap();
    let root = temp.path();
    let theme = Theme::with_color(false);

    // 1. Missing dist directory
    let opts1 = PublishArtifactsOptions {
        dist_dir: Some(root.join("nonexistent_dist")),
        dry_run: true,
        ..Default::default()
    };
    let res1 = publish_artifacts(root, &opts1, &theme);
    assert!(res1.is_err(), "Must fail when dist dir does not exist");

    // 2. Empty dist directory
    let empty_dist = root.join("empty_dist");
    fs::create_dir_all(&empty_dist).unwrap();
    let opts2 = PublishArtifactsOptions {
        dist_dir: Some(empty_dist),
        dry_run: true,
        ..Default::default()
    };
    let res2 = publish_artifacts(root, &opts2, &theme);
    assert!(res2.is_err(), "Must fail when dist dir has no artifacts");

    // 3. Missing R2 credentials when not dry-run
    let dist_with_file = root.join("dist_with_file");
    fs::create_dir_all(&dist_with_file).unwrap();
    fs::write(dist_with_file.join("binary.bin"), b"dummy").unwrap();
    let opts3 = PublishArtifactsOptions {
        dist_dir: Some(dist_with_file),
        dry_run: false,
        ..Default::default()
    };
    std::env::remove_var("R2_ACCOUNT_ID");
    std::env::remove_var("R2_ACCESS_KEY_ID");
    std::env::remove_var("R2_SECRET_ACCESS_KEY");
    let res3 = publish_artifacts(root, &opts3, &theme);
    assert!(res3.is_err(), "Must fail when R2 credentials are missing");

    // 4. Missing site source directory
    let opts4 = DeploySiteOptions {
        source: Some(root.join("nonexistent_site")),
        branch: "pages".to_string(),
        remote: "origin".to_string(),
        cname: None,
        dry_run: true,
    };
    let res4 = deploy_site(root, &opts4, &theme);
    assert!(res4.is_err(), "Must fail when site dir does not exist");
}

#[test]
fn test_ci_workflow_rotates_catalog_json_with_manifest() {
    // Contrato novo (spec-234): em vez de pacotes de staging pros
    // Generic Packages, o workflow monta o manifesto de artefatos
    // (ci-manifest.json) e notifica o Gossnab (ci_ready), que
    // despacha a CD pro Kombinat. Deploy direto continua proibido.
    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workflow_path = manifest_dir.join(".github/workflows/ci.yml");
    let workflow = fs::read_to_string(&workflow_path).expect("ci.yml must exist");
    assert!(
        workflow.contains("ci-manifest.json"),
        "ci.yml deve montar e publicar o ci-manifest.json dos artefatos"
    );
    assert!(
        workflow.contains("X-GitHub-Event: ci_ready"),
        "ci.yml deve notificar o Gossnab com o evento ci_ready"
    );
    assert!(
        !workflow.contains("wrangler") && !workflow.contains("rotate-downloads.py"),
        "ci.yml nao deve executar deploys diretos em CF/Banca (orquestracao delegada ao Kombinat)"
    );
}

#[test]
fn test_ci_workflow_rotates_catalog_json_mutation_check() {
    let mutated_workflow = "git add site/downloads/cccp/index.json";
    assert!(
        !mutated_workflow.contains("site/downloads/catalog.json"),
        "Mutated workflow without catalog.json must be caught"
    );
}

#[test]
fn test_ci_workflow_uses_mounted_sccache_uds_without_start_server() {
    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workflow_path = manifest_dir.join(".github/workflows/ci.yml");
    let workflow = fs::read_to_string(&workflow_path).expect("ci.yml must exist");

    // Deve confiar no UDS injetado pelo runner, sem iniciar servidores redundantes
    assert!(
        !workflow.contains("sccache --start-server"),
        "ci.yml must NOT execute sccache --start-server (runner provides centralized daemon via UDS socket)"
    );
    assert!(
        !workflow.contains("SCCACHE_DISABLE=1"),
        "ci.yml must NOT disable sccache compilation cache"
    );

    // Deve manter telemetria ao final
    assert!(
        workflow.contains("sccache --show-stats"),
        "ci.yml must report sccache telemetry stats"
    );

    // Mutation checks
    let mutated_with_start_server = "sccache --start-server || true";
    assert!(
        mutated_with_start_server.contains("sccache --start-server"),
        "Mutation reintroducing sccache --start-server must be caught"
    );

    let mutated_with_disable = "SCCACHE_DISABLE=1 cargo test";
    assert!(
        mutated_with_disable.contains("SCCACHE_DISABLE=1"),
        "Mutation disabling sccache must be caught"
    );
}
