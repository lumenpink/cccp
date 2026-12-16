//! Git Forge API client and remote URL detector (Codeberg, Forgejo, GitHub, GitLab).
//! Pure Rust standalone HTTPS via `ureq` + `rustls` + `webpki-roots`.

use crate::cultural::Theme;
use crate::git::GitRepo;
use serde::{Deserialize, Serialize};
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ForgeSoftware {
    Forgejo,
    GitHub,
    GitLab,
}

impl std::fmt::Display for ForgeSoftware {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Forgejo => write!(f, "Forgejo"),
            Self::GitHub => write!(f, "GitHub"),
            Self::GitLab => write!(f, "GitLab"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ForgeType {
    Codeberg,
    Tildegit,
    Forgejo,
    GitHub,
    GitLab,
}

impl ForgeType {
    pub fn software(&self) -> ForgeSoftware {
        match self {
            Self::Codeberg | Self::Tildegit | Self::Forgejo => ForgeSoftware::Forgejo,
            Self::GitHub => ForgeSoftware::GitHub,
            Self::GitLab => ForgeSoftware::GitLab,
        }
    }

    pub fn default_host(&self) -> &'static str {
        match self {
            Self::Codeberg => "codeberg.org",
            Self::Tildegit => "tildegit.org",
            Self::Forgejo => "git.2lp.in",
            Self::GitHub => "github.com",
            Self::GitLab => "gitlab.com",
        }
    }
}

impl std::fmt::Display for ForgeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Codeberg => write!(f, "Codeberg"),
            Self::Tildegit => write!(f, "TildeGit"),
            Self::Forgejo => write!(f, "Forgejo"),
            Self::GitHub => write!(f, "GitHub"),
            Self::GitLab => write!(f, "GitLab"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoForgeInfo {
    pub provider: ForgeType,
    pub software: ForgeSoftware,
    pub host: String,
    pub owner: String,
    pub repo: String,
}

impl RepoForgeInfo {
    pub fn new(provider: ForgeType, host: String, owner: String, repo: String) -> Self {
        let software = provider.software();
        Self {
            provider,
            software,
            host,
            owner,
            repo,
        }
    }

    pub fn forge_name(&self) -> &str {
        match self.provider {
            ForgeType::Codeberg => "codeberg",
            ForgeType::Tildegit => "tildegit",
            ForgeType::GitHub => "github",
            ForgeType::GitLab => "gitlab",
            ForgeType::Forgejo => {
                let clean = self.host.split(':').next().unwrap_or(&self.host).trim();
                let without_git = if clean.starts_with("git.") && clean.len() > 4 {
                    &clean[4..]
                } else {
                    clean
                };
                if let Some(pos) = without_git.find('.') {
                    if pos > 0 {
                        &without_git[..pos]
                    } else {
                        "forgejo"
                    }
                } else if !clean.is_empty() {
                    clean
                } else {
                    "forgejo"
                }
            }
        }
    }

    pub fn software_name(&self) -> &str {
        match self.software {
            ForgeSoftware::Forgejo => "forgejo",
            ForgeSoftware::GitHub => "github",
            ForgeSoftware::GitLab => "gitlab",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ForgeComment {
    pub id: u64,
    pub author: String,
    pub body: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForgeIssue {
    pub number: u64,
    pub title: String,
    pub state: String,
    pub author: String,
    pub labels: Vec<String>,
    pub body: String,
    pub html_url: String,
    pub created_at: String,
    #[serde(default)]
    pub comments: Vec<ForgeComment>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForgePullRequest {
    pub number: u64,
    pub title: String,
    pub state: String,
    pub author: String,
    pub source_branch: String,
    pub target_branch: String,
    pub html_url: String,
}

/// Parses git remote URL into provider, host, owner, and repo
pub fn parse_remote_url(url: &str) -> Option<RepoForgeInfo> {
    let clean = url.trim();
    if clean.is_empty() {
        return None;
    }

    let clean_lower = clean.to_ascii_lowercase();
    let (host, path) = if clean_lower.starts_with("git@") {
        let stripped = &clean[4..];
        // SCP syntax: git@host:owner/repo.git or git@host/owner/repo.git
        if let Some((h, p)) = stripped.split_once(':') {
            (h, p)
        } else if let Some((h, p)) = stripped.split_once('/') {
            (h, p)
        } else {
            return None;
        }
    } else if clean_lower.starts_with("ssh://") {
        let stripped = &clean[6..];
        let without_user = if let Some((_, rest)) = stripped.split_once('@') {
            rest
        } else {
            stripped
        };
        let (h_port, p) = without_user.split_once('/')?;
        let host = if let Some((h, _)) = h_port.split_once(':') {
            h
        } else {
            h_port
        };
        (host, p)
    } else {
        let stripped = if clean_lower.starts_with("https://") {
            &clean[8..]
        } else if clean_lower.starts_with("http://") {
            &clean[7..]
        } else {
            return None;
        };
        let without_user = if let Some((_, rest)) = stripped.split_once('@') {
            rest
        } else {
            stripped
        };
        without_user.split_once('/')?
    };

    let clean_path = path.trim_start_matches('/').trim_end_matches(".git");
    let parts: Vec<&str> = clean_path.split('/').filter(|s| !s.is_empty()).collect();
    if parts.len() < 2 {
        return None;
    }

    let owner = parts[0].to_string();
    let repo = parts[1..].join("/");

    let host_lower = host.to_ascii_lowercase();
    let provider = if host_lower.contains("codeberg.org") {
        ForgeType::Codeberg
    } else if host_lower.contains("tildegit.org") {
        ForgeType::Tildegit
    } else if host_lower.contains("github.com") {
        ForgeType::GitHub
    } else if host_lower.contains("gitlab") || host_lower.contains("framagit") {
        ForgeType::GitLab
    } else {
        ForgeType::Forgejo
    };

    Some(RepoForgeInfo::new(provider, host.to_string(), owner, repo))
}

/// Builds forge coordinates from explicit parts (Dia Zero contract,
/// cccp#209): host + owner + repo, without a git remote. The provider is
/// classified by the same host heuristics as remote URL parsing.
/// Returns `None` when any part is empty.
pub fn forge_info_from_parts(host: &str, owner: &str, repo: &str) -> Option<RepoForgeInfo> {
    if host.trim().is_empty() || owner.trim().is_empty() || repo.trim().is_empty() {
        return None;
    }
    parse_remote_url(&format!("https://{}/{}/{}", host, owner, repo))
}

/// Detects the remote forge and coordinates from the git repository
pub fn detect_forge_from_repo(repo: &GitRepo) -> Result<RepoForgeInfo, String> {
    let output = Command::new("git")
        .args(["remote", "get-url", "origin"])
        .current_dir(&repo.root_dir)
        .output()
        .map_err(|e| format!("Failed to run 'git remote get-url origin': {}", e))?;

    if !output.status.success() {
        return Err("No 'origin' remote found in repository".to_string());
    }

    let url = String::from_utf8_lossy(&output.stdout).trim().to_string();
    parse_remote_url(&url).ok_or_else(|| format!("Could not parse remote URL '{}'", url))
}

/// Helper: Convert a forge host to its canonical domain-based environment variable name.
/// E.g. "codeberg.org" -> "CODEBERG_ORG_TOKEN", "tildegit.org" -> "TILDEGIT_ORG_TOKEN", "github.com" -> "GITHUB_COM_TOKEN"
pub fn host_to_token_env_var(host: &str) -> String {
    let clean = host.trim().replace(['.', '-'], "_").to_ascii_uppercase();
    format!("{}_TOKEN", clean)
}

/// Resolves the authentication token for a specific forge host and provider
pub fn resolve_token_for_host(
    host: &str,
    provider: ForgeType,
    config: Option<&crate::config::Config>,
) -> Option<String> {
    let domain_var = host_to_token_env_var(host);

    // 1. Domain-based environment variable (e.g. CODEBERG_ORG_TOKEN, GITHUB_COM_TOKEN)
    if let Ok(tok) = std::env::var(&domain_var) {
        let trimmed = tok.trim().to_string();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }

    // 2. Domain-based token from loaded Config extra (.cccprc, ~/.env, .env)
    let fallback_cfg;
    let cfg = match config {
        Some(c) => c,
        None => {
            fallback_cfg = crate::config::Config::load_hierarchical(None);
            &fallback_cfg
        }
    };

    let domain_key = domain_var.to_ascii_lowercase();
    if let Some(tok) = cfg.extra.get(&domain_key) {
        if !tok.trim().is_empty() {
            return Some(tok.trim().to_string());
        }
    }

    // 3. Generic provider environment variables
    let provider_vars: &[&str] = match provider {
        ForgeType::Codeberg => &[
            "CODEBERG_TOKEN",
            "FORGEJO_TOKEN",
            "GITEA_TOKEN",
            "TEA_TOKEN",
        ],
        ForgeType::Tildegit => &[
            "TILDEGIT_TOKEN",
            "FORGEJO_TOKEN",
            "GITEA_TOKEN",
            "TEA_TOKEN",
        ],
        ForgeType::Forgejo => &[
            "GIT_2LP_IN_TOKEN",
            "FORGEJO_TOKEN",
            "GITEA_TOKEN",
            "TEA_TOKEN",
            "CODEBERG_TOKEN",
        ],
        ForgeType::GitHub => &["GITHUB_TOKEN", "GH_TOKEN"],
        ForgeType::GitLab => &["GITLAB_TOKEN", "GL_TOKEN"],
    };

    for var_name in provider_vars {
        if let Ok(tok) = std::env::var(var_name) {
            let trimmed = tok.trim().to_string();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }

    // 4. Generic provider token from loaded Config extra (.cccprc, ~/.env, .env)
    for var_name in provider_vars {
        let k = var_name.to_ascii_lowercase();
        if let Some(tok) = cfg.extra.get(&k) {
            if !tok.trim().is_empty() {
                return Some(tok.trim().to_string());
            }
        }
    }

    // 5. Check tea CLI configuration (~/.config/tea/config.yml) for Forgejo / Codeberg / Tildegit
    if matches!(
        provider,
        ForgeType::Forgejo | ForgeType::Codeberg | ForgeType::Tildegit
    ) {
        if let Some(tok) = load_token_from_tea_config(host) {
            return Some(tok);
        }
    }

    None
}

/// Parse authentication token for a target forge host or name from tea config YAML
pub fn parse_tea_token_from_yaml(yaml: &str, target_host_or_name: &str) -> Option<String> {
    let target = target_host_or_name.trim().to_ascii_lowercase();
    let mut current_name = String::new();
    let mut current_url = String::new();
    let mut current_token = String::new();
    let mut current_ssh_host = String::new();

    let check_match = |name: &str, url: &str, ssh: &str| -> bool {
        if name.eq_ignore_ascii_case(&target) || ssh.eq_ignore_ascii_case(&target) {
            return true;
        }
        let clean_url = url
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_end_matches('/');
        clean_url.eq_ignore_ascii_case(&target)
    };

    for line in yaml.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("- name:") || trimmed.starts_with("name:") {
            if check_match(&current_name, &current_url, &current_ssh_host)
                && !current_token.is_empty()
            {
                return Some(current_token);
            }
            if let Some(pos) = trimmed.find(':') {
                current_name = trimmed[pos + 1..]
                    .trim()
                    .trim_matches('\'')
                    .trim_matches('"')
                    .to_string();
            }
            current_url.clear();
            current_token.clear();
            current_ssh_host.clear();
        } else if trimmed.starts_with("url:") {
            if let Some(pos) = trimmed.find(':') {
                current_url = trimmed[pos + 1..]
                    .trim()
                    .trim_matches('\'')
                    .trim_matches('"')
                    .to_string();
            }
        } else if trimmed.starts_with("token:") {
            if let Some(pos) = trimmed.find(':') {
                current_token = trimmed[pos + 1..]
                    .trim()
                    .trim_matches('\'')
                    .trim_matches('"')
                    .to_string();
            }
        } else if trimmed.starts_with("ssh_host:") {
            if let Some(pos) = trimmed.find(':') {
                current_ssh_host = trimmed[pos + 1..]
                    .trim()
                    .trim_matches('\'')
                    .trim_matches('"')
                    .to_string();
            }
        }
    }

    if check_match(&current_name, &current_url, &current_ssh_host) && !current_token.is_empty() {
        return Some(current_token);
    }

    None
}

/// Attempt to read token from tea CLI configuration file (~/.config/tea/config.yml)
pub fn load_token_from_tea_config(host: &str) -> Option<String> {
    let mut candidate_paths = Vec::new();
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        candidate_paths.push(std::path::PathBuf::from(xdg).join("tea").join("config.yml"));
    }
    if let Ok(home) = std::env::var("HOME") {
        candidate_paths.push(
            std::path::PathBuf::from(home)
                .join(".config")
                .join("tea")
                .join("config.yml"),
        );
    }

    for p in candidate_paths {
        if p.is_file() {
            if let Ok(content) = std::fs::read_to_string(&p) {
                if let Some(tok) = parse_tea_token_from_yaml(&content, host) {
                    return Some(tok);
                }
            }
        }
    }
    None
}

/// Resolves the authentication token from environment variables based on the forge type
pub fn resolve_token(provider: ForgeType) -> Option<String> {
    resolve_token_for_host(provider.default_host(), provider, None)
}

/// TLS configuration for outbound HTTPS: verify against the platform
/// certificate store (system store / `SSL_CERT_FILE`), not only the
/// bundled webpki roots, so environments behind a TLS-intercepting
/// egress proxy with a locally installed CA work like `curl`/`git`.
/// Verification stays strict; there is no insecure fallback.
pub(crate) fn forge_tls_config() -> ureq::tls::TlsConfig {
    ureq::tls::TlsConfig::builder()
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build()
}

pub struct ForgeClient {
    agent: ureq::Agent,
}

#[derive(Debug, Clone, Default)]
pub struct RepoMetadata {
    pub description: String,
    pub website: String,
    pub topics: Vec<String>,
    pub license: String,
    pub is_mirror: bool,
}

impl Default for ForgeClient {
    fn default() -> Self {
        Self::new()
    }
}

impl ForgeClient {
    pub fn new() -> Self {
        let config = ureq::config::Config::builder()
            .timeout_global(Some(std::time::Duration::from_secs(10)))
            .tls_config(forge_tls_config())
            .build();
        let agent = ureq::Agent::new_with_config(config);
        Self { agent }
    }

    /// Attempt to fetch repository metadata (description, website, topics, license)
    pub fn fetch_repo_metadata(&self, info: &RepoForgeInfo) -> Option<RepoMetadata> {
        let api_url = match info.provider {
            ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                format!(
                    "https://{}/api/v1/repos/{}/{}",
                    info.host, info.owner, info.repo
                )
            }
            ForgeType::GitHub => {
                format!("https://api.github.com/repos/{}/{}", info.owner, info.repo)
            }
            ForgeType::GitLab => {
                let enc = format!("{}%2F{}", info.owner, info.repo);
                format!("https://{}/api/v4/projects/{}", info.host, enc)
            }
        };

        let mut req = self
            .agent
            .get(&api_url)
            .header("User-Agent", "cccp/3.0.0")
            .header("Accept", "application/json");

        if let Some(token) = resolve_token_for_host(&info.host, info.provider, None) {
            match info.provider {
                ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                    req = req.header("Authorization", &format!("Bearer {}", token));
                }
                ForgeType::GitHub => {
                    req = req.header("Authorization", &format!("Bearer {}", token));
                }
                ForgeType::GitLab => {
                    req = req.header("PRIVATE-TOKEN", &token);
                }
            }
        }

        let resp = req.call().ok()?;
        if !resp.status().is_success() {
            return None;
        }

        let body: serde_json::Value = resp.into_body().read_json().ok()?;
        let description = body
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let website = body
            .get("website")
            .or_else(|| body.get("homepage"))
            .or_else(|| body.get("web_url"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let topics = body
            .get("topics")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|t| t.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();

        let license = body
            .get("license")
            .and_then(|v| {
                if let Some(s) = v.as_str() {
                    Some(s.to_string())
                } else if let Some(spdx) = v.get("spdx_id").and_then(|s| s.as_str()) {
                    Some(spdx.to_string())
                } else {
                    v.get("name")
                        .and_then(|s| s.as_str())
                        .map(|name| name.to_string())
                }
            })
            .unwrap_or_default();

        let is_mirror = body
            .get("mirror")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
            || body
                .get("original_url")
                .and_then(|v| v.as_str())
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false);

        Some(RepoMetadata {
            description,
            website,
            topics,
            license,
            is_mirror,
        })
    }

    /// Attempt to fetch open issues count for the repository directly via forge API
    pub fn fetch_open_issues_count(&self, info: &RepoForgeInfo) -> Result<usize, String> {
        let api_url = match info.provider {
            ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                format!(
                    "https://{}/api/v1/repos/{}/{}",
                    info.host, info.owner, info.repo
                )
            }
            ForgeType::GitHub => {
                format!("https://api.github.com/repos/{}/{}", info.owner, info.repo)
            }
            ForgeType::GitLab => {
                let enc = format!("{}%2F{}", info.owner, info.repo);
                format!("https://{}/api/v4/projects/{}", info.host, enc)
            }
        };

        let mut req = self
            .agent
            .get(&api_url)
            .header("User-Agent", "cccp/3.0.0")
            .header("Accept", "application/json");

        if let Some(token) = resolve_token_for_host(&info.host, info.provider, None) {
            match info.provider {
                ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                    req = req.header("Authorization", &format!("Bearer {}", token));
                }
                ForgeType::GitHub => {
                    req = req.header("Authorization", &format!("Bearer {}", token));
                }
                ForgeType::GitLab => {
                    req = req.header("PRIVATE-TOKEN", &token);
                }
            }
        }

        match req.call() {
            Ok(resp) => {
                let status = resp.status();
                if status == 429 || status == 403 {
                    return Err(format!(
                        "Rate limit exceeded on {}. Configure an authentication token or retry later.",
                        info.host
                    ));
                }
                if resp.status().is_success() {
                    if let Ok(body) = resp.into_body().read_json::<serde_json::Value>() {
                        if let Some(count) = body.get("open_issues_count").and_then(|v| v.as_u64())
                        {
                            return Ok(count as usize);
                        }
                    }
                }
                // Fallback to fetch_issues if metadata didn't have the field
                self.fetch_issues(info, "open", 100).map(|v| v.len())
            }
            Err(e) => {
                // If metadata endpoint failed, try fallback to fetch_issues or propagate error
                self.fetch_issues(info, "open", 100)
                    .map(|v| v.len())
                    .map_err(|_| {
                        format!("Failed to fetch open issues count from {}: {}", api_url, e)
                    })
            }
        }
    }

    /// Attempt to fetch CI pipeline statuses for the repository ref
    pub fn fetch_ci_status(
        &self,
        info: &RepoForgeInfo,
        git_ref: Option<&str>,
    ) -> Result<Vec<crate::catalog::CiPipelineStatus>, String> {
        let r = git_ref.unwrap_or("main");
        let api_url = match info.provider {
            ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                format!(
                    "https://{}/api/v1/repos/{}/{}/commits/{}/status",
                    info.host, info.owner, info.repo, r
                )
            }
            ForgeType::GitHub => {
                format!(
                    "https://api.github.com/repos/{}/{}/commits/{}/status",
                    info.owner, info.repo, r
                )
            }
            ForgeType::GitLab => {
                let enc = format!("{}%2F{}", info.owner, info.repo);
                format!(
                    "https://{}/api/v4/projects/{}/pipelines?ref={}&per_page=5",
                    info.host, enc, r
                )
            }
        };

        let mut req = self
            .agent
            .get(&api_url)
            .header("User-Agent", "cccp/3.0.0")
            .header("Accept", "application/json");

        if let Some(token) = resolve_token_for_host(&info.host, info.provider, None) {
            match info.provider {
                ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                    req = req.header("Authorization", &format!("Bearer {}", token));
                }
                ForgeType::GitHub => {
                    req = req.header("Authorization", &format!("Bearer {}", token));
                }
                ForgeType::GitLab => {
                    req = req.header("PRIVATE-TOKEN", &token);
                }
            }
        }

        let resp = req
            .call()
            .map_err(|e| format!("HTTP request to {} failed: {}", api_url, e))?;

        if !resp.status().is_success() {
            return Err(format!("Forge API returned status {}", resp.status()));
        }

        let body: serde_json::Value = resp
            .into_body()
            .read_json()
            .map_err(|e| format!("Failed to parse JSON from {}: {}", api_url, e))?;

        let pipelines = parse_ci_status_json(&body);
        Ok(pipelines)
    }

    /// Fetch consolidated live runner jobs for the authenticated user from Forgejo/Gitea instance
    pub fn fetch_user_runner_jobs(
        &self,
        host: &str,
        token: Option<&str>,
    ) -> Result<Vec<ForgeActionRunnerJob>, String> {
        let tok = token
            .map(|t| t.to_string())
            .or_else(|| resolve_token_for_host(host, ForgeType::Forgejo, None));

        let Some(t) = tok else {
            return Err(format!(
                "No authentication token found for forge host '{}'",
                host
            ));
        };

        let api_url = format!("https://{}/api/v1/user/actions/runners/jobs", host);
        let resp = self
            .agent
            .get(&api_url)
            .header("User-Agent", "cccp/3.0.0")
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {}", t))
            .call()
            .map_err(|e| format!("HTTP request to {} failed: {}", api_url, e))?;

        if !resp.status().is_success() {
            return Err(format!("Forge API returned status {}", resp.status()));
        }

        let jobs: Vec<ForgeActionRunnerJob> = resp
            .into_body()
            .read_json()
            .map_err(|e| format!("Failed to parse runner jobs JSON from {}: {}", api_url, e))?;

        Ok(jobs)
    }

    /// Fetch latest commit status for a repository reference (e.g. branch or sha)
    pub fn fetch_repo_commit_status(
        &self,
        host: &str,
        owner: &str,
        repo: &str,
        git_ref: &str,
        token: Option<&str>,
    ) -> Result<Vec<crate::catalog::CiPipelineStatus>, String> {
        let tok = token
            .map(|t| t.to_string())
            .or_else(|| resolve_token_for_host(host, ForgeType::Forgejo, None));

        let api_url = format!(
            "https://{}/api/v1/repos/{}/{}/commits/{}/status",
            host, owner, repo, git_ref
        );
        let mut req = self
            .agent
            .get(&api_url)
            .header("User-Agent", "cccp/3.0.0")
            .header("Accept", "application/json");

        if let Some(t) = tok {
            req = req.header("Authorization", &format!("Bearer {}", t));
        }

        let resp = req
            .call()
            .map_err(|e| format!("HTTP request to {} failed: {}", api_url, e))?;

        if !resp.status().is_success() {
            return Err(format!("Forge API returned status {}", resp.status()));
        }

        let body_str: String = resp
            .into_body()
            .read_to_string()
            .map_err(|e| format!("Failed to read commit status from {}: {}", api_url, e))?;

        parse_forgejo_commit_status_json(&body_str)
    }

    /// Fetch issues from the specified forge repository
    pub fn fetch_issues(
        &self,
        info: &RepoForgeInfo,
        state: &str,
        limit: usize,
    ) -> Result<Vec<ForgeIssue>, String> {
        let api_url = match info.provider {
            ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                let s = if state == "all" {
                    "all"
                } else if state == "closed" {
                    "closed"
                } else {
                    "open"
                };
                format!(
                    "https://{}/api/v1/repos/{}/{}/issues?state={}&type=issues&limit={}",
                    info.host, info.owner, info.repo, s, limit
                )
            }
            ForgeType::GitHub => {
                let s = if state == "all" {
                    "all"
                } else if state == "closed" {
                    "closed"
                } else {
                    "open"
                };
                format!(
                    "https://api.github.com/repos/{}/{}/issues?state={}&per_page={}",
                    info.owner, info.repo, s, limit
                )
            }
            ForgeType::GitLab => {
                let s = if state == "all" {
                    "all"
                } else if state == "closed" {
                    "closed"
                } else {
                    "opened"
                };
                let enc_path = format!("{}%2F{}", info.owner, info.repo);
                format!(
                    "https://{}/api/v4/projects/{}/issues?state={}&per_page={}",
                    info.host, enc_path, s, limit
                )
            }
        };

        let mut req = self
            .agent
            .get(&api_url)
            .header("User-Agent", "cccp/3.0.0")
            .header("Accept", "application/json");

        if let Some(token) = resolve_token_for_host(&info.host, info.provider, None) {
            match info.provider {
                ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                    req = req.header("Authorization", &format!("Bearer {}", token));
                }
                ForgeType::GitHub => {
                    req = req.header("Authorization", &format!("Bearer {}", token));
                }
                ForgeType::GitLab => {
                    req = req.header("PRIVATE-TOKEN", &token);
                }
            }
        }

