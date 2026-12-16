//! Testes da publicação dupla no release (cccp#210 — spec-210).
//!
//! Política (lumen/gost#63 e #64): dev publica **só** no registro Cargo
//! da Gambi; tag estável publica na Gambi (nome interno) e no crates.io
//! (nome público, manifesto reescrito só na cópia do artefato); crate
//! interna/fork nunca vai ao crates.io; não existe canal beta.
//!
//! Nenhum teste publica de verdade: o plano é uma função pura e a
//! execução usa um executor falso que grava as invocações.

use cccp::release::{
    execute_publish_plan, plan_dual_publish, rewrite_manifest_for_crates_io, PublishChannel,
    PublishManifest, PublishRegistry,
};
use std::path::{Path, PathBuf};

const PUBLIC_MANIFEST: &str = r#"
[package]
name = "ferramenta"
version = "1.2.0"

[package.metadata.cccp]
public-name = "gost-ferramenta"

[[bin]]
name = "ferramenta"
path = "src/main.rs"

[dependencies]
interna = { version = "0.3.0", registry = "gambi" }
serde = "1.0"
"#;

const INTERNAL_MANIFEST: &str = r#"
[package]
name = "suporte-interno"
version = "0.4.0"

[package.metadata.cccp]
internal = true

[dependencies]
"#;

const CONFLICTING_MANIFEST: &str = r#"
[package]
name = "ambiguo"
version = "0.1.0"

[package.metadata.cccp]
public-name = "gost-ambiguo"
internal = true
"#;

const UNDECLARED_MANIFEST: &str = r#"
[package]
name = "sem-declaracao"
version = "0.9.1"

[dependencies]
"#;

fn dev_manifest(version: &str) -> String {
    format!(
        "\n[package]\nname = \"ferramenta\"\nversion = \"{}\"\n\n[package.metadata.cccp]\npublic-name = \"gost-ferramenta\"\n",
        version
    )
}

// ---------- Plano: canal dev ----------

#[test]
fn dev_plan_publishes_only_to_gambi_with_internal_name() {
    let steps = plan_dual_publish(PUBLIC_MANIFEST, PublishChannel::Dev)
        .expect("plano dev de crate pública");
    assert_eq!(steps.len(), 1, "dev tem um passo só: {:?}", steps);
    assert_eq!(steps[0].registry, PublishRegistry::Gambi);
    assert_eq!(steps[0].package_name, "ferramenta");
    assert!(
        matches!(steps[0].manifest, PublishManifest::Original),
        "dev usa o manifesto original"
    );
}

#[test]
fn dev_plan_accepts_prerelease_version() {
    let steps = plan_dual_publish(&dev_manifest("1.3.0-dev.4"), PublishChannel::Dev)
        .expect("dev é o canal das versões pré-estáveis");
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0].registry, PublishRegistry::Gambi);
}

// ---------- Plano: canal estável ----------

#[test]
fn stable_plan_publishes_to_gambi_and_crates_io_with_public_name() {
    let steps = plan_dual_publish(PUBLIC_MANIFEST, PublishChannel::Stable)
        .expect("plano estável de crate pública");
    assert_eq!(steps.len(), 2, "estável tem dois passos: {:?}", steps);

    assert_eq!(steps[0].registry, PublishRegistry::Gambi);
    assert_eq!(steps[0].package_name, "ferramenta");
    assert!(matches!(steps[0].manifest, PublishManifest::Original));

    assert_eq!(steps[1].registry, PublishRegistry::CratesIo);
    assert_eq!(steps[1].package_name, "gost-ferramenta");
    match &steps[1].manifest {
        PublishManifest::Rewritten(text) => {
            assert!(
                text.contains("name = \"gost-ferramenta\""),
                "a cópia troca o nome do pacote: {}",
                text
            );
            assert!(
                !text.contains("registry = \"gambi\""),
                "a cópia remove o registry gambi das dependências: {}",
                text
            );
            assert!(
                text.contains("name = \"ferramenta\""),
                "o [[bin]] preserva o nome original do binário: {}",
                text
            );
        }
        other => panic!(
            "passo do crates.io deve carregar o manifesto reescrito: {:?}",
            other
        ),
    }
}

#[test]
fn stable_plan_internal_crate_never_reaches_crates_io() {
    let steps = plan_dual_publish(INTERNAL_MANIFEST, PublishChannel::Stable)
        .expect("plano estável de crate interna");
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0].registry, PublishRegistry::Gambi);
    assert_eq!(steps[0].package_name, "suporte-interno");
}

#[test]
fn stable_plan_undeclared_crate_stays_on_gambi() {
    let steps = plan_dual_publish(UNDECLARED_MANIFEST, PublishChannel::Stable)
        .expect("plano estável sem declaração");
    assert_eq!(steps.len(), 1, "sem declaração, default seguro: só Gambi");
    assert_eq!(steps[0].registry, PublishRegistry::Gambi);
}

