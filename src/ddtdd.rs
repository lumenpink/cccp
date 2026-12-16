//! DD-TDD Phase and Lifecycle Engine (GOST 2.0 / Kollontai 2.0)
//! Implements deterministic branch inference, phase progression state machine,
//! message formatting with phase suffixes, phase guards, resolution report validations,
//! and CLI handlers for `cccp start`, `cccp commit`, and `cccp close`.

use crate::cli::{CloseArgs, CommitArgs, StartArgs};
use crate::commit_exec::{execute_commit, CommitOptions};
use crate::cultural::Theme;
use std::fmt;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

/// The 7 active execution phases of the GOST DD-TDD cycle (Phases 3 to 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DdtddPhase {
    /// Fase 3: Doc / Spec (Zero produção)
    Ph3,
    /// Fase 4: Red Test (Teste comprovadamente falho)
    Ph4,
    /// Fase 5: Green Implement (Implementação mínima funcional)
    Ph5,
    /// Fase 6: Refactor (Limpeza, idiomático, zero warnings)
    Ph6,
    /// Fase 7: Mutation Test (Eliminação de mutantes no diff)
    Ph7,
    /// Fase 8: Quality Gate (Hygiene, linter, formatação determinística)
    Ph8,
    /// Fase 9: Finish & Close (Laudo de resolução e fechamento do ticket)
    Ph9,
}

impl fmt::Display for DdtddPhase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DdtddPhase::Ph3 => write!(f, "ph3"),
            DdtddPhase::Ph4 => write!(f, "ph4"),
            DdtddPhase::Ph5 => write!(f, "ph5"),
            DdtddPhase::Ph6 => write!(f, "ph6"),
            DdtddPhase::Ph7 => write!(f, "ph7"),
            DdtddPhase::Ph8 => write!(f, "ph8"),
            DdtddPhase::Ph9 => write!(f, "ph9"),
        }
    }
}

impl DdtddPhase {
    pub fn description(&self) -> &'static str {
        match self {
            DdtddPhase::Ph3 => "Fase 3: Doc/Spec (Contrato preliminar em docs/ - Zero produção)",
            DdtddPhase::Ph4 => {
                "Fase 4: Red Test (Adicionar teste automatizado comprovadamente falho)"
            }
            DdtddPhase::Ph5 => {
                "Fase 5: Green Implement (Implementação funcional fazendo testes passarem)"
            }
            DdtddPhase::Ph6 => "Fase 6: Refactor (Limpeza de código, idiomático, zero warnings)",
            DdtddPhase::Ph7 => "Fase 7: Mutation Test (Eliminação de mutantes no diff)",
            DdtddPhase::Ph8 => "Fase 8: Quality Gate (Formatador e linters rápidos -D warnings)",
            DdtddPhase::Ph9 => "Fase 9: Finish & Close (Laudo textual de resolução e fechamento)",
        }
    }
}

/// Parses the `-p / --phase` CLI argument into a valid commit phase (Ph3..Ph8).
pub fn parse_phase_arg(input: &str) -> Result<DdtddPhase, String> {
    let clean = input.trim().to_ascii_lowercase();
    match clean.as_str() {
        "3" | "ph3" => Ok(DdtddPhase::Ph3),
        "4" | "ph4" => Ok(DdtddPhase::Ph4),
        "5" | "ph5" => Ok(DdtddPhase::Ph5),
        "6" | "ph6" => Ok(DdtddPhase::Ph6),
        "7" | "ph7" => Ok(DdtddPhase::Ph7),
        "8" | "ph8" => Ok(DdtddPhase::Ph8),
        "1" | "ph1" | "2" | "ph2" => Err(
            "Fases 1 (Ticket) e 2 (Branch) não possuem commits. Inicie o ciclo com 'cccp ticket new' e 'cccp start <id>'.".to_string(),
        ),
        "9" | "ph9" => Err(
            "A Fase 9 (Finish & Close) exige laudo textual e deve ser executada obrigatoriamente através do comando 'cccp close \"<resumo>\"'.".to_string(),
        ),
        other => Err(format!(
            "Fase inválida '{}'. Fases de commit aceitas: 3 a 8.",
            other
        )),
    }
}

/// Identifies if a commit attempt is of kind `chore`, which is exempt from ticket and branch guards.
pub fn is_chore_commit(cz: &CommitArgs) -> bool {
    if let Some(t) = cz.commit_type.as_deref() {
        if ["chore", "ci", "build"].contains(&t) {
            return true;
        }
    }
    if let Some(summary) = &cz.summary {
        let s = summary.trim();
        if s.starts_with("chore:")
            || s.starts_with("chore(")
            || s.starts_with("ci:")
            || s.starts_with("ci(")
            || s.starts_with("build:")
            || s.starts_with("build(")
        {
            return true;
        }
    }
    if let Some(msg) = &cz.message {
        let m = msg.trim();
        if m.starts_with("chore:")
            || m.starts_with("chore(")
            || m.starts_with("ci:")
            || m.starts_with("ci(")
            || m.starts_with("build:")
            || m.starts_with("build(")
        {
            return true;
        }
    }
    false
}

/// Infers ticket ID, conventional commit kind, and title slug from branch name.
/// Expected branch pattern: `<kind>/<id>-<slug>`
pub fn infer_ticket_from_branch(branch: &str) -> Option<(u64, String, String)> {
    let trimmed = branch.trim();
    let parts: Vec<&str> = trimmed.splitn(2, '/').collect();
    if parts.len() != 2 {
        return None;
    }
    let kind = parts[0];
    let valid_kinds = [
        "feat", "fix", "docs", "refactor", "test", "chore", "perf", "ci", "build", "style",
    ];
    if !valid_kinds.contains(&kind) {
        return None;
    }
    let rest = parts[1];
    let hyphen_pos = rest.find('-')?;
    let id_str = &rest[..hyphen_pos];
    let slug = &rest[hyphen_pos + 1..];
    let id: u64 = id_str.parse().ok()?;
    if slug.is_empty() {
        return None;
    }
    Some((id, kind.to_string(), slug.to_string()))
}

/// Infers the next required DD-TDD phase based on kind and commit history.
/// For short cycles (docs, style), ph3 transitions directly to ph8.
pub fn infer_next_phase_for_kind(kind: &str, log_messages: &[&str]) -> DdtddPhase {
    let is_short = kind == "docs" || kind == "style";
    for msg in log_messages {
        let trimmed = msg.trim();
        if trimmed.contains("- ph8)") {
            return DdtddPhase::Ph9;
        }
        if trimmed.contains("- ph7)") {
            return DdtddPhase::Ph8;
        }
        if trimmed.contains("- ph6)") {
            return DdtddPhase::Ph7;
        }
        if trimmed.contains("- ph5)") {
            return DdtddPhase::Ph6;
        }
        if trimmed.contains("- ph4)") {
            return DdtddPhase::Ph5;
        }
        if trimmed.contains("- ph3)") {
            if is_short {
                return DdtddPhase::Ph8;
            }
            return DdtddPhase::Ph4;
        }
    }
    DdtddPhase::Ph3
}

