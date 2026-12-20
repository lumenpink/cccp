use std::fs;
use std::path::Path;

// Contrato vigente: spec-234 (adoção do molde notify, gossnab#112).
// TODA a CI deste repo roda no GitHub: checks, build/publish e a
// fase final `notify`. O workflow da forja foi removido — o contrato
// anterior (spec-221, espelho de checks + publish exclusivo da
// forja) foi aposentado pela decisão da Lumen de 2026-12-20.

fn read_github_workflow() -> String {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let github_yml = manifest_dir.join(".github/workflows/ci.yml");
    assert!(
        github_yml.is_file(),
        ".github/workflows/ci.yml deve existir (arquivo único de CI, no GitHub)"
    );
    fs::read_to_string(&github_yml).expect("ler .github/workflows/ci.yml")
}

#[test]
fn test_github_workflow_is_the_single_ci_with_checks_deploy_and_notify() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert!(
        !manifest_dir.join(".forgejo/workflows/ci.yml").exists(),
        ".forgejo/workflows/ci.yml não deve existir: a CI inteira mora no GitHub (spec-234)"
    );

    let content = read_github_workflow();

    assert!(
        content.contains("runs-on: ubuntu-latest"),
        "workflow do GitHub deve usar 'runs-on: ubuntu-latest'"
    );
    assert!(
        content.contains("github.server_url == 'https://github.com'"),
        "job de checks deve ter guarda de server_url pra ser no-op se a Forgejo ler o arquivo"
    );
    assert!(
        content.contains("image: ghcr.io/lumenpink/gost-ci-cross:latest"),
        "jobs em contêiner devem usar a imagem hermética pelo GHCR"
    );
    assert!(
        content.contains("git config --global --add safe.directory \"$GITHUB_WORKSPACE\""),
        "job em contêiner no GitHub deve registrar o workspace como safe.directory após o checkout"
    );

    // Checks completos no arquivo único.
    for cmd in [
        "cargo fmt --check",
        "cargo clippy --all-targets -- -D warnings",
        "cargo test --all-targets",
        "./combine.sh",
    ] {
        assert!(
            content.contains(cmd),
            "workflow do GitHub deve conter o comando de check '{cmd}'"
        );
    }

    // Build/publish portado do antigo deploy-banca da forja.
    assert!(
        content.contains("deploy-banca"),
        "workflow deve manter o job deploy-banca (build multiarch)"
    );
    assert!(
        content.contains("cargo zigbuild"),
        "deploy-banca deve compilar multiarch com cargo zigbuild"
    );
    assert!(
        content.contains("gh release upload"),
        "publish deve subir os artefatos como assets de release do GitHub"
    );

    // Fase final notify, canônica do molde (gossnab#112).
    assert!(
        content.contains("needs: [test, deploy-banca, publish]"),
        "notify deve ter needs em todos os jobs do workflow"
    );
    assert!(
        content.contains("ci-manifest.json"),
        "notify deve montar o ci-manifest.json a partir dos descritores"
    );
    assert!(
        content.contains("gh release upload latest ci-manifest.json --clobber"),
        "notify deve publicar o mesmo manifesto na release latest (URL padronizada)"
    );
    assert!(
        content.contains("X-GitHub-Event: ci_ready"),
        "notify deve enviar o evento ci_ready ao Gossnab"
    );
    assert!(
        content.contains("X-Hub-Signature-256: sha256=$sig"),
        "notify deve assinar o payload com HMAC-SHA256"
    );
    assert!(
        content.contains("secrets.GOSSNAB_NOTIFY_SECRET"),
        "notify deve ler o segredo dos Actions secrets (GOSSNAB_NOTIFY_SECRET)"
    );

    // Proibições que seguem valendo: nada de publicar na forja, nada
    // de imagem pelo registro interno, e o par no_proxy/NO_PROXY no
    // mesmo env (o compilador de workflows do GitHub rejeita o
    // arquivo inteiro com ele).
    for forbidden in [
        "api/packages/lumen/generic",
        "gambi.2lp.in/lumen/gost-ci-cross",
        "NO_PROXY",
    ] {
        assert!(
            !content.contains(forbidden),
            "workflow do GitHub não deve conter '{forbidden}'"
        );
    }
}

#[test]
fn test_canonical_images_come_from_ghcr() {
    let content = read_github_workflow();

    assert!(
        content.contains("image: ghcr.io/lumenpink/gost-ci-cross:latest"),
        "jobs em contêiner devem usar a imagem hermética pelo GHCR"
    );
    assert!(
        !content.contains("gambi.2lp.in/lumen/gost-ci-cross"),
        "workflow não deve referenciar a imagem gost-ci pelo registro interno"
    );
    // O publish mora no workflow do GitHub (job deploy-banca +
    // publish), não mais num workflow canônico da forja.
    assert!(
        content.contains("deploy-banca"),
        "workflow do GitHub deve conter o job deploy-banca"
    );
}