#[test]
fn conflicting_declaration_is_rejected() {
    let err = plan_dual_publish(CONFLICTING_MANIFEST, PublishChannel::Stable)
        .expect_err("public-name + internal é declaração conflitante");
    assert!(
        err.contains("ERR_DUAL_PUBLISH_CONFLICTING_DECLARATION"),
        "erro nomeado esperado: {}",
        err
    );
}

#[test]
fn stable_plan_rejects_prerelease_versions() {
    for version in ["1.3.0-dev.4", "1.3.0-beta.1"] {
        let err = plan_dual_publish(&dev_manifest(version), PublishChannel::Stable)
            .expect_err("pré-estável não entra no canal estável");
        assert!(
            err.contains("ERR_DUAL_PUBLISH_PRERELEASE_IN_STABLE"),
            "versão {} deve ser recusada com erro nomeado: {}",
            version,
            err
        );
    }
}

// ---------- Reescrita do manifesto ----------

#[test]
fn rewrite_swaps_name_strips_registry_and_keeps_binary() {
    let rewritten = rewrite_manifest_for_crates_io(PUBLIC_MANIFEST, "gost-ferramenta")
        .expect("reescrita do manifesto");
    let value: toml::Value = rewritten.parse().expect("a cópia continua TOML válido");
    assert_eq!(value["package"]["name"].as_str(), Some("gost-ferramenta"));
    assert_eq!(
        value["package"]["version"].as_str(),
        Some("1.2.0"),
        "a versão não muda na reescrita"
    );
    let dep = &value["dependencies"]["interna"];
    assert!(
        dep.get("registry").is_none(),
        "registry gambi removido da cópia: {}",
        rewritten
    );
    assert_eq!(dep["version"].as_str(), Some("0.3.0"));
    assert_eq!(
        value["bin"][0]["name"].as_str(),
        Some("ferramenta"),
        "binário mantém o nome original (gost#64)"
    );
}

// ---------- Execução com executor falso ----------

struct RecordedCall {
    registry: PublishRegistry,
    package_name: String,
    rewritten: bool,
    workdir: PathBuf,
    copied_manifest: Option<String>,
    copy_had_target: bool,
}

fn fixture_crate(tag: &str, manifest: &str) -> PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("cccp_dualpub_{}_{}", tag, nonce));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("Cargo.toml"), manifest).unwrap();
    std::fs::write(dir.join("src").join("main.rs"), "fn main() {}\n").unwrap();
    std::fs::create_dir_all(dir.join("target")).unwrap();
    std::fs::write(dir.join("target").join("lixo.tmp"), "não copiar").unwrap();
    dir
}