/// Infers the next required DD-TDD phase based on the commit history of the branch.
pub fn infer_next_phase(log_messages: &[&str]) -> DdtddPhase {
    infer_next_phase_for_kind("feat", log_messages)
}

/// Formats a conventional commit message tagged with ticket ID and phase suffix.
pub fn format_phase_commit(
    kind: &str,
    scope: Option<&str>,
    summary: &str,
    ticket_id: u64,
    phase: DdtddPhase,
) -> String {
    let scope_part = match scope {
        Some(s) if !s.trim().is_empty() => format!("({})", s.trim()),
        _ => String::new(),
    };
    format!("{kind}{scope_part}: {summary} (ref #{ticket_id} - {phase})")
}

/// Formats a final closing commit message tagged with ticket ID and Phase 9 suffix.
pub fn format_close_commit(
    kind: &str,
    scope: Option<&str>,
    summary: &str,
    ticket_id: u64,
) -> String {
    let scope_part = match scope {
        Some(s) if !s.trim().is_empty() => format!("({})", s.trim()),
        _ => String::new(),
    };
    format!("{kind}{scope_part}: {summary} (closes #{ticket_id} - ph9)")
}

/// Enforces phase guards on staged files (e.g. no production/test code in Phase 3).
pub fn validate_phase_guards(phase: DdtddPhase, staged_files: &[&str]) -> Result<(), String> {
    if phase == DdtddPhase::Ph3 {
        let forbidden_prefixes = ["src/", "lib/", "tests/", "bin/", "R/"];
        for file in staged_files {
            for prefix in &forbidden_prefixes {
                if file.starts_with(prefix) {
                    return Err(format!(
                        "Trava da Fase 3 violada: arquivo '{}' não pode ser modificado na Fase 3 (Doc/Spec).",
                        file
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Validates that the Phase 9 resolution report meets GOST requirements.
/// Requires headers `[Summary]:` (or `[Resumo]:`), `[Solution]:` (or `[Solução]:`), `[Validation]:` (or `[Validação]:`) and minimum 80 characters.
pub fn validate_resolution_report(body: &str) -> Result<(), String> {
    let trimmed = body.trim();
    if trimmed.chars().count() < 80 {
        return Err(format!(
            "Laudo de resolução muito curto ({} caracteres). Mínimo exigido pela norma GOST: 80 caracteres.",
            trimmed.chars().count()
        ));
    }
    let has_summary = trimmed.contains("[Summary]:") || trimmed.contains("[Resumo]:");
    if !has_summary {
        return Err(
            "Laudo de resolução incompleto. Cabeçalho obrigatório ausente: '[Summary]:' (ou '[Resumo]:')"
                .to_string(),
        );
    }
    let has_solution = trimmed.contains("[Solution]:") || trimmed.contains("[Solução]:");
    if !has_solution {
        return Err(
            "Laudo de resolução incompleto. Cabeçalho obrigatório ausente: '[Solution]:' (ou '[Solução]:')"
                .to_string(),
        );
    }
    let has_validation = trimmed.contains("[Validation]:") || trimmed.contains("[Validação]:");
    if !has_validation {
        return Err(
            "Laudo de resolução incompleto. Cabeçalho obrigatório ausente: '[Validation]:' (ou '[Validação]:')"
                .to_string(),
        );
    }
    Ok(())
}

// ----------------------------------------------------------------------------
// Phase 4 Red Proof (cccp#207, docs/spec-207-prova-de-vermelho-fase-4.md)
// ----------------------------------------------------------------------------

/// Verifiable record of a Phase 4 red proof, serialized as a commit trailer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedProofRecord {
    /// Short SHA of HEAD before the change (the parent of the ph4 commit).
    pub pre_sha: String,
    /// Total number of new/changed tests executed against the previous tree.
    pub total: usize,
    /// Names of the tests that failed on the previous tree (the red ones).
    pub failed: Vec<String>,
}

/// One commit of a branch history, newest first, for structural verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryCommit {
    pub sha: String,
    pub parent: String,
    pub message: String,
}

fn push_unique_name(names: &mut Vec<String>, name: String) {
    if !name.is_empty() && !names.contains(&name) {
        names.push(name);
    }
}

fn extract_fn_name(code: &str) -> Option<String> {
    let idx = code.find("fn ")?;
    let rest = &code[idx + 3..];
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// Extracts the names of new or changed tests from a `git diff` patch text.
///
/// Sources, in order of appearance:
/// - added `#[test]` / `#[tokio::test]` attributes followed by `fn <name>`
///   (any file — unit tests live inside `src/` too);
/// - hunk headers (`@@ ... @@ fn <name>`) naming the function enclosing a
///   change, but only inside test files (production files would otherwise
///   leak production function names).
pub fn extract_test_names_from_diff(diff: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let mut current_file: Option<String> = None;
    let mut pending_attr = false;

    for line in diff.lines() {
        if let Some(path) = line.strip_prefix("+++ b/") {
            current_file = Some(path.trim().to_string());
            pending_attr = false;
            continue;
        }
        if line.starts_with("diff ") {
            current_file = None;
            pending_attr = false;
            continue;
        }
        if line.starts_with("@@") {
            let in_test_file = current_file
                .as_deref()
                .map(is_test_file_path)
                .unwrap_or(false);
            if in_test_file {
                if let Some(pos) = line.rfind("@@") {
                    if let Some(name) = extract_fn_name(&line[pos + 2..]) {
                        push_unique_name(&mut names, name);
                    }
                }
            }
            pending_attr = false;
            continue;
        }
        if line.starts_with("---") {
            continue;
        }
        if let Some(added) = line.strip_prefix('+') {
            let code = added.trim();
            if code.starts_with("#[test]")
                || code.starts_with("#[test(")
                || code.starts_with("#[tokio::test]")
            {
                pending_attr = true;
                continue;
            }
            if pending_attr {
                if let Some(name) = extract_fn_name(code) {
                    push_unique_name(&mut names, name);
                    pending_attr = false;
                } else if !code.is_empty() && !code.starts_with("#[") {
                    pending_attr = false;
                }
            }
        }
    }
    names
}

/// Path-based heuristic for test files: anything under a `tests/` directory
/// or a file whose stem carries a `test` marker.
pub fn is_test_file_path(path: &str) -> bool {
    let normalized = path.replace('\\', "/");
    if normalized.contains("/tests/") || normalized.starts_with("tests/") {
        return true;
    }
    let file_name = normalized.rsplit('/').next().unwrap_or("");
    file_name.starts_with("test_")
        || file_name.ends_with("_test.rs")
        || file_name.ends_with("_tests.rs")
}

/// Serializes a red proof record as the canonical commit trailer line.
pub fn format_red_proof_trailer(record: &RedProofRecord) -> String {
    format!(
        "Red-Proof: pre={} tests={} failed={}",
        record.pre_sha,
        record.total,
        record.failed.join(",")
    )
}

/// Parses the `Red-Proof:` trailer from a commit message, if present and
/// well-formed.
pub fn parse_red_proof_trailer(message: &str) -> Option<RedProofRecord> {
    for line in message.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Red-Proof:") {
            let mut pre_sha: Option<String> = None;
            let mut total: Option<usize> = None;
            let mut failed: Option<Vec<String>> = None;
            for token in rest.split_whitespace() {
                if let Some(v) = token.strip_prefix("pre=") {
                    if !v.is_empty() {
                        pre_sha = Some(v.to_string());
                    }
                } else if let Some(v) = token.strip_prefix("tests=") {
                    total = v.parse::<usize>().ok();
                } else if let Some(v) = token.strip_prefix("failed=") {
                    if !v.is_empty() {
                        failed = Some(
                            v.split(',')
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .collect(),
                        );
                    }
                }
            }
            let failed = failed?;
            if failed.is_empty() {
                return None;
            }
            return Some(RedProofRecord {
                pre_sha: pre_sha?,
                total: total?,
                failed,
            });
        }
    }
    None
}

/// Locates the most recent ph4 commit in a newest-first history and validates
/// its red proof trailer against the commit's real parent.
fn locate_red_proof(commits: &[HistoryCommit]) -> Result<(usize, RedProofRecord), String> {
    let ph4_idx = commits
        .iter()
        .position(|c| c.message.contains("- ph4)"))
        .ok_or_else(|| {
            "ERR_RED_PROOF_NO_PH4: nenhum commit de fase 4 encontrado no histórico da branch."
                .to_string()
        })?;
    let ph4 = &commits[ph4_idx];
    let record = parse_red_proof_trailer(&ph4.message).ok_or_else(|| {
        "ERR_RED_PROOF_MISSING: o commit da fase 4 não carrega o trailer 'Red-Proof:' — a prova de vermelho não foi registrada.".to_string()
    })?;
    if !ph4.parent.starts_with(&record.pre_sha) && !record.pre_sha.starts_with(&ph4.parent) {
        return Err(format!(
            "ERR_RED_PROOF_DIVERGENT: o trailer registra pre={} mas o pai real do commit ph4 é {}.",
            record.pre_sha, ph4.parent
        ));
    }
    Ok((ph4_idx, record))
}

/// Structural verification of the red proof from branch history alone — the
/// repetition of the proof that CI performs: a ph4 commit carrying a valid
/// trailer whose `pre` matches the ph4 commit's parent, followed (later) by
/// a ph5 commit.
pub fn verify_red_proof_from_history(commits: &[HistoryCommit]) -> Result<RedProofRecord, String> {
    let (ph4_idx, record) = locate_red_proof(commits)?;
    let ph5_idx = commits.iter().position(|c| c.message.contains("- ph5)"));
    match ph5_idx {
        Some(idx) if idx < ph4_idx => Ok(record),
        _ => Err(
            "ERR_RED_PROOF_NO_PH5: nenhum commit de fase 5 posterior ao ph4 foi encontrado."
                .to_string(),
        ),
    }
}

fn get_staged_diff_text(dir: Option<&Path>) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.args(["diff", "--cached"]);
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    let output = cmd
        .output()
        .map_err(|e| format!("Falha ao obter diff do stage: {}", e))?;
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn get_head_sha(dir: Option<&Path>) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.args(["rev-parse", "HEAD"]);
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    let output = cmd
        .output()
        .map_err(|e| format!("Falha ao executar git rev-parse: {}", e))?;
    if !output.status.success() {
        return Err("HEAD inexistente: repositório sem commits".to_string());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn get_branch_history_with_parents(dir: Option<&Path>, base: &str) -> Vec<HistoryCommit> {
    let mut cmd = Command::new("git");
    cmd.args([
        "log",
        &format!("{}..HEAD", base),
        "--pretty=format:%H%x1f%P%x1f%B%x1e",
    ]);
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    let output = match cmd.output() {
        Ok(o) if o.status.success() => o,
        _ => return vec![],
    };
    let text = String::from_utf8_lossy(&output.stdout);
    let mut commits = Vec::new();
    for record in text.split('\u{1e}') {
        let record = record.trim_start_matches('\n');
        if record.trim().is_empty() {
            continue;
        }
        let mut parts = record.splitn(3, '\u{1f}');
        let sha = parts.next().unwrap_or("").trim().to_string();
        let parents = parts.next().unwrap_or("");
        let parent = parents.split_whitespace().next().unwrap_or("").to_string();
        let message = parts.next().unwrap_or("").trim().to_string();
        if !sha.is_empty() {
            commits.push(HistoryCommit {
                sha,
                parent,
                message,
            });
        }
    }
    commits
}

/// Decides whether a `cargo test` run proves the filtered test passed: the
/// process must have succeeded AND at least one suite must report `ok` with
/// a non-zero pass count. A filter that matches nothing exits 0 with only
/// "0 passed" lines — that is "not proven", never a pass.
pub fn test_run_proves_pass(output: &str, success: bool) -> bool {
    if !success {
        return false;
    }
    output
        .lines()
        .any(|l| l.contains("test result: ok") && !l.contains("0 passed"))
}

/// Runs a single named test with `cargo test` in `root`; returns true only
/// when the run proves the test passed (see `test_run_proves_pass`).
fn run_single_test(root: &Path, name: &str) -> bool {
    let output = Command::new("cargo")
        .args(["test", "--", name])
        .current_dir(root)
        .output();
    match output {
        Ok(o) => test_run_proves_pass(&String::from_utf8_lossy(&o.stdout), o.status.success()),
        Err(_) => false,
    }
}

/// Executes the Phase 4 red proof: copies the staged test files into a
/// temporary worktree at HEAD (the previous tree), runs each new test there
/// and demands at least one failure.
fn execute_red_proof(
    dir: Option<&Path>,
    names: &[String],
    staged_files: &[String],
    theme: &Theme,
) -> Result<RedProofRecord, String> {
    let root = dir.unwrap_or(Path::new("."));
    if !root.join("Cargo.toml").exists() {
        return Err(
            "ERR_RED_PROOF_UNSUPPORTED: a prova de vermelho executável está implementada apenas para projetos Rust (Cargo.toml na raiz). Consulte docs/spec-207-prova-de-vermelho-fase-4.md."
                .to_string(),
        );
    }

    let head_full = get_head_sha(dir)?;
    let pre_sha: String = head_full.chars().take(12).collect();

    // Arquivos staged que carregam testes: sob tests/ ou com #[test] no conteúdo.
    let mut test_files: Vec<String> = Vec::new();
    for file in staged_files {
        if is_test_file_path(file) {
            test_files.push(file.clone());
            continue;
        }
        let mut cmd = Command::new("git");
        cmd.args(["show", &format!(":{}", file)]);
        if let Some(d) = dir {
            cmd.current_dir(d);
        }
        if let Ok(out) = cmd.output() {
            let content = String::from_utf8_lossy(&out.stdout);
            if content.contains("#[test]") || content.contains("#[tokio::test]") {
                test_files.push(file.clone());
            }
        }
    }

    let tmp = tempfile::tempdir()
        .map_err(|e| format!("Falha ao criar diretório temporário da prova: {}", e))?;
    let wt_path = tmp.path().join("red-proof-wt");

    let mut add_cmd = Command::new("git");
    add_cmd.args([
        "worktree",
        "add",
        "--detach",
        &wt_path.to_string_lossy(),
        "HEAD",
    ]);
    if let Some(d) = dir {
        add_cmd.current_dir(d);
    }
    let add_out = add_cmd
        .output()
        .map_err(|e| format!("Falha ao criar worktree da prova: {}", e))?;
    if !add_out.status.success() {
        return Err(format!(
            "Falha ao criar worktree da prova em HEAD: {}",
            String::from_utf8_lossy(&add_out.stderr).trim()
        ));
    }

    let proof_result = (|| -> Result<Vec<String>, String> {
        // Copia a versão staged de cada arquivo de teste para o worktree.
        for file in &test_files {
            let mut cmd = Command::new("git");
            cmd.args(["show", &format!(":{}", file)]);
            if let Some(d) = dir {
                cmd.current_dir(d);
            }
            let out = cmd
                .output()
                .map_err(|e| format!("Falha ao ler '{}' do stage: {}", file, e))?;
            if !out.status.success() {
                return Err(format!("Falha ao ler '{}' do stage", file));
            }
            let dest = wt_path.join(file);
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Falha ao criar diretório no worktree: {}", e))?;
            }
            fs::write(&dest, &out.stdout)
                .map_err(|e| format!("Falha ao copiar '{}' para o worktree: {}", file, e))?;
        }

        let mut failed: Vec<String> = Vec::new();
        for name in names {
            let passed = run_single_test(&wt_path, name);
            if passed {
                println!("  Red-Proof: '{}' PASSOU na árvore anterior (verde)", name);
            } else {
                println!(
                    "  Red-Proof: '{}' FALHOU na árvore anterior (vermelho ✓)",
                    name
                );
                failed.push(name.clone());
            }
        }
        Ok(failed)
    })();

    // Limpeza do worktree em todos os caminhos.
    let mut rm_cmd = Command::new("git");
    rm_cmd.args(["worktree", "remove", "--force", &wt_path.to_string_lossy()]);
    if let Some(d) = dir {
        rm_cmd.current_dir(d);
    }
    let _ = rm_cmd.output();
    let mut prune_cmd = Command::new("git");
    prune_cmd.args(["worktree", "prune"]);
    if let Some(d) = dir {
        prune_cmd.current_dir(d);
    }
    let _ = prune_cmd.output();

    let failed = proof_result?;
    if failed.is_empty() {
        return Err(format!(
            "ERR_RED_PROOF_BORN_GREEN: todos os {} teste(s) novo(s) já passam na árvore anterior ({}). Teste que nasce verde não prova nada — ajuste o teste para falhar antes da implementação.",
            names.len(),
            theme.cyan(&pre_sha)
        ));
    }

    Ok(RedProofRecord {
        pre_sha,
        total: names.len(),
        failed,
    })
}

/// Phase 5 gate: validates the ph4 trailer from history and re-runs every
/// test that was red, demanding all of them green on the current tree.
fn verify_phase5_green_gate(dir: Option<&Path>) -> Result<RedProofRecord, String> {
    let root = dir.unwrap_or(Path::new("."));
    if !root.join("Cargo.toml").exists() {
        return Err(
            "ERR_RED_PROOF_UNSUPPORTED: a conferência da fase 5 está implementada apenas para projetos Rust (Cargo.toml na raiz). Consulte docs/spec-207-prova-de-vermelho-fase-4.md."
                .to_string(),
        );
    }
    let history = get_branch_history_with_parents(dir, "main");
    let (_, record) = locate_red_proof(&history)?;

    let mut still_red: Vec<String> = Vec::new();
    for name in &record.failed {
        if run_single_test(root, name) {
            println!("  Red-Proof: '{}' agora passa (verde ✓)", name);
        } else {
            println!("  Red-Proof: '{}' AINDA falha na árvore atual", name);
            still_red.push(name.clone());
        }
    }
    if !still_red.is_empty() {
        return Err(format!(
            "ERR_RED_PROOF_STILL_RED: a fase 5 exige os testes da prova de vermelho verdes; ainda falham: {}.",
            still_red.join(", ")
        ));
    }
    Ok(record)
}

// ----------------------------------------------------------------------------
// CLI Execution Handlers
// ----------------------------------------------------------------------------

fn get_current_branch(dir: Option<&Path>) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.args(["symbolic-ref", "--short", "HEAD"]);
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    let output = cmd
        .output()
        .map_err(|e| format!("Falha ao invocar git symbolic-ref: {}", e))?;
    if !output.status.success() {
        return Err("HEAD está detached ou repositório não inicializado".to_string());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn get_staged_files(dir: Option<&Path>) -> Result<Vec<String>, String> {
    let mut cmd = Command::new("git");
    cmd.args(["diff", "--cached", "--name-only"]);
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    let output = cmd
        .output()
        .map_err(|e| format!("Falha ao obter diff do stage: {}", e))?;
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(text
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect())
}

fn get_branch_recent_commit_messages(dir: Option<&Path>, base: &str) -> Vec<String> {
    let mut cmd = Command::new("git");
    cmd.args(["log", &format!("{}..HEAD", base), "--oneline"]);
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    if let Ok(output) = cmd.output() {
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout);
            return text
                .lines()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }
    }
    // Fallback: últimos 10 commits
    let mut cmd2 = Command::new("git");
    cmd2.args(["log", "-n", "10", "--oneline"]);
    if let Some(d) = dir {
        cmd2.current_dir(d);
    }
    if let Ok(output) = cmd2.output() {
        let text = String::from_utf8_lossy(&output.stdout);
        return text
            .lines()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }
    vec![]
}

/// Canonical branch name builder: <kind>/<id>-<slug>
pub fn canonical_branch_name(issue_num: u64, title: &str) -> String {
    let trimmed = title.trim();
    let (kind, rest) = if let Some((raw_prefix, raw_rest)) = trimmed.split_once(':') {
        let clean_kind = raw_prefix
            .split('(')
            .next()
            .unwrap_or(raw_prefix)
            .trim()
            .to_ascii_lowercase();
        if [
            "feat", "fix", "docs", "refactor", "test", "chore", "style", "perf", "build", "ci",
        ]
        .contains(&clean_kind.as_str())
        {
            (clean_kind, raw_rest.trim())
        } else {
            ("feat".to_string(), trimmed)
        }
    } else {
        ("feat".to_string(), trimmed)
    };

    let slug = transliterate_slug(rest);
    if slug.is_empty() {
        format!("{}/{}", kind, issue_num)
    } else {
        format!("{}/{}-{}", kind, issue_num, slug)
    }
}

pub fn transliterate_slug(text: &str) -> String {
    let mut slug = String::new();
    let mut prev_hyphen = false;
    for c in text.chars() {
        let mapped = match c {
            'a'..='z' | '0'..='9' => {
                slug.push(c);
                prev_hyphen = false;
                continue;
            }
            'A'..='Z' => {
                slug.push(c.to_ascii_lowercase());
                prev_hyphen = false;
                continue;
            }
            'á' | 'à' | 'ã' | 'â' | 'ä' | 'Á' | 'À' | 'Ã' | 'Â' | 'Ä' => "a",
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => "e",
            'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => "i",
            'ó' | 'ò' | 'õ' | 'ô' | 'ö' | 'Ó' | 'Ò' | 'Õ' | 'Ô' | 'Ö' => "o",
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => "u",
            'ç' | 'Ç' => "c",
            'ñ' | 'Ñ' => "n",
            _ => {
                if !prev_hyphen && !slug.is_empty() {
                    slug.push('-');
                    prev_hyphen = true;
                }
                continue;
            }
        };
        slug.push_str(mapped);
        prev_hyphen = false;
        if slug.len() >= 45 {
            break;
        }
    }
    slug.trim_matches('-').to_string()
}

// ============================================================================
// Contrato do start para o Dia Zero (ticket #209 — spec-209)
// ============================================================================

/// O ticket precisa estar aberto para abrir um ciclo.
pub fn validate_ticket_open(state: &str) -> Result<(), String> {
    if state == "open" {
        Ok(())
    } else {
        Err(format!(
            "ERR_START_TICKET_CLOSED: o ticket existe na forja, mas não está aberto (state='{state}'). \
             Reabra o ticket ou informe outro número para iniciar o ciclo. \
             Contrato: docs/spec-209-contrato-start-dia-zero.md"
        ))
    }
}

/// A mensagem de 404 da forja é a que classifica "ticket inexistente".
/// Dois formatos: a mensagem canônica ("Issue #N not found on ...") e a
/// mensagem real do transporte ureq 3 ("http status: 404"), que o `call()`
/// produz ao errar para status não-2xx (ticket #216). 5xx e falhas de rede
/// não casam nenhum dos dois e seguem como forja inalcançável.
pub fn is_not_found_error(msg: &str) -> bool {
    let lower = msg.to_ascii_lowercase();
    lower.contains("not found") || lower.contains("http status: 404")
}

/// Classifica a consulta do ticket na forja para o `cccp start`:
/// título (aberto), inexistente, fechado ou forja inacessível — cada causa
/// com seu código, para o chamador (gossnab new) decidir sem adivinhar.
pub fn classify_ticket_lookup(
    result: Result<crate::forges::ForgeIssue, String>,
) -> Result<String, String> {
    match result {
        Ok(issue) => {
            validate_ticket_open(&issue.state)?;
            Ok(issue.title)
        }
        Err(e) if is_not_found_error(&e) => Err(format!(
            "ERR_START_TICKET_NOT_FOUND: {e}. \
             Crie o ticket na forja antes de iniciar o ciclo (no Dia Zero, o ticket de inauguração precede o start). \
             Contrato: docs/spec-209-contrato-start-dia-zero.md"
        )),
        Err(e) => Err(format!(
            "ERR_START_FORGE_UNREACHABLE: {e}. \
             Sem resposta da forja e sem cache local, o start não grava estado parcial. \
             Contrato: docs/spec-209-contrato-start-dia-zero.md"
        )),
    }
}

/// Dispatches `cccp start <id> [--base <b>]`
pub fn handle_start(args: &StartArgs, dir: Option<&Path>, theme: &Theme) -> ExitCode {
    // 0. Contrato do Dia Zero (spec-209): --forge e --repo são um par.
    if args.forge.is_some() != args.repo.is_some() {
        eprintln!(
            "{}: ERR_START_PARAMS: --forge e --repo devem ser informados juntos (contrato do Dia Zero, docs/spec-209-contrato-start-dia-zero.md)",
            theme.red_bold("Erro GOST (Fase 2)")
        );
        return ExitCode::FAILURE;
    }

    // 1. Verifica se working tree está limpa
    let mut cmd_status = Command::new("git");
    cmd_status.args(["status", "--porcelain"]);
    if let Some(d) = dir {
        cmd_status.current_dir(d);
    }
    if let Ok(output) = cmd_status.output() {
        if !output.stdout.is_empty() {
            eprintln!(
                "{}: Working tree possui arquivos não comitados. Limpe ou dê stash antes de iniciar um novo ticket.",
                theme.red_bold("Erro GOST (Fase 2)")
            );
            return ExitCode::FAILURE;
        }
    }

    // 2. Busca informações do ticket no .antigravity/tickets.md ou na forja remota
    let root = dir.unwrap_or(Path::new("."));
    let tickets_path = root.join(".antigravity/tickets.md");
    let mut resolved_title: Option<String> = None;

    if tickets_path.is_file() {
        if let Ok(content) = fs::read_to_string(&tickets_path) {
            let marker = format!("## [#{}]", args.id);
            for line in content.lines() {
                if let Some(pos) = line.find(&marker) {
                    let after = line[pos + marker.len()..].trim();
                    if !after.is_empty() {
                        resolved_title = Some(after.to_string());
                        break;
                    }
                }
            }
        }
    }

    // 2b. Coordenadas da forja (spec-209): --forge/--repo explícitos têm
    // precedência; sem eles, detecta pelo remote origin.
    let forge_info: Option<crate::forges::RepoForgeInfo> = match (&args.forge, &args.repo) {
        (Some(host), Some(repo)) => {
            let parts: Vec<&str> = repo.split('/').filter(|s| !s.is_empty()).collect();
            if parts.len() != 2 {
                eprintln!(
                    "{}: ERR_START_PARAMS: --repo deve ser '<dono>/<nome>' (recebido: '{repo}'). Contrato: docs/spec-209-contrato-start-dia-zero.md",
                    theme.red_bold("Erro GOST (Fase 2)")
                );
                return ExitCode::FAILURE;
            }
            match crate::forges::forge_info_from_parts(host, parts[0], parts[1]) {
                Some(info) => Some(info),
                None => {
                    eprintln!(
                        "{}: ERR_START_PARAMS: não foi possível montar as coordenadas da forja a partir de --forge '{host}' e --repo '{repo}'.",
                        theme.red_bold("Erro GOST (Fase 2)")
                    );
                    return ExitCode::FAILURE;
                }
            }
        }
        _ => crate::git::GitRepo::open(dir)
            .ok()
            .and_then(|r| crate::forges::detect_forge_from_repo(&r).ok()),
    };

    // 2c. A resposta da forja governa quando ela responde: ticket fechado ou
    // inexistente é erro duro e distinto, mesmo com cache local presente.
    // Forja inacessível cai para o cache (uso interativo offline).
    let mut unreachable_note: Option<String> = None;
    let mut remote_title: Option<String> = None;
    if let Some(info) = &forge_info {
        let client = crate::forges::ForgeClient::new();
        match classify_ticket_lookup(client.fetch_single_issue(info, args.id)) {
            Ok(t) => remote_title = Some(t),
            Err(e)
                if e.starts_with("ERR_START_TICKET_NOT_FOUND")
                    || e.starts_with("ERR_START_TICKET_CLOSED") =>
            {
                eprintln!("{}: {}", theme.red_bold("Erro GOST (Fase 2)"), e);
                return ExitCode::FAILURE;
            }
            Err(e) => {
                eprintln!(
                    "{} Consulta remota à forja falhou para o Ticket #{}: {}",
                    theme.yellow("!"),
                    args.id,
                    e
                );
                unreachable_note = Some(e);
            }
        }
    }

    let ticket_title = match remote_title.or(resolved_title) {
        Some(t) => t,
        None => {
            let msg = unreachable_note.unwrap_or_else(|| {
                format!(
                    "ERR_START_FORGE_UNREACHABLE: nenhuma forja identificada (sem remote 'origin' e sem --forge/--repo) e o Ticket #{} não está no cache local .antigravity/tickets.md. Contrato: docs/spec-209-contrato-start-dia-zero.md",
                    args.id
                )
            });
            eprintln!("{}: {}", theme.red_bold("Erro GOST (Fase 2)"), msg);
            return ExitCode::FAILURE;
        }
    };

    let branch_name = canonical_branch_name(args.id, &ticket_title);
    let base_branch = args.base.as_deref().unwrap_or("main");

    println!(
        "{} [GOSPLAN DD-TDD] Ativando ciclo de trabalho para Ticket #{}",
        theme.gold_bold("★"),
        args.id
    );

    // 3. Verifica se a branch já existe localmente
    let mut cmd_branch_check = Command::new("git");
    cmd_branch_check.args(["rev-parse", "--verify", &branch_name]);
    if let Some(d) = dir {
        cmd_branch_check.current_dir(d);
    }
    let branch_exists = cmd_branch_check
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    // Idempotência (spec-209): se a branch do ticket já é a ativa, o ciclo já
    // está aberto — sucesso sem tocar em nada.
    let already_active = get_current_branch(dir)
        .map(|b| b == branch_name)
        .unwrap_or(false);

    // Repo vazio (Dia Zero): HEAD não nascida — não há commit base; a branch
    // nasce apenas como referência simbólica do HEAD.
    let head_unborn = {
        let mut cmd = Command::new("git");
        cmd.args(["rev-parse", "--verify", "HEAD"]);
        if let Some(d) = dir {
            cmd.current_dir(d);
        }
        !cmd.output().map(|o| o.status.success()).unwrap_or(false)
    };

    if already_active {
        println!(
            "  Ciclo já ativo nesta branch: {}",
            theme.cyan(&branch_name)
        );
        println!(
            "✓ {} Branch ativa configurada com sucesso!",
            theme.green("Fase 2 (Branch):")
        );
        println!(
            "  {} {}",
            theme.gold_bold("Próximo Passo Obrigatório:"),
            theme.cyan("Fase 3 (Doc/Spec): elabore a documentação em docs/ e README.md")
        );
        return ExitCode::SUCCESS;
    }

    let checkout_res = if branch_exists {
        println!("  Branch existente detectada: {}", theme.cyan(&branch_name));
        let mut cmd = Command::new("git");
        cmd.args(["checkout", &branch_name]);
        if let Some(d) = dir {
            cmd.current_dir(d);
        }
        cmd.status()
    } else if head_unborn {
        println!(
            "  Criando branch em repo vazio (HEAD não nascida): {}",
            theme.green(&branch_name)
        );
        let mut cmd = Command::new("git");
        cmd.args(["checkout", "-b", &branch_name]);
        if let Some(d) = dir {
            cmd.current_dir(d);
        }
        cmd.status()
    } else {
        println!(
            "  Criando nova branch de trabalho: {} (base: {})",
            theme.green(&branch_name),
            theme.dim(base_branch)
        );
        let mut cmd = Command::new("git");
        cmd.args(["checkout", "-b", &branch_name, base_branch]);
        if let Some(d) = dir {
            cmd.current_dir(d);
        }
        cmd.status()
    };

    match checkout_res {
        Ok(s) if s.success() => {
            println!(
                "✓ {} Branch ativa configurada com sucesso!",
                theme.green("Fase 2 (Branch):")
            );
            println!(
                "  {} {}",
                theme.gold_bold("Próximo Passo Obrigatório:"),
                theme.cyan("Fase 3 (Doc/Spec): elabore a documentação em docs/ e README.md")
            );
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!(
                "{}: Falha ao realizar checkout para branch '{}'",
                theme.red_bold("Erro"),
                branch_name
            );
            ExitCode::FAILURE
        }
    }
}

// ============================================================================
// Fase 7 obrigatória (ticket #208 — GOST §5.3/§7.2 via gost#52)
// ============================================================================

/// Arquivo de código de domínio: produção sob `src/` ou `lib/`, excluídos os
/// arquivos de teste (mesma heurística de caminhos da prova de vermelho).
pub fn is_domain_file(path: &str) -> bool {
    let p = path.replace('\\', "/");
    (p.starts_with("src/") || p.starts_with("lib/")) && !is_test_file_path(&p)
}

/// A fase 7 (mutação) é obrigatória quando o ticket é `fix` ou o diff da
/// branch toca código de domínio.
pub fn phase7_required(kind: &str, diff_files: &[&str]) -> bool {
    kind == "fix" || diff_files.iter().any(|f| is_domain_file(f))
}

/// Portão do fechamento (ph9): exige a fase 7 cumprida quando
/// [`phase7_required`]. Cumprida = histórico da branch contém commit `- ph7)`.
pub fn validate_phase7_before_close(
    kind: &str,
    diff_files: &[&str],
    log_messages: &[String],
) -> Result<(), String> {
    if !phase7_required(kind, diff_files) {
        return Ok(());
    }
    if log_messages.iter().any(|m| m.contains("- ph7)")) {
        return Ok(());
    }
    let motivo = if kind == "fix" {
        "o ticket é do tipo 'fix'".to_string()
    } else {
        let arquivos: Vec<&str> = diff_files
            .iter()
            .copied()
            .filter(|f| is_domain_file(f))
            .collect();
        format!("o diff toca código de domínio ({})", arquivos.join(", "))
    };
    Err(format!(
        "ERR_PHASE7_REQUIRED: a fase 7 (mutação) é obrigatória antes do fechamento porque {motivo} \
         (GOST §5.3/§7.2), mas nenhum commit '- ph7)' foi encontrado no histórico da branch. \
         Execute a fase 7 (testes de mutação do diff) e tente fechar novamente. \
         Spec: docs/spec-208-fase-7-obrigatoria-fix-dominio.md"
    ))
}

/// Arquivos do diff da branch contra a base, somados aos arquivos staged
/// (o commit de fechamento pode carregar arquivos de domínio).
fn branch_diff_files(dir: Option<&Path>) -> Vec<String> {
    let mut files: Vec<String> = Vec::new();
    for args in [
        vec!["diff", "--name-only", "main...HEAD"],
        vec!["diff", "--cached", "--name-only"],
    ] {
        let mut cmd = Command::new("git");
        cmd.args(&args).env("GIT_CONFIG_NOSYSTEM", "1");
        if let Some(d) = dir {
            cmd.current_dir(d);
        }
        if let Ok(out) = cmd.output() {
            if out.status.success() {
                for line in String::from_utf8_lossy(&out.stdout).lines() {
                    let f = line.trim().to_string();
                    if !f.is_empty() && !files.contains(&f) {
                        files.push(f);
                    }
                }
            }
        }
    }
    files
}

/// Dispatches `cccp commit [summary]` in DD-TDD automated flow
pub fn handle_commit(cz: &CommitArgs, dir: Option<&Path>, theme: &Theme) -> Option<ExitCode> {
    let summary = cz.summary.as_ref().or(cz.message.as_ref())?;
    let branch = match get_current_branch(dir) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{}: {}", theme.red_bold("Erro de Git"), e);
            return Some(ExitCode::FAILURE);
        }
    };

    let is_chore = is_chore_commit(cz);

    let (ticket_id, kind, _) = match infer_ticket_from_branch(&branch) {
        Some(t) => t,
        None => {
            if is_chore || cz.force {
                let formatted_msg =
                    if summary.starts_with("chore:") || summary.starts_with("chore(") {
                        summary.to_string()
                    } else if is_chore {
                        if let Some(scope) = &cz.scope {
                            format!("chore({}): {}", scope, summary)
                        } else {
                            format!("chore: {}", summary)
                        }
                    } else {
                        format_phase_commit(
                            cz.commit_type.as_deref().unwrap_or("chore"),
                            cz.scope.as_deref(),
                            summary,
                            0,
                            DdtddPhase::Ph5,
                        )
                    };

                println!(
                    "  Mensagem Canônica (Isento) : {}",
                    theme.yellow(&formatted_msg)
                );

                let commit_opts = CommitOptions {
                    all: cz.all,
                    sign: cz.sign,
                    no_sign: cz.no_sign,
                    dry_run: cz.dry_run,
                    force: cz.force,
                    dir: dir.map(|p| p.to_path_buf()),
                };
                return match execute_commit(&formatted_msg, &commit_opts, theme) {
                    Ok(0) => Some(ExitCode::SUCCESS),
                    Ok(c) => Some(ExitCode::from(c as u8)),
                    Err(e) => {
                        eprintln!("{}: {}", theme.red_bold("Erro"), e);
                        Some(ExitCode::FAILURE)
                    }
                };
            }
            if branch == "main" && cz.phase.is_none() {
                eprintln!(
                    "{}: Commits diretos na branch 'main' são estritamente proibidos pela norma GOST 2.0 (Regra GOST-04-B).",
                    theme.red_bold("Bloqueio de Governança GOST")
                );
                eprintln!(
                    "  Execute '{}' para abrir a branch de trabalho da issue.",
                    theme.cyan("cccp start <id>")
                );
                return Some(ExitCode::FAILURE);
            }
            return None;
        }
    };

    let log_messages = get_branch_recent_commit_messages(dir, "main");
    let msg_slices: Vec<&str> = log_messages.iter().map(|s| s.as_str()).collect();

    let phase = if let Some(ref p_str) = cz.phase {
        match parse_phase_arg(p_str) {
            Ok(p) => p,
            Err(err) => {
                eprintln!("{}: {}", theme.red_bold("Erro GOST"), err);
                return Some(ExitCode::FAILURE);
            }
        }
    } else {
        infer_next_phase_for_kind(&kind, &msg_slices)
    };

    println!(
        "{} [GOSPLAN DD-TDD] Dedução Automática de Ciclo:",
        theme.gold_bold("★")
    );
    println!(
        "  Ticket Identificado: #{}",
        theme.cyan(&ticket_id.to_string())
    );
    println!(
        "  Fase Reconhecida   : {} ({})",
        theme.green(&phase.to_string()),
        phase.description()
    );

    // Validação de Phase Guards no stage (desativada quando force = true ou chore)
    let mut staged_files: Vec<String> = Vec::new();
    if !cz.force && !is_chore {
        staged_files = match get_staged_files(dir) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("{}: {}", theme.red_bold("Erro"), e);
                return Some(ExitCode::FAILURE);
            }
        };
        let file_slices: Vec<&str> = staged_files.iter().map(|s| s.as_str()).collect();
        if let Err(guard_err) = validate_phase_guards(phase, &file_slices) {
            eprintln!("{}: {}", theme.red_bold("Trava de Fase Violada"), guard_err);
            return Some(ExitCode::FAILURE);
        }
    }

    // Portões da Prova de Vermelho (cccp#207): fase 4 executa a prova contra a
    // árvore anterior e registra o trailer; fase 5 confere o trailer e exige
    // os mesmos testes verdes na árvore atual.
    let mut red_proof_trailer: Option<String> = None;
    if !cz.force && !is_chore && !cz.dry_run {
        if phase == DdtddPhase::Ph4 {
            let diff_text = match get_staged_diff_text(dir) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("{}: {}", theme.red_bold("Erro"), e);
                    return Some(ExitCode::FAILURE);
                }
            };
            let names = extract_test_names_from_diff(&diff_text);
            if names.is_empty() {
                eprintln!(
                    "{}: ERR_RED_PROOF_NO_TESTS: nenhum teste novo ou alterado foi identificado no stage. A fase 4 exige teste comprovadamente falho (docs/spec-207-prova-de-vermelho-fase-4.md).",
                    theme.red_bold("Prova de Vermelho Barrada")
                );
                return Some(ExitCode::FAILURE);
            }
            println!(
                "  Executando Prova de Vermelho contra a árvore anterior ({} teste(s))...",
                names.len()
            );
            match execute_red_proof(dir, &names, &staged_files, theme) {
                Ok(record) => {
                    println!(
                        "  {} Prova registrada: {} de {} teste(s) vermelhos na árvore anterior.",
                        theme.green("✓"),
                        record.failed.len(),
                        record.total
                    );
                    red_proof_trailer = Some(format_red_proof_trailer(&record));
                }
                Err(e) => {
                    eprintln!("{}: {}", theme.red_bold("Prova de Vermelho Barrada"), e);
                    return Some(ExitCode::FAILURE);
                }
            }
        } else if phase == DdtddPhase::Ph5 {
            println!("  Conferindo Prova de Vermelho da fase 4...");
            match verify_phase5_green_gate(dir) {
                Ok(record) => {
                    println!(
                        "  {} Prova conferida: os {} teste(s) vermelhos da fase 4 estão verdes.",
                        theme.green("✓"),
                        record.failed.len()
                    );
                }
                Err(e) => {
                    eprintln!("{}: {}", theme.red_bold("Prova de Vermelho Barrada"), e);
                    return Some(ExitCode::FAILURE);
                }
            }
        }
    }

    let final_kind = cz.commit_type.as_deref().unwrap_or(&kind);
    let is_chore_branch = final_kind == "chore" || final_kind == "ci" || final_kind == "build";
    let mut formatted_msg = if is_chore_branch && cz.phase.is_none() {
        let scope_part = match cz.scope.as_deref() {
            Some(s) if !s.trim().is_empty() => format!("({})", s.trim()),
            _ => String::new(),
        };
        format!("{final_kind}{scope_part}: {summary} (ref #{ticket_id})")
    } else {
        format_phase_commit(final_kind, cz.scope.as_deref(), summary, ticket_id, phase)
    };
    if let Some(trailer) = &red_proof_trailer {
        formatted_msg = format!("{}\n\n{}", formatted_msg, trailer);
    }

    println!("  Mensagem Canônica  : {}", theme.yellow(&formatted_msg));

    let commit_opts = CommitOptions {
        all: cz.all,
        sign: cz.sign,
        no_sign: cz.no_sign,
        dry_run: cz.dry_run,
        force: cz.force,
        dir: dir.map(|p| p.to_path_buf()),
    };

    match execute_commit(&formatted_msg, &commit_opts, theme) {
        Ok(0) => {
            let next = match phase {
                DdtddPhase::Ph3 => {
                    "Fase 4 (Red Test) — adicione testes falhos antes da implementação"
                }
                DdtddPhase::Ph4 => "Fase 5 (Green Implement) — faça os testes passarem",
                DdtddPhase::Ph5 => "Fase 6 (Refactor) ou Fase 7 (Mutation Test)",
                DdtddPhase::Ph6 => "Fase 7 (Mutation Test) com 'cccp mutate'",
                DdtddPhase::Ph7 => "Fase 8 (Quality Gate) com 'cccp hygiene'",
                DdtddPhase::Ph8 => "Fase 9 (Close) com 'cccp close \"<resumo>\"'",
                DdtddPhase::Ph9 => {
                    "Integração via pull request na forja (merge exclusivo da forja)"
                }
            };
            println!("✓ Commit registrado com sucesso!");
            println!("  Próxima fase sugerida: {}", theme.cyan(next));
            Some(ExitCode::SUCCESS)
        }
        Ok(code) => Some(ExitCode::from(code as u8)),
        Err(err) => {
            eprintln!("{}: {}", theme.red_bold("Erro"), err);
            Some(ExitCode::FAILURE)
        }
    }
}

