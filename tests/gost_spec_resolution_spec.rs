use cccp::audit::{autodetect_languages, read_gostver};
use std::fs;
use tempfile::tempdir;

#[test]
fn test_read_gostver_resolves_from_gost_md_frontmatter_without_gostver_file() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    // Sem GOSTVER na raiz
    assert!(!root.join("GOSTVER").exists());

    // Cria .gost/GOST.md com frontmatter
    let gost_dir = root.join(".gost");
    fs::create_dir_all(&gost_dir).unwrap();
    let gost_content = r#"---
standard: "lilya"
tier: "operational"
version: "2.1.0"
locale: "pt-br"
---

# Especificação
"#;
    fs::write(gost_dir.join("GOST.md"), gost_content).unwrap();

    // Cria Cargo.toml para autodetectar linguagem Rust
    fs::write(root.join("Cargo.toml"), "[package]\nname = \"test\"\n").unwrap();

    let (ver, prof, langs) = read_gostver(root);
    assert_eq!(ver, "2.1.0");
    assert!(prof.contains("lilya"));
    assert_eq!(langs, "rust");
}

#[test]
fn test_autodetect_languages() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    // Sem manifestos
    assert_eq!(autodetect_languages(root), "none");

    // Rust
    fs::write(root.join("Cargo.toml"), "").unwrap();
    assert_eq!(autodetect_languages(root), "rust");

    // Javascript
    fs::remove_file(root.join("Cargo.toml")).unwrap();
    fs::write(root.join("package.json"), "{}").unwrap();
    assert_eq!(autodetect_languages(root), "javascript");
}

#[test]
fn test_setup_gost_environment_creates_anatomy_and_purges_legacy_gostver() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let theme = cccp::cultural::Theme::with_color(false);

    // Cria GOSTVER legado
    fs::write(root.join("GOSTVER"), "GOST_VERSION=\"1.0.0\"\n").unwrap();
    assert!(root.join("GOSTVER").exists());

    // Cria Cargo.toml
    fs::write(root.join("Cargo.toml"), "[package]\nname = \"demo\"\n").unwrap();

    let res = cccp::profile::setup_gost_environment(root, None, false, &theme);
    assert!(res.is_ok());

    // GOSTVER legado deve ter sido purgado
    assert!(!root.join("GOSTVER").exists());

    // Diretório .gost/ e artefatos devem existir
    assert!(root.join(".gost/metadata.json").exists());
    assert!(root.join(".gost/delivery.toml").exists());
}

#[test]
fn test_cli_parsing_gost_setup() {
    use cccp::cli::{Cli, Commands, ProfileCommand};
    use clap::Parser;

    let args = Cli::parse_from(["cccp", "gost", "setup", "--force"]);
    match args.command {
        Some(Commands::Profile(ProfileCommand::Setup(s))) => {
            assert!(s.force);
        }
        _ => panic!("Expected Commands::Profile(ProfileCommand::Setup)"),
    }
}

#[test]
fn test_mutation_autodetect_languages_python_and_php() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    fs::write(root.join("composer.json"), "{}").unwrap();
    assert_eq!(autodetect_languages(root), "php");

    fs::remove_file(root.join("composer.json")).unwrap();
    fs::write(root.join("pyproject.toml"), "").unwrap();
    assert_eq!(autodetect_languages(root), "python");
}

#[test]
fn test_mutation_extract_frontmatter_handles_whitespace_and_single_quotes() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let gost_dir = root.join(".gost");
    fs::create_dir_all(&gost_dir).unwrap();

    let content = r#"---
standard: 'kollontai'
version: '3.0.0'
---
# Documento
"#;
    fs::write(gost_dir.join("GOST.md"), content).unwrap();

    let (ver, prof, _) = read_gostver(root);
    assert_eq!(ver, "3.0.0");
    assert_eq!(prof, "kollontai");
}

#[test]
fn test_read_gostver_resolves_from_assembled_gost_md_with_markdown_rules_and_headers() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let gost_dir = root.join(".gost");
    fs::create_dir_all(&gost_dir).unwrap();

    let assembled_content = r#"# ☭ Normas e Diretrizes Compiladas do Repositório