#[test]
fn execute_runs_gambi_first_then_crates_io_on_the_copy() {
    let dir = fixture_crate("exec", PUBLIC_MANIFEST);
    let steps = plan_dual_publish(PUBLIC_MANIFEST, PublishChannel::Stable).unwrap();

    let mut calls: Vec<RecordedCall> = Vec::new();
    let log = {
        let mut runner = |step: &cccp::release::PublishStep, workdir: &Path| {
            // Captura o estado da cópia durante a chamada: o executor
            // remove a cópia do artefato ao fim do passo.
            let is_copy = workdir != dir.as_path();
            calls.push(RecordedCall {
                registry: step.registry,
                package_name: step.package_name.clone(),
                rewritten: matches!(step.manifest, PublishManifest::Rewritten(_)),
                workdir: workdir.to_path_buf(),
                copied_manifest: is_copy
                    .then(|| std::fs::read_to_string(workdir.join("Cargo.toml")).unwrap()),
                copy_had_target: is_copy && workdir.join("target").exists(),
            });
            Ok(format!("publicado {}", step.package_name))
        };
        execute_publish_plan(&dir, &steps, &mut runner).expect("execução do plano")
    };

    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].registry, PublishRegistry::Gambi);
    assert_eq!(calls[0].package_name, "ferramenta");
    assert_eq!(calls[0].workdir, dir, "passo da Gambi roda no repo");
    assert!(!calls[0].rewritten);
    assert_eq!(calls[1].registry, PublishRegistry::CratesIo);
    assert_eq!(calls[1].package_name, "gost-ferramenta");
    assert_ne!(
        calls[1].workdir, dir,
        "passo do crates.io roda na cópia do artefato"
    );
    assert!(calls[1].rewritten);
    // A cópia carrega o manifesto reescrito e não carrega target/.
    let copied = calls[1]
        .copied_manifest
        .as_deref()
        .expect("a cópia foi capturada durante o passo do crates.io");
    assert!(copied.contains("name = \"gost-ferramenta\""));
    assert!(!calls[1].copy_had_target);

    // Os registros são nomeados explicitamente no log.
    let joined = log.join("\n");
    assert!(joined.contains("Gambi"), "log nomeia a Gambi: {}", joined);
    assert!(
        joined.contains("crates.io"),
        "log nomeia o crates.io: {}",
        joined
    );

    // O manifesto original do repo permanece byte a byte.
    let original = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap();
    assert_eq!(original, PUBLIC_MANIFEST);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn execute_dev_plan_never_touches_crates_io() {
    let dir = fixture_crate("execdev", PUBLIC_MANIFEST);
    let steps = plan_dual_publish(PUBLIC_MANIFEST, PublishChannel::Dev).unwrap();
    let mut registries: Vec<PublishRegistry> = Vec::new();
    let mut runner = |step: &cccp::release::PublishStep, _workdir: &Path| {
        registries.push(step.registry);
        Ok("ok".to_string())
    };
    execute_publish_plan(&dir, &steps, &mut runner).expect("execução dev");
    assert_eq!(registries, vec![PublishRegistry::Gambi]);
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------- Fase 7: mutantes e fronteiras ----------

#[test]
fn plan_without_package_name_is_a_named_error() {
    let err = plan_dual_publish("[dependencies]\n", PublishChannel::Dev)
        .expect_err("manifesto sem [package] name não gera plano");
    assert!(
        err.contains("ERR_DUAL_PUBLISH_MANIFEST_INVALID"),
        "erro nomeado esperado: {}",
        err
    );
}

#[test]
fn rewrite_of_invalid_toml_is_a_named_error() {
    let err = rewrite_manifest_for_crates_io("isto não é [toml", "gost-x")
        .expect_err("TOML inválido não é reescrito");
    assert!(
        err.contains("ERR_DUAL_PUBLISH_MANIFEST_INVALID"),
        "erro nomeado esperado: {}",
        err
    );
}

#[test]
fn internal_false_with_public_name_is_public_not_conflict() {
    let manifest = "\n[package]\nname = \"ferramenta\"\nversion = \"2.0.0\"\n\n[package.metadata.cccp]\npublic-name = \"gost-ferramenta\"\ninternal = false\n";
    let steps = plan_dual_publish(manifest, PublishChannel::Stable)
        .expect("internal = false explícito não conflita com public-name");
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[1].registry, PublishRegistry::CratesIo);
}

#[test]
fn stable_plan_rejects_build_metadata_version() {
    let err = plan_dual_publish(&dev_manifest("1.3.0+build.7"), PublishChannel::Stable)
        .expect_err("metadado de build não entra no canal estável");
    assert!(
        err.contains("ERR_DUAL_PUBLISH_PRERELEASE_IN_STABLE"),
        "erro nomeado esperado: {}",
        err
    );
}

#[test]
fn rewrite_preserves_foreign_registry_entries() {
    let manifest = "\n[package]\nname = \"ferramenta\"\nversion = \"1.0.0\"\n\n[dependencies]\nexterna = { version = \"1.0\", registry = \"outro-registro\" }\ninterna = { version = \"0.1\", registry = \"gambi\" }\n";
    let rewritten = rewrite_manifest_for_crates_io(manifest, "gost-ferramenta")
        .expect("reescrita com registro estrangeiro");
    let value: toml::Value = rewritten.parse().expect("TOML válido");
    assert_eq!(
        value["dependencies"]["externa"]["registry"].as_str(),
        Some("outro-registro"),
        "só o registry gambi é removido da cópia"
    );
    assert!(value["dependencies"]["interna"].get("registry").is_none());
}

#[test]
fn execute_empty_plan_is_an_empty_log() {
    let dir = fixture_crate("execempty", PUBLIC_MANIFEST);
    let mut calls = 0usize;
    let mut runner = |_step: &cccp::release::PublishStep, _workdir: &Path| {
        calls += 1;
        Ok("nunca".to_string())
    };
    let log = execute_publish_plan(&dir, &[], &mut runner).expect("plano vazio executa");
    assert!(log.is_empty());
    assert_eq!(calls, 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn execute_propagates_runner_failure_naming_the_registry() {
    let dir = fixture_crate("execfail", PUBLIC_MANIFEST);
    let steps = plan_dual_publish(PUBLIC_MANIFEST, PublishChannel::Stable).unwrap();
    let mut runner = |step: &cccp::release::PublishStep, _workdir: &Path| {
        if step.registry == PublishRegistry::CratesIo {
            Err("rede indisponível".to_string())
        } else {
            Ok("ok".to_string())
        }
    };
    let err = execute_publish_plan(&dir, &steps, &mut runner)
        .expect_err("falha do executor deve abortar a publicação");
    assert!(
        err.contains("crates.io"),
        "o erro nomeia o registro que falhou: {}",
        err
    );
    let _ = std::fs::remove_dir_all(&dir);
}