        let mut resp = req
            .call()
            .map_err(|e| format!("HTTP request to {} failed: {}", api_url, e))?;
        let status = resp.status();
        if status == 429 || status == 403 {
            return Err(format!(
                "Rate limit exceeded on {}. Configure an authentication token or retry later.",
                info.host
            ));
        }
        if !status.is_success() {
            return Err(format!("Forge API returned error status {}", status));
        }

        let json_val: serde_json::Value = resp
            .body_mut()
            .read_json()
            .map_err(|e| format!("Failed to parse JSON response from {}: {}", info.host, e))?;

        parse_issues_json(&json_val, info.provider)
    }

    /// Fetch a single issue by number from the specified forge repository
    pub fn fetch_single_issue(
        &self,
        info: &RepoForgeInfo,
        issue_num: u64,
    ) -> Result<ForgeIssue, String> {
        let api_url = match info.provider {
            ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                format!(
                    "https://{}/api/v1/repos/{}/{}/issues/{}",
                    info.host, info.owner, info.repo, issue_num
                )
            }
            ForgeType::GitHub => {
                format!(
                    "https://api.github.com/repos/{}/{}/issues/{}",
                    info.owner, info.repo, issue_num
                )
            }
            ForgeType::GitLab => {
                let enc_path = format!("{}%2F{}", info.owner, info.repo);
                format!(
                    "https://{}/api/v4/projects/{}/issues/{}",
                    info.host, enc_path, issue_num
                )
            }
        };

        let mut req = self
            .agent
            .get(&api_url)
            .header("User-Agent", "cccp/3.0.0")
            .header("Accept", "application/json");

        if let Some(token) = resolve_token_for_host(&info.host, info.provider, None) {
            match info.provider {
                ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                    req = req.header("Authorization", &format!("Bearer {}", token));
                }
                ForgeType::GitHub => {
                    req = req.header("Authorization", &format!("Bearer {}", token));
                }
                ForgeType::GitLab => {
                    req = req.header("PRIVATE-TOKEN", &token);
                }
            }
        }

        // ureq 3: o `call()` já erra para status não-2xx, então o 404 chega
        // como Error::StatusCode(404) — normaliza aqui para a mensagem
        // canônica de não-encontrado (ticket #216). Os demais erros seguem
        // pela mensagem genérica de transporte.
        let mut resp = req.call().map_err(|e| match e {
            ureq::Error::StatusCode(404) => {
                format!("Issue #{} not found on {}", issue_num, info.host)
            }
            e => format!("HTTP request to {} failed: {}", api_url, e),
        })?;
        let status = resp.status();
        if status == 404 {
            return Err(format!("Issue #{} not found on {}", issue_num, info.host));
        }
        if status == 429 || status == 403 {
            return Err(format!(
                "Rate limit exceeded on {}. Configure an authentication token or retry later.",
                info.host
            ));
        }
        if !status.is_success() {
            return Err(format!("Forge API returned error status {}", status));
        }

        let json_val: serde_json::Value = resp
            .body_mut()
            .read_json()
            .map_err(|e| format!("Failed to parse JSON response from {}: {}", info.host, e))?;

        parse_single_issue_json(&json_val)
            .ok_or_else(|| format!("Failed to parse issue #{} from {}", issue_num, info.host))
    }

    /// Fetch pull requests from the specified forge repository
    pub fn fetch_pull_requests(
        &self,
        info: &RepoForgeInfo,
        state: &str,
        limit: usize,
    ) -> Result<Vec<ForgePullRequest>, String> {
        let api_url = match info.provider {
            ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                let s = if state == "all" {
                    "all"
                } else if state == "closed" {
                    "closed"
                } else {
                    "open"
                };
                format!(
                    "https://{}/api/v1/repos/{}/{}/pulls?state={}&limit={}",
                    info.host, info.owner, info.repo, s, limit
                )
            }
            ForgeType::GitHub => {
                let s = if state == "all" {
                    "all"
                } else if state == "closed" {
                    "closed"
                } else {
                    "open"
                };
                format!(
                    "https://api.github.com/repos/{}/{}/pulls?state={}&per_page={}",
                    info.owner, info.repo, s, limit
                )
            }
            ForgeType::GitLab => {
                let s = if state == "all" {
                    "all"
                } else if state == "closed" {
                    "closed"
                } else {
                    "opened"
                };
                let enc_path = format!("{}%2F{}", info.owner, info.repo);
                format!(
                    "https://{}/api/v4/projects/{}/merge_requests?state={}&per_page={}",
                    info.host, enc_path, s, limit
                )
            }
        };

        let mut req = self
            .agent
            .get(&api_url)
            .header("User-Agent", "cccp/3.0.0")
            .header("Accept", "application/json");

        if let Some(token) = resolve_token_for_host(&info.host, info.provider, None) {
            match info.provider {
                ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                    req = req.header("Authorization", &format!("Bearer {}", token));
                }
                ForgeType::GitHub => {
                    req = req.header("Authorization", &format!("Bearer {}", token));
                }
                ForgeType::GitLab => {
                    req = req.header("PRIVATE-TOKEN", &token);
                }
            }
        }

        let mut resp = req
            .call()
            .map_err(|e| format!("HTTP request to {} failed: {}", api_url, e))?;
        let status = resp.status();
        if status == 429 || status == 403 {
            return Err(format!(
                "Rate limit exceeded on {}. Configure an authentication token or retry later.",
                info.host
            ));
        }
        if !status.is_success() {
            return Err(format!("Forge API returned error status {}", status));
        }

        let json_val: serde_json::Value = resp
            .body_mut()
            .read_json()
            .map_err(|e| format!("Failed to parse JSON response from {}: {}", info.host, e))?;

        parse_prs_json(&json_val, info.provider)
    }

    /// Create a new issue on the remote forge
    pub fn create_issue(
        &self,
        info: &RepoForgeInfo,
        title: &str,
        body: &str,
        _labels: &[String],
    ) -> Result<CreatedIssueInfo, String> {
        let token = resolve_token_for_host(&info.host, info.provider, None).ok_or_else(|| {
            format!(
                "No authentication token found for forge {} ({}). Set {} in ~/.env, .cccprc, or environment.",
                info.provider,
                info.host,
                host_to_token_env_var(&info.host)
            )
        })?;

        let (api_url, payload, auth_header) = match info.provider {
            ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                let url = format!(
                    "https://{}/api/v1/repos/{}/{}/issues",
                    info.host, info.owner, info.repo
                );
                let p = serde_json::json!({
                    "title": title,
                    "body": body,
                });
                (url, p, ("Authorization", format!("Bearer {}", token)))
            }
            ForgeType::GitHub => {
                let url = format!(
                    "https://api.github.com/repos/{}/{}/issues",
                    info.owner, info.repo
                );
                let p = serde_json::json!({
                    "title": title,
                    "body": body,
                });
                (url, p, ("Authorization", format!("Bearer {}", token)))
            }
            ForgeType::GitLab => {
                let enc_path = format!("{}%2F{}", info.owner, info.repo);
                let url = format!("https://{}/api/v4/projects/{}/issues", info.host, enc_path);
                let p = serde_json::json!({
                    "title": title,
                    "description": body,
                });
                (url, p, ("PRIVATE-TOKEN", token))
            }
        };

        let req = self
            .agent
            .post(&api_url)
            .header("User-Agent", "cccp/3.0.0")
            .header("Accept", "application/json")
            .header(auth_header.0, &auth_header.1);

        let mut resp = req
            .send_json(payload)
            .map_err(|e| format!("HTTP POST request to {} failed: {}", api_url, e))?;

        let status = resp.status();
        if !status.is_success() {
            let body_err = resp.body_mut().read_to_string().unwrap_or_default();
            return Err(format!("Forge returned HTTP {}: {}", status, body_err));
        }

        let json_val: serde_json::Value = resp
            .body_mut()
            .read_json()
            .map_err(|e| format!("Failed to parse response from {}: {}", info.host, e))?;

        let number = json_val
            .get("number")
            .or_else(|| json_val.get("iid"))
            .and_then(|n| n.as_u64())
            .unwrap_or(0);

        let html_url = json_val
            .get("html_url")
            .or_else(|| json_val.get("web_url"))
            .and_then(|u| u.as_str())
            .unwrap_or("")
            .to_string();

        Ok(CreatedIssueInfo {
            number,
            html_url,
            title: title.to_string(),
        })
    }

    /// Close an existing issue on the remote forge, optionally posting a resolution comment
    pub fn close_issue(
        &self,
        info: &RepoForgeInfo,
        issue_id: u64,
        comment: Option<&str>,
    ) -> Result<(), String> {
        let token = resolve_token_for_host(&info.host, info.provider, None).ok_or_else(|| {
            format!(
                "No authentication token found for forge {} ({}). Set {} in ~/.env, .cccprc, or environment.",
                info.provider,
                info.host,
                host_to_token_env_var(&info.host)
            )
        })?;

        // 1. Optionally post comment before or after closing
        if let Some(msg) = comment {
            let (comment_url, comment_payload, comment_auth) = match info.provider {
                ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                    let url = format!(
                        "https://{}/api/v1/repos/{}/{}/issues/{}/comments",
                        info.host, info.owner, info.repo, issue_id
                    );
                    let p = serde_json::json!({ "body": msg });
                    (url, p, ("Authorization", format!("Bearer {}", token)))
                }
                ForgeType::GitHub => {
                    let url = format!(
                        "https://api.github.com/repos/{}/{}/issues/{}/comments",
                        info.owner, info.repo, issue_id
                    );
                    let p = serde_json::json!({ "body": msg });
                    (url, p, ("Authorization", format!("Bearer {}", token)))
                }
                ForgeType::GitLab => {
                    let enc_path = format!("{}%2F{}", info.owner, info.repo);
                    let url = format!(
                        "https://{}/api/v4/projects/{}/issues/{}/notes",
                        info.host, enc_path, issue_id
                    );
                    let p = serde_json::json!({ "body": msg });
                    (url, p, ("PRIVATE-TOKEN", token.clone()))
                }
            };

            let req = self
                .agent
                .post(&comment_url)
                .header("User-Agent", "cccp/3.0.0")
                .header("Accept", "application/json")
                .header(comment_auth.0, &comment_auth.1);

            let _ = req.send_json(comment_payload);
        }

        // 2. Change state to closed
        let (api_url, payload, auth_header, http_method) = match info.provider {
            ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                let url = format!(
                    "https://{}/api/v1/repos/{}/{}/issues/{}",
                    info.host, info.owner, info.repo, issue_id
                );
                let p = serde_json::json!({ "state": "closed" });
                (
                    url,
                    p,
                    ("Authorization", format!("Bearer {}", token)),
                    "PATCH",
                )
            }
            ForgeType::GitHub => {
                let url = format!(
                    "https://api.github.com/repos/{}/{}/issues/{}",
                    info.owner, info.repo, issue_id
                );
                let p = serde_json::json!({ "state": "closed" });
                (
                    url,
                    p,
                    ("Authorization", format!("Bearer {}", token)),
                    "PATCH",
                )
            }
            ForgeType::GitLab => {
                let enc_path = format!("{}%2F{}", info.owner, info.repo);
                let url = format!(
                    "https://{}/api/v4/projects/{}/issues/{}",
                    info.host, enc_path, issue_id
                );
                let p = serde_json::json!({ "state_event": "close" });
                (url, p, ("PRIVATE-TOKEN", token), "PUT")
            }
        };

        let req = if http_method == "PATCH" {
            self.agent.patch(&api_url)
        } else {
            self.agent.put(&api_url)
        }
        .header("User-Agent", "cccp/3.0.0")
        .header("Accept", "application/json")
        .header(auth_header.0, &auth_header.1);

        let mut resp = req
            .send_json(payload)
            .map_err(|e| format!("HTTP {} request to {} failed: {}", http_method, api_url, e))?;

        let status = resp.status();
        if !status.is_success() {
            let body_err = resp.body_mut().read_to_string().unwrap_or_default();
            return Err(format!("Forge returned HTTP {}: {}", status, body_err));
        }

        Ok(())
    }

    /// Fetch comments for a specific issue from the remote forge
    pub fn fetch_issue_comments(
        &self,
        info: &RepoForgeInfo,
        issue_id: u64,
    ) -> Result<Vec<ForgeComment>, String> {
        let api_url = match info.provider {
            ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                format!(
                    "https://{}/api/v1/repos/{}/{}/issues/{}/comments",
                    info.host, info.owner, info.repo, issue_id
                )
            }
            ForgeType::GitHub => {
                format!(
                    "https://api.github.com/repos/{}/{}/issues/{}/comments",
                    info.owner, info.repo, issue_id
                )
            }
            ForgeType::GitLab => {
                let enc_path = format!("{}%2F{}", info.owner, info.repo);
                format!(
                    "https://{}/api/v4/projects/{}/issues/{}/notes",
                    info.host, enc_path, issue_id
                )
            }
        };

        let mut req = self
            .agent
            .get(&api_url)
            .header("User-Agent", "cccp/3.0.0")
            .header("Accept", "application/json");

        if let Some(token) = resolve_token_for_host(&info.host, info.provider, None) {
            match info.provider {
                ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                    req = req.header("Authorization", &format!("Bearer {}", token));
                }
                ForgeType::GitHub => {
                    req = req.header("Authorization", &format!("Bearer {}", token));
                }
                ForgeType::GitLab => {
                    req = req.header("PRIVATE-TOKEN", &token);
                }
            }
        }

        let mut resp = req
            .call()
            .map_err(|e| format!("HTTP request to {} failed: {}", api_url, e))?;
        let status = resp.status();
        if !status.is_success() {
            return Err(format!(
                "Forge comments API returned error status {}",
                status
            ));
        }

        let json_val: serde_json::Value = resp
            .body_mut()
            .read_json()
            .map_err(|e| format!("Failed to parse JSON response from {}: {}", info.host, e))?;

        parse_comments_json(&json_val)
    }

    /// Post a new comment to an existing issue on the remote forge
    pub fn create_comment(
        &self,
        info: &RepoForgeInfo,
        issue_id: u64,
        body: &str,
    ) -> Result<ForgeComment, String> {
        let token = resolve_token_for_host(&info.host, info.provider, None).ok_or_else(|| {
            format!(
                "No authentication token found for forge {} ({}). Set {} in ~/.env, .cccprc, or environment.",
                info.provider,
                info.host,
                host_to_token_env_var(&info.host)
            )
        })?;

        let (api_url, payload, auth_header) = match info.provider {
            ForgeType::Codeberg | ForgeType::Tildegit | ForgeType::Forgejo => {
                let url = format!(
                    "https://{}/api/v1/repos/{}/{}/issues/{}/comments",
                    info.host, info.owner, info.repo, issue_id
                );
                let p = serde_json::json!({ "body": body });
                (url, p, ("Authorization", format!("Bearer {}", token)))
            }
            ForgeType::GitHub => {
                let url = format!(
                    "https://api.github.com/repos/{}/{}/issues/{}/comments",
                    info.owner, info.repo, issue_id
                );
                let p = serde_json::json!({ "body": body });
                (url, p, ("Authorization", format!("Bearer {}", token)))
            }
            ForgeType::GitLab => {
                let enc_path = format!("{}%2F{}", info.owner, info.repo);
                let url = format!(
                    "https://{}/api/v4/projects/{}/issues/{}/notes",
                    info.host, enc_path, issue_id
                );
                let p = serde_json::json!({ "body": body });
                (url, p, ("PRIVATE-TOKEN", token))
            }
        };

        let req = self
            .agent
            .post(&api_url)
            .header("User-Agent", "cccp/3.0.0")
            .header("Accept", "application/json")
            .header(auth_header.0, &auth_header.1);

        let mut resp = req
            .send_json(payload)
            .map_err(|e| format!("HTTP POST request to {} failed: {}", api_url, e))?;

        let status = resp.status();
        if !status.is_success() {
            let body_err = resp.body_mut().read_to_string().unwrap_or_default();
            return Err(format!("Forge returned HTTP {}: {}", status, body_err));
        }

        let json_val: serde_json::Value = resp
            .body_mut()
            .read_json()
            .map_err(|e| format!("Failed to parse response from {}: {}", info.host, e))?;

        let id = json_val.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
        let author = json_val
            .get("user")
            .and_then(|u| u.get("login").or_else(|| u.get("username")))
            .or_else(|| json_val.get("author").and_then(|a| a.get("username")))
            .and_then(|v| v.as_str())
            .unwrap_or("you")
            .to_string();
        let created_at = json_val
            .get("created_at")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        Ok(ForgeComment {
            id,
            author,
            body: body.to_string(),
            created_at,
        })
    }
}

