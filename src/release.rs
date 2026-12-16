//! Canonical release tagging, SemVer synchronization and CHANGELOG generator.

use crate::cultural::Theme;
use crate::git::GitRepo;
use crate::semver_calc::calculate_version;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Default)]
pub struct ReleaseTagOptions {
    pub version: Option<String>,
    pub title: Option<String>,
    pub message: Option<String>,
    pub no_v: bool,
    pub sign: bool,
    /// Publicação dupla pós-tag (ticket #210): selada a tag, publica a
    /// release nos registros conforme o plano do canal Stable.
    pub publish: bool,
}

#[derive(Debug, Clone)]
pub struct ChangelogOptions {
    pub output: PathBuf,
    pub dry_run: bool,
    pub range: Option<String>,
}

// ============================================================================
// Guarda de release contra dependência dev (ticket #211 — spec-211)
// ============================================================================

/// Dependência interna (registro `gambi`) em versão prerelease, encontrada
/// num manifesto do app que tenta sair como release estável.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevDependency {
    pub name: String,
    pub version_req: String,
    pub declared_by: String,
}

/// O requisito de versão contém componente prerelease (`-dev`, `-alpha`, …)?
/// Examina cada cláusula separada por vírgula, ignorando os operadores.
pub fn version_req_is_prerelease(req: &str) -> bool {
    for part in req.split(',') {
        let p = part
            .trim()
            .trim_start_matches(['>', '<', '=', '^', '~', ' ']);
        let token = p.split('+').next().unwrap_or("");
        if token.chars().next().is_some_and(|c| c.is_ascii_digit()) && token.contains('-') {
            return true;
        }
    }
    false
}

fn parse_manifest(text: &str) -> Option<toml::Value> {
    text.parse::<toml::Value>().ok()
}

/// Nome do pacote de um manifesto (`[package] name`).
pub fn manifest_package_name(text: &str) -> Option<String> {
    let value = parse_manifest(text)?;
    value
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(|n| n.as_str())
        .map(|s| s.to_string())
}

/// Tabelas de dependências relevantes de um manifesto: `[dependencies]`,
/// `[build-dependencies]` e `[workspace.dependencies]`. As
/// `dev-dependencies` ficam fora — não entram no grafo publicado.
fn dependency_tables(value: &toml::Value) -> Vec<&toml::Table> {
    let mut tables = Vec::new();
    for key in ["dependencies", "build-dependencies"] {
        if let Some(t) = value.get(key).and_then(|v| v.as_table()) {
            tables.push(t);
        }
    }
    if let Some(t) = value
        .get("workspace")
        .and_then(|w| w.get("dependencies"))
        .and_then(|v| v.as_table())
    {
        tables.push(t);
    }
    tables
}

/// Nome real do pacote de uma dependência (respeita o campo `package`).
fn dependency_real_name(key: &str, dep: &toml::Value) -> String {
    dep.as_table()
        .and_then(|t| t.get("package"))
        .and_then(|p| p.as_str())
        .unwrap_or(key)
        .to_string()
}

/// Dependências internas de um manifesto: as amarradas ao registro `gambi`,
/// as locais por `path` e as herdadas do workspace.
pub fn manifest_internal_deps(text: &str) -> Vec<String> {
    let Some(value) = parse_manifest(text) else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    for table in dependency_tables(&value) {
        for (key, dep) in table {
            let is_internal = dep.as_table().is_some_and(|t| {
                t.get("registry").and_then(|r| r.as_str()) == Some("gambi")
                    || t.contains_key("path")
                    || t.get("workspace").and_then(|w| w.as_bool()) == Some(true)
            });
            if is_internal {
                let name = dependency_real_name(key, dep);
                if !out.contains(&name) {
                    out.push(name);
                }
            }
        }
    }
    out
}

