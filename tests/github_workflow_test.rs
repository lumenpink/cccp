use std::fs;
use std::path::Path;

#[test]
fn test_github_workflow_mirrors_canonical_checks_only() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let github_yml = manifest_dir.join(".github/workflows/ci.yml");

    assert!(
        github_yml.is_file(),
        ".github/workflows/ci.yml deve existir (espelho de checks pro GitHub Actions)"
    );

    let content = fs::read_to_string(&github_yml).expect("ler .github/workflows/ci.yml");

    assert!(
        content.contains("runs-on: ubuntu-latest"),
        "workflow do GitHub deve usar 'runs-on: ubuntu-latest'"
    );
    assert!(
        content.contains("github.server_url == 'https://github.com'"),
        "job deve ter guarda de server_url pra ser no-op se a Forgejo ler o arquivo"
    );
    assert!(
        content.contains("image: ghcr.io/lumenpink/gost-ci-cross:latest"),
        "job de checks do GitHub deve usar a imagem hermetica pelo GHCR, mesma tag do canonico"
    );
    assert!(
        content.contains("git config --global --add safe.directory \"$GITHUB_WORKSPACE\""),
        "job em conteiner no GitHub deve registrar o workspace como safe.directory apos o checkout"
    );

    // Equivalencia com o job de checks do workflow canonico da Gambi.
    let canonical = fs::read_to_string(manifest_dir.join(".forgejo/workflows/ci.yml"))
        .expect("ler .forgejo/workflows/ci.yml");
    for cmd in [
        "cargo fmt --check",
        "cargo clippy --all-targets -- -D warnings",
        "cargo test --all-targets",
        "./combine.sh",
    ] {
        assert!(
            canonical.contains(cmd),
            "workflow canonico deve conter '{cmd}'"
        );
        assert!(
            content.contains(cmd),
            "workflow do GitHub deve espelhar o comando '{cmd}' do canonico"
        );
    }

    // Sem segredos, sem publish/CD, sem imagem pelo registro interno.
    // O par no_proxy/NO_PROXY no mesmo env tambem e proibido aqui: o
    // compilador de workflows do GitHub rejeita o arquivo inteiro com ele.
    // (A URL do indice do registro Cargo da Gambi NAO e proibida: a
    // leitura e anonima e o passo de registro faz parte dos checks.)
    for forbidden in [
        "secrets.",
        "deploy-banca",
        "cargo zigbuild",
        "gambi.2lp.in/lumen/gost-ci-cross",
        "NO_PROXY",
    ] {
        assert!(
            !content.contains(forbidden),
            "workflow do GitHub nao deve conter '{forbidden}'"
        );
    }
}

#[test]
fn test_canonical_images_come_from_ghcr() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let canonical = fs::read_to_string(manifest_dir.join(".forgejo/workflows/ci.yml"))
        .expect("ler .forgejo/workflows/ci.yml");

    assert!(
        canonical.contains("image: ghcr.io/lumenpink/gost-ci-cross:latest"),
        "jobs do canonico devem usar a imagem hermetica pelo GHCR, mesma tag"
    );
    assert!(
        !canonical.contains("gambi.2lp.in/lumen/gost-ci-cross"),
        "canonico nao deve mais referenciar a imagem gost-ci pelo registro interno"
    );
    // O publish continua existindo e exclusivo do canonico.
    assert!(
        canonical.contains("deploy-banca"),
        "workflow canonico deve manter o job deploy-banca"
    );
}