/// Dispatches `cccp close <summary> [--body <b>]`
pub fn handle_close(args: &CloseArgs, dir: Option<&Path>, theme: &Theme) -> ExitCode {
    let branch = match get_current_branch(dir) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{}: {}", theme.red_bold("Erro de Git"), e);
            return ExitCode::FAILURE;
        }
    };

    let (ticket_id, kind, _) = match infer_ticket_from_branch(&branch) {
        Some(t) => t,
        None => {
            eprintln!(
                "{}: O comando 'cccp close' deve ser executado a partir de uma branch de trabalho vinculada a ticket (<tipo>/<id>-<slug>). Branch ativa: '{}'",
                theme.red_bold("Erro de Governança"),
                branch
            );
            return ExitCode::FAILURE;
        }
    };

    // Portão da fase 7 (ticket #208): fix ou diff em domínio exigem a mutação
    // cumprida antes do fechamento.
    {
        let diff_files = branch_diff_files(dir);
        let diff_refs: Vec<&str> = diff_files.iter().map(|s| s.as_str()).collect();
        let messages = get_branch_recent_commit_messages(dir, "main");
        if let Err(e) = validate_phase7_before_close(&kind, &diff_refs, &messages) {
            eprintln!("{}: {}", theme.red_bold("Fase 7 Barrada"), e);
            return ExitCode::FAILURE;
        }
    }

    let body = if let Some(ref b) = args.body {
        b.clone()
    } else {
        // Template padrão para edição
        let template = format!(
            "[Summary]:\nConclusão do atendimento do Ticket #{ticket_id}.\n\n[Solution]:\nImplementadas as alterações e validações requeridas conforme especificação.\n\n[Validation]:\nExecutados testes unitários, análise estática (-D warnings) e testes de regressão com sucesso.\n"
        );
        template
    };

    if let Err(val_err) = validate_resolution_report(&body) {
        eprintln!(
            "{}: {}\n\nO Laudo Textual da Fase 9 exige comprimento >= 80 caracteres e os cabeçalhos:\n  • [Summary]: (ou [Resumo]:)\n  • [Solution]: (ou [Solução]:)\n  • [Validation]: (ou [Validação]:)",
            theme.red_bold("Laudo Inválido"),
            val_err
        );
        return ExitCode::FAILURE;
    }

    let closing_subject = format_close_commit(&kind, None, &args.summary, ticket_id);
    let full_message = format!("{}\n\n{}", closing_subject, body.trim());

    println!(
        "{} [GOSPLAN DD-TDD] Finalizando ciclo e gerando Laudo de Fechamento (Fase 9):",
        theme.gold_bold("★")
    );
    println!("  Ticket : #{}", theme.cyan(&ticket_id.to_string()));
    println!("  Header : {}", theme.yellow(&closing_subject));

    let commit_opts = CommitOptions {
        all: false,
        sign: false,
        no_sign: false,
        dry_run: false,
        force: false,
        dir: dir.map(|p| p.to_path_buf()),
    };

    match execute_commit(&full_message, &commit_opts, theme) {
        Ok(0) => {
            println!("✓ Ticket #{} concluído com sucesso na branch!", ticket_id);
            println!(
                "  Faça o push da branch '{}' e integre pelo pull request na forja — merge é ato exclusivo da forja (cccp#212).",
                theme.cyan(&branch)
            );
            ExitCode::SUCCESS
        }
        Ok(code) => ExitCode::from(code as u8),
        Err(err) => {
            eprintln!("{}: {}", theme.red_bold("Erro"), err);
            ExitCode::FAILURE
        }
    }
}