/// Ofensores de um manifesto: dependências com `registry = "gambi"` cujo
/// requisito de versão é prerelease.
pub fn scan_manifest_dev_deps(text: &str) -> Vec<DevDependency> {
    let Some(value) = parse_manifest(text) else {
        return Vec::new();
    };
    let declared_by = manifest_package_name(text).unwrap_or_else(|| "(workspace)".to_string());
    let mut out = Vec::new();
    for table in dependency_tables(&value) {
        for (key, dep) in table {
            let Some(tbl) = dep.as_table() else { continue };
            if tbl.get("registry").and_then(|r| r.as_str()) != Some("gambi") {
                continue;
            }
            if let Some(version) = tbl.get("version").and_then(|v| v.as_str()) {
                if version_req_is_prerelease(version) {
                    out.push(DevDependency {
                        name: dependency_real_name(key, dep),
                        version_req: version.to_string(),
                        declared_by: declared_by.clone(),
                    });
                }
            }
        }
    }
    out
}

/// Ordem topológica de estabilização: dependências antes de dependentes.
/// Ciclos não travam — o restante entra ao final, em ordem de declaração.
pub fn stabilization_order(graph: &[(String, Vec<String>)]) -> Vec<String> {
    fn visit(
        node: &str,
        graph: &[(String, Vec<String>)],
        visited: &mut Vec<String>,
        order: &mut Vec<String>,
    ) {
        if visited.iter().any(|v| v == node) {
            return;
        }
        visited.push(node.to_string());
        if let Some((_, deps)) = graph.iter().find(|(n, _)| n == node) {
            for dep in deps.clone() {
                if graph.iter().any(|(n, _)| n == &dep) {
                    visit(&dep, graph, visited, order);
                }
            }
        }
        order.push(node.to_string());
    }

    let mut visited: Vec<String> = Vec::new();
    let mut order: Vec<String> = Vec::new();
    for (node, _) in graph {
        visit(node, graph, &mut visited, &mut order);
    }
    order
}

/// Guarda prévia do release (spec-211): recusa app Rust com dependência
/// interna em versão prerelease, antes de qualquer efeito colateral.
pub fn guard_release_against_dev_deps(repo_root: &Path) -> Result<(), String> {
    let root_manifest_path = repo_root.join("Cargo.toml");
    if !root_manifest_path.is_file() {
        return Ok(());
    }

    let mut texts: Vec<String> = Vec::new();
    let root_text = fs::read_to_string(&root_manifest_path)
        .map_err(|e| format!("ERR_RELEASE_MANIFEST_INVALID: falha ao ler Cargo.toml: {e}"))?;
    if parse_manifest(&root_text).is_none() {
        return Err(
            "ERR_RELEASE_MANIFEST_INVALID: Cargo.toml da raiz não é TOML válido.".to_string(),
        );
    }

    // Membros do workspace (com expansão de glob simples `prefixo/*`).
    let mut member_dirs: Vec<PathBuf> = Vec::new();
    if let Some(members) = parse_manifest(&root_text)
        .as_ref()
        .and_then(|v| v.get("workspace"))
        .and_then(|w| w.get("members"))
        .and_then(|m| m.as_array())
    {
        for member in members.iter().filter_map(|m| m.as_str()) {
            if let Some(prefix) = member.strip_suffix("/*") {
                let base = repo_root.join(prefix);
                if let Ok(entries) = fs::read_dir(&base) {
                    for entry in entries.flatten() {
                        let dir = entry.path();
                        if dir.join("Cargo.toml").is_file() {
                            member_dirs.push(dir);
                        }
                    }
                }
            } else {
                member_dirs.push(repo_root.join(member));
            }
        }
    }

    texts.push(root_text);
    for dir in &member_dirs {
        if let Ok(text) = fs::read_to_string(dir.join("Cargo.toml")) {
            texts.push(text);
        }
    }

    let mut offenders: Vec<DevDependency> = Vec::new();
    for text in &texts {
        for offender in scan_manifest_dev_deps(text) {
            if !offenders.contains(&offender) {
                offenders.push(offender);
            }
        }
    }
    if offenders.is_empty() {
        return Ok(());
    }

    // Grafo interno entre os pacotes disponíveis + ofensores externos (folhas).
    let mut graph: Vec<(String, Vec<String>)> = Vec::new();
    for text in &texts {
        if let Some(name) = manifest_package_name(text) {
            graph.push((name, manifest_internal_deps(text)));
        }
    }
    for offender in &offenders {
        if !graph.iter().any(|(n, _)| n == &offender.name) {
            graph.push((offender.name.clone(), Vec::new()));
        }
    }
    let offender_names: Vec<String> = offenders.iter().map(|o| o.name.clone()).collect();
    let order: Vec<String> = stabilization_order(&graph)
        .into_iter()
        .filter(|n| offender_names.contains(n))
        .collect();

    let mut msg = String::from(
        "ERR_RELEASE_DEV_DEPENDENCY: release estável recusada — dependência(s) interna(s) em versão prerelease (registro gambi):\n",
    );
    for offender in &offenders {
        msg.push_str(&format!(
            "  - {} (requisito \"{}\") declarada por {}\n",
            offender.name, offender.version_req, offender.declared_by
        ));
    }
    msg.push_str(&format!(
        "Ordem topológica sugerida de estabilização: {}.\nEstabilize cada dependência antes (release estável dela), atualize o requisito para a versão estável e só então repita o release. Spec: docs/spec-211-guarda-release-dependencia-dev.md",
        order.join(" -> ")
    ));
    Err(msg)
}