/// Information returned after creating an issue on a remote forge
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatedIssueInfo {
    pub number: u64,
    pub html_url: String,
    pub title: String,
}

/// Helper: generate a suggested branch name from issue number and conventional commit title
pub fn suggest_branch_name(issue_num: u64, title: &str) -> String {
    crate::ddtdd::canonical_branch_name(issue_num, title)
}

/// Parses a single issue JSON object across different forge schemas
pub fn parse_single_issue_json(item: &serde_json::Value) -> Option<ForgeIssue> {
    let number = item
        .get("number")
        .or_else(|| item.get("iid"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0);

    let title = item
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let state = item
        .get("state")
        .and_then(|v| v.as_str())
        .unwrap_or("open")
        .to_string();

    let author = item
        .get("user")
        .and_then(|u| u.get("login").or_else(|| u.get("username")))
        .or_else(|| item.get("author").and_then(|a| a.get("username")))
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();

    let mut labels = Vec::new();
    if let Some(l_arr) = item.get("labels").and_then(|l| l.as_array()) {
        for l in l_arr {
            if let Some(name) = l.as_str() {
                labels.push(name.to_string());
            } else if let Some(name) = l.get("name").and_then(|n| n.as_str()) {
                labels.push(name.to_string());
            }
        }
    }

    let body = item
        .get("body")
        .or_else(|| item.get("description"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let html_url = item
        .get("html_url")
        .or_else(|| item.get("web_url"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let created_at = item
        .get("created_at")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    Some(ForgeIssue {
        number,
        title,
        state,
        author,
        labels,
        body,
        html_url,
        created_at,
        comments: Vec::new(),
    })
}

/// Parses issues JSON array across different forge schemas
pub fn parse_issues_json(
    val: &serde_json::Value,
    _provider: ForgeType,
) -> Result<Vec<ForgeIssue>, String> {
    let arr = val
        .as_array()
        .ok_or_else(|| "Expected JSON array of issues".to_string())?;
    let mut issues = Vec::new();

    for item in arr {
        // On GitHub, filter out pull requests which are included in /issues
        if item.get("pull_request").is_some() && !item["pull_request"].is_null() {
            continue;
        }

        if let Some(issue) = parse_single_issue_json(item) {
            issues.push(issue);
        }
    }

    Ok(issues)
}

/// Parses comments JSON array across different forge schemas
pub fn parse_comments_json(val: &serde_json::Value) -> Result<Vec<ForgeComment>, String> {
    let arr = val
        .as_array()
        .ok_or_else(|| "Expected JSON array of comments".to_string())?;
    let mut comments = Vec::new();
    for item in arr {
        let id = item.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
        let author = item
            .get("user")
            .and_then(|u| u.get("login").or_else(|| u.get("username")))
            .or_else(|| item.get("author").and_then(|a| a.get("username")))
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();
        let body = item
            .get("body")
            .or_else(|| item.get("note"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let created_at = item
            .get("created_at")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        comments.push(ForgeComment {
            id,
            author,
            body,
            created_at,
        });
    }
    Ok(comments)
}

/// Parses pull requests JSON array across different forge schemas
pub fn parse_prs_json(
    val: &serde_json::Value,
    _provider: ForgeType,
) -> Result<Vec<ForgePullRequest>, String> {
    let arr = val
        .as_array()
        .ok_or_else(|| "Expected JSON array of pull requests".to_string())?;
    let mut prs = Vec::new();

    for item in arr {
        let number = item
            .get("number")
            .or_else(|| item.get("iid"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0);

        let title = item
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let state = item
            .get("state")
            .and_then(|v| v.as_str())
            .unwrap_or("open")
            .to_string();

        let author = item
            .get("user")
            .and_then(|u| u.get("login").or_else(|| u.get("username")))
            .or_else(|| item.get("author").and_then(|a| a.get("username")))
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        let source_branch = item
            .get("head")
            .and_then(|h| h.get("ref").or_else(|| h.get("label")))
            .or_else(|| item.get("source_branch"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let target_branch = item
            .get("base")
            .and_then(|b| b.get("ref").or_else(|| b.get("label")))
            .or_else(|| item.get("target_branch"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let html_url = item
            .get("html_url")
            .or_else(|| item.get("web_url"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        prs.push(ForgePullRequest {
            number,
            title,
            state,
            author,
            source_branch,
            target_branch,
            html_url,
        });
    }

    Ok(prs)
}

/// Print formatted issues table to terminal
pub fn display_issues(issues: &[ForgeIssue], theme: &Theme) {
    if issues.is_empty() {
        println!("{} No issues found.", theme.dim("•"));
        return;
    }

    println!("{}", theme.bold("★ Remote Forge Issues ★"));
    for issue in issues {
        let state_badge = if issue.state == "open" || issue.state == "opened" {
            theme.green("open")
        } else {
            theme.red("closed")
        };

        let labels_str = if issue.labels.is_empty() {
            String::new()
        } else {
            format!(" [{}]", theme.cyan(&issue.labels.join(", ")))
        };

        println!(
            "  {} #{:<4} {} (@{}){}",
            state_badge,
            theme.gold_bold(&issue.number.to_string()),
            issue.title,
            issue.author,
            labels_str
        );
    }
}

/// Print formatted pull requests table to terminal
pub fn display_prs(prs: &[ForgePullRequest], theme: &Theme) {
    if prs.is_empty() {
        println!("{} No pull requests found.", theme.dim("•"));
        return;
    }

    println!("{}", theme.bold("★ Remote Forge Pull Requests ★"));
    for pr in prs {
        let state_badge = if pr.state == "open" || pr.state == "opened" {
            theme.green("open")
        } else {
            theme.red("closed")
        };

        println!(
            "  {} #{:<4} {} (@{}) [{} ➔ {}]",
            state_badge,
            theme.gold_bold(&pr.number.to_string()),
            pr.title,
            pr.author,
            theme.cyan(&pr.source_branch),
            theme.cyan(&pr.target_branch)
        );
    }
}

/// Consolidated runner job descriptor returned by Forgejo `GET /api/v1/user/actions/runners/jobs`
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ForgeActionRunnerJob {
    pub id: u64,
    pub run_id: u64,
    pub attempt: u64,
    #[serde(default)]
    pub handle: String,
    pub repo_id: u64,
    pub owner_id: u64,
    pub name: String,
    pub html_url: String,
    #[serde(default)]
    pub status: String,
}

/// Extract repository slug (owner/repo) from a Forgejo runner job HTML URL
pub fn extract_repo_slug_from_action_url(html_url: &str) -> Option<String> {
    let clean = html_url
        .trim()
        .strip_prefix("https://")
        .or_else(|| html_url.trim().strip_prefix("http://"))?;
    let parts: Vec<&str> = clean.split('/').filter(|s| !s.is_empty()).collect();
    if parts.len() >= 4 && parts[3] == "actions" {
        Some(format!("{}/{}", parts[1], parts[2]))
    } else {
        None
    }
}

/// Matches a pipeline status context name with a runner job name.
/// Handles Forgejo/GitHub Actions composite pattern: "<Workflow Name> / <Job Name> (<event>)"
pub fn pipeline_matches_job_name(pipeline_name: &str, job_name: &str) -> bool {
    fn strip_composite(s: &str) -> &str {
        let without_workflow = if let Some(slash_idx) = s.rfind(" / ") {
            s[slash_idx + 3..].trim()
        } else if let Some(slash_idx) = s.rfind('/') {
            s[slash_idx + 1..].trim()
        } else {
            s
        };
        if let Some(paren_idx) = without_workflow.rfind('(') {
            without_workflow[..paren_idx].trim()
        } else {
            without_workflow
        }
    }

    let p_clean = pipeline_name.trim();
    let j_clean = job_name.trim();
    if p_clean.eq_ignore_ascii_case(j_clean) {
        return true;
    }
    let p_core = strip_composite(p_clean);
    let j_core = strip_composite(j_clean);
    if p_core.eq_ignore_ascii_case(j_clean)
        || p_clean.eq_ignore_ascii_case(j_core)
        || p_core.eq_ignore_ascii_case(j_core)
    {
        return true;
    }
    // Fallback: substring match if either is substantial
    if j_clean.len() >= 3
        && p_clean
            .to_ascii_lowercase()
            .contains(&j_clean.to_ascii_lowercase())
    {
        return true;
    }
    if p_clean.len() >= 3
        && j_clean
            .to_ascii_lowercase()
            .contains(&p_clean.to_ascii_lowercase())
    {
        return true;
    }
    false
}

/// Normalize commit status string, taking Forgejo/Gitea description into account.
/// The standard Commit Status API only reports "pending", but Forgejo provides
/// granular states ("Waiting to run", "Has started running", "Blocked by required conditions")
/// in the description field.
pub fn normalize_commit_status(status: &str, description: Option<&str>) -> String {
    let lower_status = status.to_ascii_lowercase();
    if lower_status == "pending" {
        if let Some(desc) = description {
            let lower_desc = desc.to_ascii_lowercase();
            if lower_desc.contains("waiting to run") {
                return "waiting".to_string();
            } else if lower_desc.contains("has started running") {
                return "running".to_string();
            } else if lower_desc.contains("blocked by required conditions") {
                return "blocked".to_string();
            }
        }
    }
    status.to_string()
}

/// Parse commit status responses from forge APIs (supports consolidated `{ "state": ..., "statuses": [...] }` and raw arrays)
pub fn parse_ci_status_json(body: &serde_json::Value) -> Vec<crate::catalog::CiPipelineStatus> {
    let mut pipelines = Vec::new();

    let items_array = if let Some(arr) = body.as_array() {
        Some(arr)
    } else {
        body.get("statuses").and_then(|v| v.as_array())
    };

    if let Some(arr) = items_array {
        let mut seen = std::collections::HashSet::new();
        for item in arr {
            let name = item
                .get("context")
                .or_else(|| item.get("name"))
                .or_else(|| item.get("ref"))
                .and_then(|v| v.as_str())
                .unwrap_or("CI")
                .to_string();

            if seen.contains(&name) {
                continue;
            }
            seen.insert(name.clone());

            let description = item
                .get("description")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());

            let raw_status = item
                .get("status")
                .or_else(|| item.get("state"))
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();

            let status = normalize_commit_status(&raw_status, description.as_deref());

            let target_url = item
                .get("target_url")
                .or_else(|| item.get("web_url"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());

            let updated_at = item
                .get("updated_at")
                .or_else(|| item.get("created_at"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());

            pipelines.push(crate::catalog::CiPipelineStatus {
                name,
                status,
                description,
                target_url,
                updated_at,
            });
        }
    }

    pipelines
}

/// Merge active live runner jobs (`waiting`, `running`) into repo summaries
pub fn merge_live_runner_jobs(
    summaries: &mut [crate::catalog::CatalogRepoSummary],
    jobs: &[ForgeActionRunnerJob],
) {
    // 1. Identify which repositories have at least one job actually running on a runner
    let running_slugs: std::collections::HashSet<String> = jobs
        .iter()
        .filter(|j| j.status.eq_ignore_ascii_case("running"))
        .filter_map(|j| extract_repo_slug_from_action_url(&j.html_url))
        .map(|s| s.to_ascii_lowercase())
        .collect();

    // 2. Reconcile ghost "running" statuses: if no runner is executing jobs for a repo,
    // downgrade any stale "running" statuses from disk to "pending"
    for repo in summaries.iter_mut() {
        let repo_slug = repo.slug.to_ascii_lowercase();
        let repo_name = repo.name.to_ascii_lowercase();
        let has_active_running_job = running_slugs.contains(&repo_slug)
            || running_slugs
                .iter()
                .any(|s| s.ends_with(&format!("/{}", repo_name)));

        if !has_active_running_job {
            for p in repo.ci_status.iter_mut() {
                if p.status.eq_ignore_ascii_case("running")
                    || p.status.eq_ignore_ascii_case("progress")
                {
                    p.status = "pending".to_string();
                }
            }
        }
    }

    // 3. Merge active runner jobs
    for job in jobs {
        let Some(slug) = extract_repo_slug_from_action_url(&job.html_url) else {
            continue;
        };

        let live_status = crate::catalog::CiPipelineStatus {
            name: job.name.clone(),
            status: job.status.clone(),
            description: Some(format!("Runner Job #{} on run #{}", job.id, job.run_id)),
            target_url: Some(job.html_url.clone()),
            updated_at: None,
        };

        for repo in summaries.iter_mut() {
            if repo.slug.eq_ignore_ascii_case(&slug)
                || repo.name.eq_ignore_ascii_case(&slug)
                || repo.slug.ends_with(&format!("/{}", slug))
            {
                if let Some(existing) = repo
                    .ci_status
                    .iter_mut()
                    .find(|p| pipeline_matches_job_name(&p.name, &job.name))
                {
                    existing.status = job.status.clone();
                    existing.target_url = Some(job.html_url.clone());
                    // existing.updated_at is kept intact
                } else {
                    let fallback_time = repo.ci_status.iter().find_map(|p| p.updated_at.clone());
                    let mut item = live_status.clone();
                    item.updated_at = fallback_time;
                    repo.ci_status.insert(0, item);
                }
            }
        }
    }
}

/// Discover unique Forgejo / Gitea server hosts referenced across catalog entries
pub fn discover_forgejo_hosts(catalog: &[crate::catalog::CatalogEntry]) -> Vec<String> {
    let mut hosts = Vec::new();
    for entry in catalog {
        let info = entry.to_forge_info();
        if matches!(
            info.provider,
            ForgeType::Forgejo | ForgeType::Codeberg | ForgeType::Tildegit
        ) && !hosts.contains(&info.host)
        {
            hosts.push(info.host);
        }
    }
    if hosts.is_empty() {
        hosts.push("gambi.2lp.in".to_string());
    }
    hosts
}

#[derive(Debug, serde::Deserialize)]
struct ForgejoCombinedStatusResponse {
    #[serde(default)]
    state: String,
    #[serde(default)]
    statuses: Vec<ForgejoStatusItem>,
}

#[derive(Debug, serde::Deserialize)]
struct ForgejoStatusItem {
    #[serde(default)]
    context: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    target_url: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

/// Parse raw Forgejo commit status API response into CiPipelineStatus list
pub fn parse_forgejo_commit_status_json(
    json_str: &str,
) -> Result<Vec<crate::catalog::CiPipelineStatus>, String> {
    let parsed: ForgejoCombinedStatusResponse = serde_json::from_str(json_str)
        .map_err(|e| format!("Failed to parse Forgejo commit status JSON: {}", e))?;

    let root_state = parsed.state.to_ascii_lowercase();

    if parsed.statuses.is_empty() {
        if !root_state.is_empty() && root_state != "none" {
            let st = match root_state.as_str() {
                "success" => "success",
                "failure" | "error" => "failure",
                "pending" | "running" => "pending",
                other => other,
            };
            return Ok(vec![crate::catalog::CiPipelineStatus {
                name: "commit".to_string(),
                status: st.to_string(),
                description: None,
                target_url: None,
                updated_at: None,
            }]);
        }
        return Ok(Vec::new());
    }

    let is_root_success = root_state == "success";

    let pipelines = parsed
        .statuses
        .into_iter()
        .map(|s| {
            let is_skipped_or_blocked = s
                .description
                .as_deref()
                .map(crate::catalog::is_skipped_or_cancelled_description)
                .unwrap_or(false);

            let status_lower = s.status.to_ascii_lowercase();
            let st = if is_skipped_or_blocked
                || (is_root_success
                    && (status_lower == "waiting"
                        || status_lower == "pending"
                        || status_lower == "blocked"))
            {
                "skipped".to_string()
            } else {
                match status_lower.as_str() {
                    "success" => "success".to_string(),
                    "failure" | "error" => "failure".to_string(),
                    "pending" | "running" => "pending".to_string(),
                    "waiting" | "queued" => "waiting".to_string(),
                    "blocked" => "blocked".to_string(),
                    other => other.to_string(),
                }
            };
            crate::catalog::CiPipelineStatus {
                name: if s.context.is_empty() {
                    "pipeline".to_string()
                } else {
                    s.context
                },
                status: st,
                description: s.description,
                target_url: s.target_url,
                updated_at: s.updated_at,
            }
        })
        .collect();

    Ok(pipelines)
}

#[cfg(test)]
mod tls_trust_tests {
    use super::forge_tls_config;
    use ureq::tls::RootCerts;

    #[test]
    fn forge_client_trusts_platform_ca_store() {
        assert!(
            matches!(forge_tls_config().root_certs(), RootCerts::PlatformVerifier),
            "HTTPS to forges must trust the platform CA store (SSL_CERT_FILE/system), not only webpki roots"
        );
    }
}
