# CLI Command Reference

> **«БУДЬ НАЧЕКУ И СОБЛЮДАЙ ДИСЦИПЛИНУ!»**  
> *(Be vigilant and maintain discipline!)*

Complete reference guide for all CCCP commands and subcommands:

---

## 1. Primary Commands

### `cccp commit -i` (or `cccp cz`)
Interactive commit wizard that prompts for type, optional scope, subject line, body, and breaking changes. Enforces standard character limits and formatting.

### `cccp status`
Displays the full health inspectorate of your Git repository:
- Current branch and commit status.
- Predictive Semantic Version.
- Installed hooks health and version synchronization.
- Active configuration sources (`.cccprc` / environment).

### `cccp lint [<revision-range>]`
Validates commit messages across branches or pull request ranges:
```bash
# Lint current branch commits against origin/main:
cccp lint origin/main..HEAD

# Lint the last 5 commits:
cccp lint HEAD~5..HEAD
```

### `cccp tag [<version>]`
Calculates next SemVer based on commit signals, finalizes changelog, and creates an annotated Git tag.
Guard (cccp#211, `docs/spec-211-guarda-release-dependencia-dev.md`): before any side effect, a Rust app whose internal dependencies (registry `gambi`) include a prerelease version is refused with `ERR_RELEASE_DEV_DEPENDENCY`, naming the dependency and the suggested topological stabilization order — stabilize the dependency first, then release the app.
Dual publishing (cccp#210, `docs/spec-210-publicacao-dupla-release.md`): with `--publish`, once the tag is sealed the release is published following the Stable-channel plan — always to the Gambi Cargo registry under the internal name, and also to crates.io under the public name declared in `[package.metadata.cccp] public-name`, using a manifest rewritten only in the release artifact copy (the manifest on `main` is never rewritten). Crates declared `internal = true`, or without any declaration, never reach crates.io; there is no beta channel — prereleases live only in the Gambi registry as the automatic dev versions.

### `cccp push [<args>...]`
Runs standard `git push`, triggers the `pre-push` verification, and automatically launches the configured post-push lifecycle.

### `cccp web` (or `cccp diva --web`)
Launches the interactive Gosplan Web Cockpit powered by Comrade Mayak (`mk`) command bridge:
- Visual interactive ticket triage with Diva.
- Repository inspectorate and active tickets table.
- Local authenticated bridge with token protection.

### `cccp check` (or `cccp gost check`)
Executes canonical GOST compliance check against the active repository:
- Validates declared `GOSTVER`, license, SemVer in `VERSION`, root file anatomy, ticket commits traceability, dedicated branch names, and security headers.
- Supports `--strict` to treat advisory checks (`SHOULD`) as failures.
- Colorized Gosplan audit report with `NO_COLOR` support.

### `cccp gost <subcommand>`
Full lifecycle management for GOST technical software standards:
- `cccp gost sync`: Downloads canonical `GOST.md`, `PROFILE.md`, `rules.json`, and selectively language specs listed in `GOST_LANGUAGES` to `.gost/`.
- `cccp gost check`: Audits project conformity against GOST rules.
- `cccp gost upgrade <version>`: Displays migration guide, updates `GOSTVER`, and synchronizes cache.
- `cccp gost init`: Initializes a standard `GOSTVER` file in the project root.

### `cccp serve [dir] [options]`
Unified HTTP server for static sites, dev watcher, and VDNKh demonstration:
- Static mode: autodetects `./site`, `./dist`, `./public` or `./`; prioritizes comrade Mayak (`mk`) with fallback to `python3` and `busybox`.
- Dev mode (`--dev`): hot-reloads builders (`combine.sh`, `cargo build`, `make`), serves dynamic PHP (`php -S`), or launches Node development scripts.
- Demo mode (`--demo`): executes setup/fixtures (`scripts/demo.sh`), healthcheck polling, VDNKh exhibition banner, and auto-launches the browser.
- Network: binds to `0.0.0.0` by default (accessible via LAN/Tailscale) or `--localhost`/`-l` for 127.0.0.1; port auto-increments if occupied.

---

## 2. Shell Autocompletion (`cccp completion`)

CCCP provides native tab-completion for Bash, Zsh, and Fish:

### Bash
```bash
# Add to ~/.bashrc:
eval "$(cccp completion bash)"
```

### Zsh
```bash
# Add to ~/.zshrc (before compinit):
eval "$(cccp completion zsh)"
```

### Fish
```bash
# Save completion script:
cccp completion fish > ~/.config/fish/completions/cccp.fish
```

---

## 3. Cultural Directives (`cccp soviet`)

Displays the legendary Gosplan directive, Order No. 227 banner, and Stakhanovite labor guidelines:

```bash
cccp soviet
```

---

## 4. Multi-Repository Management (`cccp repo`)

Provides unified status overview and inspection across multiple workspaces and repositories, identifying dirty working trees, unpushed commits, and open forge tickets.

```bash
# View general overview across repositories (auto-discovers ~/src or catalog.json)
cccp repo

# Filter only repositories with uncommitted/unstaged changes (dirty)
cccp repo --dirty

# Filter only repositories with unpushed commits
cccp repo --unpushed

# Filter only repositories with open tickets/issues
cccp repo --issues

# Combine filters (e.g. dirty or unpushed work)
cccp repo --dirty --unpushed

# Machine-readable structured JSON output
cccp repo --json

# Specify custom scan directory or catalog file
cccp repo -d /path/to/workspaces
cccp repo -c /path/to/catalog.json
```

---

## 5. Local CI Runner & Pre-Push Gate (`cccp act`)

Prevents pushing commits with failing CI workflows by executing test jobs locally using `act` (Docker-based Actions runner), streaming structured logs to `.git/act-logs/`, and displaying a live terminal spinner.

### Automatic Pre-Push Hook Gate
Triggered automatically during `git push`:
- Detects `.forgejo/workflows/` or `.github/workflows/`
- Executes `act -j test --no-pull` using cached Docker images
- Gracefully degrades (warns and proceeds without blocking) if `act` or Docker is unavailable
- Displays live spinner, step name, and elapsed timer

### CLI Inspection Commands
```bash
# View the most recent act CI gate log
cccp act log

# Tail the log in real time
cccp act log -f

# Manually execute local CI gate for test job (or custom job)
cccp act run
cccp act run -j test

# Inspect runner binary, Docker daemon, and recorded logs
cccp act status
```

### Conscious Bypasses
- `git push --no-verify` (standard Git hook bypass)
- `CCCP_ACT_SKIP=1 git push` (environment variable override)

---

## 6. Dependencies & Toolchain Manager (`cccp deps`)

Centralizes dependency cataloging, version constraints auditing in pure POSIX sh (zero `awk`), and automated acquisition of standalone binaries (`act` via GitHub Releases) and Gosplan ecosystem comrades (`sv`, `kv`, `mk`):

### Subcommands
- `cccp deps list`: Displays the full catalog of external binaries, requirement levels, minimum SemVer constraints, and origins.
- `cccp deps check [deps...]`: Audits whether installed binaries meet minimum version constraints and verifies daemon operational status (`docker info`), reporting `[OK]`, `[DESATUALIZADO]`, `[AUSENTE]`, or `[DAEMON OFF]`.
- `cccp deps install <dep... | --all>`:
  - Automatically resolves host architecture (`x86_64`, `aarch64`, etc.) and installs standalone binaries directly to `~/.local/bin/` without `sudo` (e.g. `act`, `sv`, `kv`, `mk`).
  - Identifies system package manager (`pacman`, `apt`, `dnf`, `apk`, `brew`) for system-level dependencies (`git`, `docker`, etc.) and displays the recommended installation command.

### Examples
```bash
# List all mapped dependencies
cccp deps list

# Audit environment conformity
cccp deps check

# Check specific tools
cccp deps check act docker

# Install act runner or ecosystem comrades
cccp deps install act
cccp deps install --all
```

---

## 7. Ticket Lifecycle & Merge Gate (`cccp ticket close` & `cccp merge`)

Enforces GOST DD-TDD Phase 9 requirements and forge ticket sovereignty:

### `cccp ticket close <ids...> [-m <comment>]`
Closes one or more tickets directly on the remote Git forge (Codeberg, Forgejo, GitHub, GitLab) via the authenticated Forge API:
```bash
# Close ticket #133 with default Gosplan notice:
cccp ticket close 133

# Close multiple tickets with custom resolution comment:
cccp ticket close 133 134 -m "Resolved through canonical GOST integration"
```

### `cccp merge <branch>` — DESATIVADO (cccp#212)
Merge é ato exclusivo da forja (GOST §5.1 cl. 10). O comando recusa com `ERR_MERGE_FORGE_ONLY`, sem alterar estado — inclusive com `--force`: abra ou revise o pull request e faça o merge pelo botão ou pela API da Forgejo. O mesmo vale para `cccp epic finish`; e `cccp inbox accept` recusa quando a branch ativa é a main (fora dela, segue o fluxo local). Spec: `docs/spec-212-merge-exclusivo-da-forja.md`.