// ============================================================================
// Publicação dupla no release (ticket #210 — spec-210)
// ============================================================================

/// Canal de publicação. Binário por decisão (gost#63, emenda 15059):
/// não existe canal beta — prerelease é só a dev automática, e ela vive
/// só no registro da casa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishChannel {
    Dev,
    Stable,
}

/// Registro de destino de um passo de publicação. O registro é sempre
/// nomeado explicitamente (SPEC §10.6: "publicar" sem registro nomeado
/// é frase incompleta).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishRegistry {
    Gambi,
    CratesIo,
}

impl std::fmt::Display for PublishRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PublishRegistry::Gambi => write!(f, "registro Cargo da Gambi (gambi)"),
            PublishRegistry::CratesIo => write!(f, "crates.io"),
        }
    }
}

/// Manifesto que um passo de publicação usa: o original do repo ou a
/// reescrita para o crates.io, que vive só na cópia do artefato
/// (emenda 14989: nenhum manifesto reescrito pousa na main).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublishManifest {
    Original,
    Rewritten(String),
}

/// Um passo do plano de publicação dupla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishStep {
    pub registry: PublishRegistry,
    pub package_name: String,
    pub manifest: PublishManifest,
}

/// Declaração de publicação dupla lida de `[package.metadata.cccp]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DualPublishDeclaration {
    pub public_name: Option<String>,
    pub internal: bool,
}

/// Lê a declaração de publicação dupla de um manifesto. `public-name`
/// junto de `internal = true` é declaração conflitante e falha rápido.
pub fn manifest_dual_publish_declaration(text: &str) -> Result<DualPublishDeclaration, String> {
    let Some(value) = parse_manifest(text) else {
        return Ok(DualPublishDeclaration::default());
    };
    let metadata = value
        .get("package")
        .and_then(|p| p.get("metadata"))
        .and_then(|m| m.get("cccp"));
    let Some(metadata) = metadata else {
        return Ok(DualPublishDeclaration::default());
    };
    let public_name = metadata
        .get("public-name")
        .and_then(|n| n.as_str())
        .map(|s| s.to_string());
    let internal = metadata
        .get("internal")
        .and_then(|i| i.as_bool())
        .unwrap_or(false);
    if internal && public_name.is_some() {
        return Err(
            "ERR_DUAL_PUBLISH_CONFLICTING_DECLARATION: o manifesto declara `public-name` e \
             `internal = true` ao mesmo tempo em [package.metadata.cccp] — uma crate interna \
             não tem nome público; remova uma das duas declarações."
                .to_string(),
        );
    }
    Ok(DualPublishDeclaration {
        public_name,
        internal,
    })
}