> **Aviso de Integridade:**
> Este documento foi montado automaticamente pelo CCCP (`cccp sync` / `assemble`).

### 🌳 Árvore de Herança e Precedência Resolvida:
1. Camada 1: `https://kollontai.2lp.in/2.1.0/RULES.md`
2. Camada 2: `https://lilya.2lp.in/2.1.0/RULES.md`

---

<!-- ===================================================================== -->
<!-- CAMADA 1: https://kollontai.2lp.in/2.1.0/RULES.md -->
<!-- ===================================================================== -->

---
standard: "kollontai"
tier: "tactical"
version: "2.1.0"
locale: "pt-br"
authority: "Standards Committee"
published_at: "2026-11-08"
---

# Regras
"#;
    fs::write(gost_dir.join("GOST.md"), assembled_content).unwrap();

    let (ver, prof, _) = read_gostver(root);
    assert_eq!(ver, "2.1.0");
    assert_eq!(prof, "kollontai");
}

#[test]
fn test_mutation_extract_frontmatter_handles_comments_inside_yaml_block() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let gost_dir = root.join(".gost");
    fs::create_dir_all(&gost_dir).unwrap();

    let content = r#"---
# Comentário no topo
standard: "kollontai" # padrão adotado
version: "2.1.0" # versao alvo
---
"#;
    fs::write(gost_dir.join("GOST.md"), content).unwrap();

    let (ver, prof, _) = read_gostver(root);
    assert_eq!(ver, "2.1.0");
    assert_eq!(prof, "kollontai");
}

#[test]
fn test_setup_gost_environment_with_profile_creates_profile_toml_without_gostver() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let theme = cccp::cultural::Theme::with_color(false);

    fs::write(root.join("Cargo.toml"), "[package]\nname = \"demo\"\n").unwrap();

    let res = cccp::profile::setup_gost_environment(root, Some("lilya"), false, &theme);
    assert!(
        res.is_ok(),
        "setup_gost_environment falhou: {:?}",
        res.err()
    );

    assert!(
        !root.join("GOSTVER").exists(),
        "setup com --profile não deve recriar GOSTVER"
    );
    assert!(
        !root.join(".rules").exists(),
        "setup não deve criar .rules/ legado"
    );
    assert!(
        root.join(".gost/profile.toml").is_file(),
        "setup deve criar .gost/profile.toml"
    );

    let cfg = cccp::profile::read_profile_config(root).expect("ler .gost/profile.toml");
    assert!(
        cfg.url.starts_with("https://lilya.2lp.in"),
        "url inesperada: {}",
        cfg.url
    );

    let meta_raw = fs::read_to_string(root.join(".gost/metadata.json")).unwrap();
    let meta_json: serde_json::Value = serde_json::from_str(&meta_raw).unwrap();
    assert_eq!(
        meta_json.get("schema_version").and_then(|v| v.as_str()),
        Some("1.0.0"),
        ".gost/metadata.json deve declarar schema_version = \"1.0.0\" (string)"
    );
}

#[test]
fn test_read_gostver_prioritizes_dot_gost_profile_toml() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    fs::create_dir_all(root.join(".gost")).unwrap();
    fs::write(
        root.join(".gost/profile.toml"),
        "url = \"https://lilya.2lp.in\"\nversion = \"2.2.0\"\nlanguages = [\"rust\", \"shell\"]\n",
    )
    .unwrap();

    let (ver, prof, langs) = read_gostver(root);
    assert_eq!(ver, "2.2.0");
    assert_eq!(prof, "https://lilya.2lp.in");
    assert_eq!(langs, "rust,shell");
}

#[test]
fn test_set_active_profile_writes_dot_gost_profile_toml_without_gostver() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let updated = cccp::profile::set_active_profile(root, "kollontai")
        .expect("set_active_profile deve funcionar sem GOSTVER");
    assert!(updated.starts_with("https://kollontai.2lp.in"));
    assert!(
        !root.join("GOSTVER").exists(),
        "set_active_profile não deve criar GOSTVER na raiz"
    );
    assert!(
        root.join(".gost/profile.toml").is_file(),
        "set_active_profile deve gravar em .gost/profile.toml"
    );
}
