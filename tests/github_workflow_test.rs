use std::fs;
use std::path::Path;

// Contrato vigente: spec-234 (adoção do molde notify, gossnab#112),
// na forma vigente do molde: autenticação OIDC (gossnab#120, sem
// segredo por repo) e endpoints por variável do repo com skip verde
// sem a variável (gossnab#124). TODA a CI deste repo roda no GitHub:
// checks, build/publish e a fase final `notify`. O workflow da
// forja foi removido — o contrato anterior (spec-221, espelho de
// checks + publish exclusivo da forja) foi aposentado pela decisão
// da Lumen de 2026-12-20.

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

    // Fase final notify, canônica do molde (gossnab#112, na forma
    // OIDC do #120 e desacoplada do #124).
    assert!(
        content.contains("needs: [test, deploy-banca, publish]"),
        "notify deve ter needs em todos os jobs do workflow"
    );
    assert!(
        content.contains("ci-manifest.json"),
        "notify deve montar o ci-manifest.json a partir dos descritores"
    );
    assert!(
        content.contains(
            "gh release upload latest ci-manifest.json --clobber --repo \"${{ github.repository }}\""
        ),
        "notify deve publicar o mesmo manifesto na release latest (URL padronizada)"
    );
    assert!(
        content.contains("X-GitHub-Event: ci_ready"),
        "notify deve enviar o evento ci_ready ao Gossnab"
    );

    // Autenticação OIDC (gossnab#120): token efêmero do próprio
    // run, nenhum segredo de notify em repo nenhum.
    assert!(
        content.contains("id-token: write"),
        "notify deve declarar a permissão id-token: write pro token OIDC"
    );
    assert!(
        content.contains("ACTIONS_ID_TOKEN_REQUEST_TOKEN"),
        "notify deve obter o token OIDC do run"
    );
    assert!(
        content.contains("Authorization: Bearer $token"),
        "notify deve enviar o token OIDC como Authorization Bearer"
    );

    // Desacoplamento (gossnab#124): endpoint e audiência vêm de
    // variáveis do repo; sem a variável, o job é pulado como verde
    // e um clone sem a infra roda a esteira inteira verde.
    assert!(
        content.contains("vars.GOSSNAB_URL"),
        "notify deve ler a URL do Gossnab de vars.GOSSNAB_URL"
    );
    assert!(
        content.contains("vars.GOSSNAB_AUDIENCE"),
        "notify deve ler a audiência do token OIDC de vars.GOSSNAB_AUDIENCE"
    );
    assert!(
        content.contains("vars.GOSSNAB_URL != ''"),
        "notify deve ser pulado como verde sem GOSSNAB_URL setada"
    );

    // Proibições que seguem valendo: nada de publicar na forja, nada
    // de imagem pelo registro interno, nada do segredo aposentado
    // nem de assinatura HMAC, nenhum endpoint do Gossnab em literal
    // (só via variável do repo), e o par no_proxy/NO_PROXY no mesmo
    // env (o compilador de workflows do GitHub rejeita o arquivo
    // inteiro com ele).
    for forbidden in [
        "api/packages/lumen/generic",
        "gambi.2lp.in/lumen/gost-ci-cross",
        "NO_PROXY",
        "GOSSNAB_NOTIFY_SECRET",
        "X-Hub-Signature-256",
        "gossnab.2lp.in",
    ] {
        assert!(
            !content.contains(forbidden),
            "workflow do GitHub não deve conter '{forbidden}'"
        );
    }
}

#[test]
fn test_notify_publishes_manifest_without_git_context() {
    // Defeito provado no run 50831801296 (primeira execução real do
    // notify, workflow_dispatch na main): o passo "Publicar o
    // manifesto na release latest" morreu com "fatal: not a git
    // repository" — o `gh` infere o repositório pelo remote git do
    // diretório de trabalho, e o job notify NÃO faz checkout.
    // Contrato corrigido: o job segue sem checkout (job leve, só
    // baixa descritores) e todo `gh release` do passo nomeia o
    // repositório explicitamente com --repo.
    let content = read_github_workflow();
    let notify_start = content
        .find("\n  notify:")
        .expect("workflow deve conter o job notify");
    let notify = &content[notify_start..];

    assert!(
        !notify.contains("actions/checkout"),
        "notify não deve fazer checkout: o conserto é --repo explícito, não contexto git"
    );
    for cmd in [
        "gh release view latest --repo \"${{ github.repository }}\"",
        "gh release create latest --repo \"${{ github.repository }}\"",
        "gh release upload latest ci-manifest.json --clobber --repo \"${{ github.repository }}\"",
    ] {
        assert!(
            notify.contains(cmd),
            "passo de publicação do manifesto no notify deve conter '{cmd}'"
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