/// Versão do pacote de um manifesto (`[package] version`).
pub fn manifest_package_version(text: &str) -> Option<String> {
    let value = parse_manifest(text)?;
    value
        .get("package")
        .and_then(|p| p.get("version"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

/// Reescreve o manifesto para o crates.io: troca `package.name` pelo
/// nome público e remove `registry = "gambi"` das tabelas de
/// dependência. Preserva `[[bin]]` e todo o resto — renomear é só o
/// pacote (gost#64). A reescrita nunca toca o arquivo da main: ela é o
/// conteúdo da cópia do artefato de release.
pub fn rewrite_manifest_for_crates_io(text: &str, public_name: &str) -> Result<String, String> {
    let mut value = parse_manifest(text).ok_or_else(|| {
        "ERR_DUAL_PUBLISH_MANIFEST_INVALID: Cargo.toml não é TOML válido".to_string()
    })?;
    let package = value
        .get_mut("package")
        .and_then(|p| p.as_table_mut())
        .ok_or_else(|| {
            "ERR_DUAL_PUBLISH_MANIFEST_INVALID: manifesto sem tabela [package]".to_string()
        })?;
    package.insert(
        "name".to_string(),
        toml::Value::String(public_name.to_string()),
    );

    fn strip_gambi_registry(value: &mut toml::Value) {
        match value {
            toml::Value::Table(table) => {
                let is_gambi = table.get("registry").and_then(|r| r.as_str()) == Some("gambi");
                if is_gambi {
                    table.remove("registry");
                }
                for (_, v) in table.iter_mut() {
                    strip_gambi_registry(v);
                }
            }
            toml::Value::Array(items) => {
                for v in items.iter_mut() {
                    strip_gambi_registry(v);
                }
            }
            _ => {}
        }
    }
    if let Some(root) = value.as_table_mut() {
        for key in ["dependencies", "build-dependencies", "dev-dependencies"] {
            if let Some(deps) = root.get_mut(key) {
                strip_gambi_registry(deps);
            }
        }
        if let Some(ws_deps) = root
            .get_mut("workspace")
            .and_then(|w| w.get_mut("dependencies"))
        {
            strip_gambi_registry(ws_deps);
        }
        // Tabelas por alvo: [target.'cfg(...)'.dependencies]
        if let Some(target) = root.get_mut("target") {
            strip_gambi_registry(target);
        }
    }

    toml::to_string(&value).map_err(|e| {
        format!("ERR_DUAL_PUBLISH_MANIFEST_INVALID: falha ao serializar a cópia do manifesto: {e}")
    })
}

/// Monta o plano de publicação dupla de um manifesto, sem I/O.
///
/// - Dev: um passo só — Gambi, nome interno, manifesto original.
/// - Stable: Gambi (nome interno) e, para crate pública, crates.io
///   (nome público, manifesto reescrito). Versão pré-estável no canal
///   Stable é recusada: o crates.io só recebe estável.
pub fn plan_dual_publish(
    manifest_text: &str,
    channel: PublishChannel,
) -> Result<Vec<PublishStep>, String> {
    let internal_name = manifest_package_name(manifest_text).ok_or_else(|| {
        "ERR_DUAL_PUBLISH_MANIFEST_INVALID: manifesto sem [package] name".to_string()
    })?;
    let declaration = manifest_dual_publish_declaration(manifest_text)?;

    let gambi_step = PublishStep {
        registry: PublishRegistry::Gambi,
        package_name: internal_name,
        manifest: PublishManifest::Original,
    };

    match channel {
        PublishChannel::Dev => Ok(vec![gambi_step]),
        PublishChannel::Stable => {
            let version = manifest_package_version(manifest_text).unwrap_or_default();
            if version.contains('-') || version.contains('+') {
                return Err(format!(
                    "ERR_DUAL_PUBLISH_PRERELEASE_IN_STABLE: a versão '{version}' é pré-estável \
                     e não entra no canal estável — prerelease vive só no registro Cargo da \
                     Gambi, como dev automática; o crates.io só recebe tag estável (gost#63)."
                ));
            }
            let mut steps = vec![gambi_step];
            if let Some(public_name) = declaration.public_name {
                let rewritten = rewrite_manifest_for_crates_io(manifest_text, &public_name)?;
                steps.push(PublishStep {
                    registry: PublishRegistry::CratesIo,
                    package_name: public_name,
                    manifest: PublishManifest::Rewritten(rewritten),
                });
            }
            Ok(steps)
        }
    }
}

/// Materializa a cópia do artefato de release: copia a árvore do crate
/// (sem `.git` e sem `target`) para um diretório temporário e grava
/// `manifest_text` como o `Cargo.toml` da cópia. O original não é
/// tocado. Quem chama remove o diretório ao fim.
pub fn materialize_publish_copy(root: &Path, manifest_text: &str) -> Result<PathBuf, String> {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dest = std::env::temp_dir().join(format!(
        "cccp-dual-publish-{}-{}",
        std::process::id(),
        nonce
    ));
    fn copy_recursive(src: &Path, dst: &Path) -> Result<(), String> {
        fs::create_dir_all(dst)
            .map_err(|e| format!("Falha ao criar cópia do artefato em {}: {e}", dst.display()))?;
        let entries = fs::read_dir(src).map_err(|e| {
            format!(
                "Falha ao ler {} para a cópia do artefato: {e}",
                src.display()
            )
        })?;
        for entry in entries.flatten() {
            let name = entry.file_name();
            if name == ".git" || name == "target" {
                continue;
            }
            let target = dst.join(&name);
            let file_type = entry.file_type().map_err(|e| e.to_string())?;
            if file_type.is_dir() {
                copy_recursive(&entry.path(), &target)?;
            } else if file_type.is_file() {
                fs::copy(entry.path(), &target).map_err(|e| {
                    format!(
                        "Falha ao copiar {} para a cópia do artefato: {e}",
                        entry.path().display()
                    )
                })?;
            }
        }
        Ok(())
    }
    copy_recursive(root, &dest)?;
    fs::write(dest.join("Cargo.toml"), manifest_text)
        .map_err(|e| format!("Falha ao gravar o manifesto reescrito na cópia do artefato: {e}"))?;
    Ok(dest)
}

/// Executa um plano de publicação, passo a passo, nomeando o registro
/// de cada passo no log retornado. O `runner` recebe o passo e o
/// diretório de trabalho (o repo, no passo de manifesto original; a
/// cópia do artefato, no passo reescrito) e devolve uma linha de
/// resultado. Falha de um passo aborta a execução nomeando o registro.
pub fn execute_publish_plan(
    root: &Path,
    steps: &[PublishStep],
    runner: &mut dyn FnMut(&PublishStep, &Path) -> Result<String, String>,
) -> Result<Vec<String>, String> {
    let mut log = Vec::new();
    for step in steps {
        let outcome = match &step.manifest {
            PublishManifest::Original => runner(step, root),
            PublishManifest::Rewritten(text) => {
                let copy = materialize_publish_copy(root, text)?;
                let result = runner(step, &copy);
                let _ = fs::remove_dir_all(&copy);
                result
            }
        };
        match outcome {
            Ok(detail) => log.push(format!(
                "{}: pacote {} publicado ({})",
                step.registry, step.package_name, detail
            )),
            Err(e) => {
                return Err(format!(
                    "Falha ao publicar o pacote {} no {}: {}",
                    step.package_name, step.registry, e
                ))
            }
        }
    }
    Ok(log)
}

/// Executor de produção: `cargo publish` no diretório dado. Para a
/// Gambi, `--registry gambi`; para o crates.io, o registro default do
/// cargo. Credenciais são do ambiente (escrita em registro é ato
/// credenciado, SPEC §10.7) — a ferramenta não as conhece.
pub fn cargo_publish_runner(step: &PublishStep, workdir: &Path) -> Result<String, String> {
    let mut cmd = Command::new("cargo");
    cmd.arg("publish").current_dir(workdir);
    if step.registry == PublishRegistry::Gambi {
        cmd.args(["--registry", "gambi"]);
    }
    let output = cmd
        .output()
        .map_err(|e| format!("falha ao executar 'cargo publish': {e}"))?;
    if output.status.success() {
        Ok("cargo publish concluído".to_string())
    } else {
        Err(format!(
            "cargo publish saiu com {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// Publica a release selada nos registros, conforme o plano do canal
/// Stable sobre o `Cargo.toml` do repo. Sem `Cargo.toml`, não há crate
/// a publicar e o passo é registrado como pulado.
pub fn publish_release_registries(repo_root: &Path) -> Result<Vec<String>, String> {
    let manifest_path = repo_root.join("Cargo.toml");
    if !manifest_path.is_file() {
        return Ok(vec![
            "Publicação dupla: repositório sem Cargo.toml — nenhum registro a publicar."
                .to_string(),
        ]);
    }
    let text = fs::read_to_string(&manifest_path)
        .map_err(|e| format!("Falha ao ler {}: {e}", manifest_path.display()))?;
    let steps = plan_dual_publish(&text, PublishChannel::Stable)?;
    let mut runner = |step: &PublishStep, workdir: &Path| cargo_publish_runner(step, workdir);
    execute_publish_plan(repo_root, &steps, &mut runner)
}

/// Extrai mensagens de commits convencionais no range especificado
pub fn fetch_commits_in_range(
    repo_root: &Path,
    range: Option<&str>,
) -> Result<Vec<String>, String> {
    let mut cmd = Command::new("git");
    cmd.arg("log").arg("--format=%s").current_dir(repo_root);

    if let Some(r) = range {
        cmd.arg(r);
    } else {
        // Tenta obter da última tag anotada até HEAD
        let latest_tag_out = Command::new("git")
            .args(["describe", "--tags", "--abbrev=0"])
            .current_dir(repo_root)
            .output();

        if let Ok(out) = latest_tag_out {
            if out.status.success() {
                let tag = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !tag.is_empty() {
                    cmd.arg(format!("{tag}..HEAD"));
                }
            }
        }
    }

    let output = cmd
        .output()
        .map_err(|e| format!("Falha ao executar git log: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines = stdout
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    Ok(lines)
}

/// Agrupa commits convencionais e formata a seção do CHANGELOG.md (Keep a Changelog)
pub fn generate_changelog(version: &str, date: &str, commits: &[impl AsRef<str>]) -> String {
    let mut feats = Vec::new();
    let mut fixes = Vec::new();
    let mut docs = Vec::new();
    let mut perfs = Vec::new();
    let mut refactors = Vec::new();
    let mut tests = Vec::new();
    let mut chores = Vec::new();

    for commit_line in commits {
        let line = commit_line.as_ref().trim();
        if line.is_empty() {
            continue;
        }

        let formatted = format_commit_entry(line);

        if line.starts_with("feat") {
            feats.push(formatted);
        } else if line.starts_with("fix") {
            fixes.push(formatted);
        } else if line.starts_with("docs") {
            docs.push(formatted);
        } else if line.starts_with("perf") {
            perfs.push(formatted);
        } else if line.starts_with("refactor") {
            refactors.push(formatted);
        } else if line.starts_with("test") {
            tests.push(formatted);
        } else {
            chores.push(formatted);
        }
    }

    let mut out = String::new();
    out.push_str(&format!("## [{version}] - {date}\n\n"));

    if !feats.is_empty() {
        out.push_str("### Features\n");
        for f in feats {
            out.push_str(&format!("- {f}\n"));
        }
        out.push('\n');
    }

    if !fixes.is_empty() {
        out.push_str("### Bug Fixes\n");
        for f in fixes {
            out.push_str(&format!("- {f}\n"));
        }
        out.push('\n');
    }

    if !perfs.is_empty() {
        out.push_str("### Performance\n");
        for f in perfs {
            out.push_str(&format!("- {f}\n"));
        }
        out.push('\n');
    }

    if !refactors.is_empty() {
        out.push_str("### Refactoring\n");
        for f in refactors {
            out.push_str(&format!("- {f}\n"));
        }
        out.push('\n');
    }

    if !docs.is_empty() {
        out.push_str("### Documentation\n");
        for f in docs {
            out.push_str(&format!("- {f}\n"));
        }
        out.push('\n');
    }

    if !tests.is_empty() {
        out.push_str("### Testing\n");
        for f in tests {
            out.push_str(&format!("- {f}\n"));
        }
        out.push('\n');
    }

    if !chores.is_empty() {
        out.push_str("### Maintenance\n");
        for f in chores {
            out.push_str(&format!("- {f}\n"));
        }
        out.push('\n');
    }

    out
}

fn format_commit_entry(line: &str) -> String {
    if let Some((prefix, desc)) = line.split_once(':') {
        let desc = desc.trim();
        if let Some(open) = prefix.find('(') {
            if let Some(close) = prefix.find(')') {
                let scope = &prefix[open + 1..close];
                return format!("**{scope}:** {desc}");
            }
        }
        return desc.to_string();
    }
    line.to_string()
}

/// Atualiza ou insere a seção no arquivo CHANGELOG.md de forma não-destrutiva
pub fn update_changelog_file(changelog_path: &Path, section_content: &str) -> Result<(), String> {
    let existing = if changelog_path.exists() {
        fs::read_to_string(changelog_path)
            .map_err(|e| format!("Falha ao ler {}: {e}", changelog_path.display()))?
    } else {
        "# Changelog\n\nAll notable changes to this project will be documented in this file.\n\nThe format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),\nand this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).\n\n".to_string()
    };

    let insertion_index = if let Some(pos) = existing.find("## [") {
        pos
    } else {
        existing.len()
    };

    let mut new_content = String::new();
    new_content.push_str(&existing[..insertion_index]);
    if !new_content.ends_with("\n\n") {
        if !new_content.ends_with('\n') {
            new_content.push('\n');
        }
        new_content.push('\n');
    }
    new_content.push_str(section_content.trim_end());
    new_content.push_str("\n\n");
    new_content.push_str(&existing[insertion_index..]);

    fs::write(changelog_path, new_content.trim_start())
        .map_err(|e| format!("Falha ao escrever {}: {e}", changelog_path.display()))?;
    Ok(())
}

/// Executa a orquestração completa do subcomando cccp tag
pub fn execute_release_tag(
    repo_root: &Path,
    options: &ReleaseTagOptions,
) -> Result<String, String> {
    // 0. Guarda do cccp#211 (spec-211): app Rust com dependência interna em
    // versão dev não sai como release estável. Antes de qualquer efeito.
    guard_release_against_dev_deps(repo_root)?;

    // 1. Determinar versão limpa
    let clean_version = if let Some(ref v) = options.version {
        v.trim_start_matches('v').trim().to_string()
    } else {
        let repo = GitRepo::open(Some(repo_root))
            .map_err(|e| format!("Não foi possível abrir repositório git: {e}"))?;
        let predicted = calculate_version(&repo, "0.1.0", options.no_v, None)?;
        predicted.target_version
    };

    if clean_version.contains("-dev") || clean_version.contains('+') {
        return Err(format!(
            "Versão inválida para release tag: '{clean_version}'. Não pode conter sufixos -dev ou metadados de build."
        ));
    }

    let tag_name = if options.no_v {
        clean_version.clone()
    } else {
        format!("v{clean_version}")
    };

    // 2. Escrever versão limpa no arquivo VERSION e sincronizar manifestos antes do Gate
    fs::write(
        repo_root.join("VERSION"),
        format!("{}\n", clean_version.trim()),
    )
    .map_err(|e| format!("Falha ao escrever VERSION: {e}"))?;
    let mut manifest_files =
        crate::semver_calc::sync_project_manifests(repo_root, &clean_version).unwrap_or_default();

    // 3. Gerar e atualizar CHANGELOG.md
    let today = {
        let out = Command::new("date").arg("+%Y-%m-%d").output();
        if let Ok(o) = out {
            String::from_utf8_lossy(&o.stdout).trim().to_string()
        } else {
            "2026-10-14".to_string()
        }
    };

    let commits = fetch_commits_in_range(repo_root, None).unwrap_or_default();
    let changelog_section = generate_changelog(&clean_version, &today, &commits);
    let changelog_file = repo_root.join("CHANGELOG.md");
    let _ = update_changelog_file(&changelog_file, &changelog_section);

    // Pre-Tag Gate: Auditoria rigorosa de CI em container antes de selar a release estável
    if std::env::var("CCCP_SKIP_PRE_TAG_CI").as_deref() != Ok("1") {
        let theme = Theme::init(true);
        let branch = Command::new("git")
            .args(["symbolic-ref", "--short", "HEAD"])
            .current_dir(repo_root)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_else(|_| "HEAD".to_string());

        let ci_ok = crate::act::act_ci_gate(repo_root, "origin", &branch, &theme, 0)
            .map_err(|e| format!("Erro no Gate Pré-Tag: {e}"))?;

        if !ci_ok {
            return Err("Gate Pré-Tag falhou: a suíte de validação em container rejeitou a release. Corrija as falhas antes de gerar a tag ou defina CCCP_SKIP_PRE_TAG_CI=1.".to_string());
        }
    }

    // 4. Git add & commit (preserva os manifestos sincronizados no passo 2 + eventuais ajustes pós-gate)
    manifest_files.extend(
        crate::semver_calc::sync_project_manifests(repo_root, &clean_version).unwrap_or_default(),
    );
    manifest_files.sort();
    manifest_files.dedup();
    let mut add_cmd = Command::new("git");
    add_cmd.args(["add", "VERSION"]).current_dir(repo_root);
    for f in &manifest_files {
        add_cmd.arg(f);
    }
    if changelog_file.exists() {
        add_cmd.arg("CHANGELOG.md");
    }
    let add_status = add_cmd
        .status()
        .map_err(|e| format!("git add failed: {e}"))?;
    if !add_status.success() {
        return Err("Falha ao adicionar arquivos de release no git".to_string());
    }

    let commit_msg = if let Some(ref t) = options.title {
        format!("chore(release): v{clean_version} - {t}")
    } else {
        format!("chore(release): v{clean_version}")
    };

    let mut commit_cmd = Command::new("git");
    commit_cmd
        .args(["commit", "-m", &commit_msg])
        .env("CCCP_MAESTRO_ACTIVE", "1")
        // Sinaliza ao hook pre-commit que estamos selando uma release limpa (não sobrescrever VERSION para -dev.)
        .env("CCCP_RELEASE_TAG", "1")
        .current_dir(repo_root);
    let commit_status = commit_cmd
        .status()
        .map_err(|e| format!("git commit failed: {e}"))?;
    if !commit_status.success() {
        return Err("Falha ao criar commit de release".to_string());
    }

    // 5. Git tag
    let mut tag_cmd = Command::new("git");
    tag_cmd.arg("tag");

    let has_signing_key = {
        let key_out = Command::new("git")
            .args(["config", "user.signingkey"])
            .current_dir(repo_root)
            .output();
        key_out
            .map(|o| o.status.success() && !o.stdout.is_empty())
            .unwrap_or(false)
    };

    if options.sign || has_signing_key {
        tag_cmd.arg("-s");
    } else {
        tag_cmd.arg("-a");
    }

    tag_cmd.arg(&tag_name);

    let annotation = if let Some(ref m) = options.message {
        m.clone()
    } else if let Some(ref t) = options.title {
        format!("Release {tag_name}: {t}")
    } else {
        format!("Release {tag_name}")
    };

    tag_cmd.args(["-m", &annotation]);
    tag_cmd.current_dir(repo_root);

    let tag_status = tag_cmd
        .status()
        .map_err(|e| format!("git tag failed: {e}"))?;
    if !tag_status.success() {
        return Err(format!("Falha ao criar git tag '{tag_name}'"));
    }

    // 6. Publicação dupla (ticket #210 — spec-210): com `--publish`, a
    // tag selada é publicada nos registros do plano Stable. A tag já
    // existe neste ponto; uma falha aqui é nomeada como falha de
    // publicação pós-tag, nunca como falha da tag.
    if options.publish {
        match publish_release_registries(repo_root) {
            Ok(lines) => {
                for line in &lines {
                    println!("✓ {line}");
                }
            }
            Err(e) => {
                return Err(format!(
                    "A tag '{tag_name}' foi criada, mas a publicação dupla falhou: {e}. \
                     Corrija a causa e repita só a publicação (a tag não precisa ser refeita)."
                ));
            }
        }
    }

    Ok(tag_name)
}

/// Handler CLI para cccp changelog
pub fn cmd_changelog(
    repo_root: &Path,
    options: &ChangelogOptions,
    theme: &Theme,
) -> Result<(), String> {
    let commits = fetch_commits_in_range(repo_root, options.range.as_deref())?;
    let today = {
        let out = Command::new("date").arg("+%Y-%m-%d").output();
        if let Ok(o) = out {
            String::from_utf8_lossy(&o.stdout).trim().to_string()
        } else {
            "2026-10-14".to_string()
        }
    };

    let target_version = {
        let repo = GitRepo::open(Some(repo_root)).ok();
        repo.and_then(|r| calculate_version(&r, "0.1.0", false, None).ok())
            .map(|p| p.target_version)
            .unwrap_or_else(|| "Unreleased".to_string())
    };

    let content = generate_changelog(&target_version, &today, &commits);

    if options.dry_run {
        println!("{}", theme.bold("★ CHANGELOG PREVIEW ★\n"));
        println!("{content}");
    } else {
        let dest = repo_root.join(&options.output);
        update_changelog_file(&dest, &content)?;
        println!(
            "{} Changelog gravado com sucesso em: {}",
            theme.green("✓"),
            dest.display()
        );
    }

    Ok(())
}
