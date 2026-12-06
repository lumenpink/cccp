//! CCCP - Conventional Commits Compliance Program
//! Main binary entry point.

use cccp::cli::{self, Cli, Commands};
use cccp::config;
use cccp::cultural::{self, Theme};
use clap::{CommandFactory, Parser};
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let args = Cli::parse();
    let theme = Theme::init(args.no_color);

    // Directory override (-C / --dir)
    if let Some(ref target_dir) = args.dir {
        if let Err(err) = std::env::set_current_dir(target_dir) {
            eprintln!(
                "{}: Failed to change directory to '{}': {}",
                theme.red_bold("Error"),
                target_dir.display(),
                err
            );
            return ExitCode::FAILURE;
        }
    }

    let config = config::Config::load_hierarchical(None);
    cccp::i18n::init(args.lang.as_deref(), &config);

    if let Ok(current_dir) = std::env::current_dir() {
        let _ = cccp::update::check_hook_version(&current_dir);
    }

    match args.command {
        Some(Commands::Start(start_args)) => {
            cccp::ddtdd::handle_start(&start_args, args.dir.as_deref(), &theme)
        }
        Some(Commands::Close(close_args)) => {
            cccp::ddtdd::handle_close(&close_args, args.dir.as_deref(), &theme)
        }
        Some(Commands::Mutate(mutate_args)) => {
            cccp::hygiene::handle_mutate(&mutate_args, args.dir.as_deref(), &theme)
        }
        Some(Commands::Hygiene(hygiene_args)) => {
            cccp::hygiene::handle_hygiene(&hygiene_args, args.dir.as_deref(), &theme)
        }
        Some(Commands::Fix(fix_args)) => {
            let h_args = cccp::cli::HygieneArgs {
                fix: true,
                lang: fix_args.lang,
            };
            cccp::hygiene::handle_hygiene(&h_args, args.dir.as_deref(), &theme)
        }
        Some(Commands::Commit(cz)) => {
            if cz.summary.is_some() || cz.message.is_some() {
                if let Some(code) = cccp::ddtdd::handle_commit(&cz, args.dir.as_deref(), &theme) {
                    return code;
                }
            }
            if args.verbose > 0 {
                eprintln!("[cccp] Running interactive commit wizard...");
            }
            let composed = match cccp::cz::compose_commit(&cz, &config, &theme) {
                Ok(c) => c,
                Err(err) => {
                    eprintln!("{}: {}", theme.red_bold("Error"), err);
                    return ExitCode::FAILURE;
                }
            };

            let commit_opts = cccp::commit_exec::CommitOptions {
                all: cz.all,
                sign: cz.sign,
                no_sign: cz.no_sign,
                dry_run: cz.dry_run,
                force: cz.force,
                dir: args.dir.clone(),
            };

            match cccp::commit_exec::execute_commit(
                &composed.formatted_message,
                &commit_opts,
                &theme,
            ) {
                Ok(0) => ExitCode::SUCCESS,
                Ok(code) => ExitCode::from(code as u8),
                Err(err) => {
                    eprintln!("{}: {}", theme.red_bold("Error"), err);
                    ExitCode::FAILURE
                }
            }
        }
        Some(Commands::Lint(lint)) => {
            if args.verbose > 0 {
                eprintln!("[cccp] Running commit message linter...");
            }
            if let Some(ref msg) = lint.message {
                let res = cccp::lint::lint_commit_message(msg, &config, lint.strict);
                if res.is_valid {
                    println!(
                        "{} Commit message compliant with Conventional Commits 1.0.0 (Party Line Compliant)",
                        theme.green("✓")
                    );
                    for w in res.warnings {
                        println!("  {} {}", theme.yellow("Warning:"), w);
                    }
                    ExitCode::SUCCESS
                } else {
                    println!(
                        "{} Commit message rejected (Ideological Deviation):",
                        theme.red_bold("✗")
                    );
                    for err in res.errors {
                        println!("  {} {}", theme.red("•"), err);
                    }
                    for w in res.warnings {
                        println!("  {} {}", theme.yellow("Warning:"), w);
                    }
                    println!(
                        "{}",
                        theme.red_bold(
                            "Directive: Order No. 227 - Not One Step Back from Clean Commits!"
                        )
                    );
                    ExitCode::FAILURE
                }
            } else if let Some(ref file) = lint.file {
                match cccp::lint::lint_commit_file(file, &config, lint.strict) {
                    Ok(res) => {
                        if res.is_valid {
                            println!(
                                "{} Commit message file '{}' compliant with Conventional Commits 1.0.0 (Party Line Compliant)",
                                theme.green("✓"),
                                file.display()
                            );
                            for w in res.warnings {
                                println!("  {} {}", theme.yellow("Warning:"), w);
                            }
                            ExitCode::SUCCESS
                        } else {
                            println!(
                                "{} Commit message file '{}' rejected (Ideological Deviation):",
                                theme.red_bold("✗"),
                                file.display()
                            );
                            for err in res.errors {
                                println!("  {} {}", theme.red("•"), err);
                            }
                            for w in res.warnings {
                                println!("  {} {}", theme.yellow("Warning:"), w);
                            }
                            println!(
                                "{}",
                                theme.red_bold(
                                    "Directive: Order No. 227 - Not One Step Back from Clean Commits!"
                                )
                            );
                            ExitCode::FAILURE
                        }
                    }
                    Err(e) => {
                        eprintln!("{}: {}", theme.red_bold("Error"), e);
                        ExitCode::FAILURE
                    }
                }
            } else {
                let repo = match cccp::git::GitRepo::open(args.dir.as_deref()) {
                    Ok(r) => r,
                    Err(e) => {
                        eprintln!("{}: {}", theme.red_bold("Error"), e);
                        return ExitCode::FAILURE;
                    }
                };

                let range_label = lint.range.as_deref().unwrap_or("HEAD (recent commits)");
                println!(
                    "{}",
                    theme.bold("========================================================")
                );
                println!(
                    "{}",
                    theme.bold(" ★ CCCP Party Line Compliance (Commit Linting) ★")
                );
                println!(
                    "{}",
                    theme.bold("========================================================")
                );
                println!("Inspected Range: {}", range_label);

                if repo.commits_since_tag.is_empty() {
                    println!("Result: 0 commits found in range to inspect.");
                    println!("{} Status: All clear for the State Plan.", theme.green("✓"));
                    println!(
                        "{}",
                        theme.bold("========================================================")
                    );
                    return ExitCode::SUCCESS;
                }

                println!(
                    "{}",
                    theme.dim("────────────────────────────────────────────────────────")
                );

                let mut passed_count = 0;
                let mut failed_count = 0;

                for commit in &repo.commits_since_tag {
                    let res =
                        cccp::lint::lint_commit_message(&commit.message, &config, lint.strict);
                    if res.is_valid {
                        passed_count += 1;
                        println!(
                            "  {} [{}] {}",
                            theme.green("✓"),
                            commit.short_id,
                            commit.summary
                        );
                    } else {
                        failed_count += 1;
                        println!(
                            "  {} [{}] {}",
                            theme.red_bold("✗"),
                            commit.short_id,
                            commit.summary
                        );
                        for err in res.errors {
                            println!("    ↳ {}", theme.red(&err));
                        }
                    }
                }

                println!(
                    "{}",
                    theme.bold("========================================================")
                );
                println!(
                    "Inspection Summary: {} inspected, {} compliant, {} ideological deviations.",
                    repo.commits_since_tag.len(),
                    theme.green(&passed_count.to_string()),
                    if failed_count > 0 {
                        theme.red_bold(&failed_count.to_string())
                    } else {
                        theme.green("0")
                    }
                );

                if failed_count > 0 {
                    println!(
                        "{}",
                        theme.red_bold(
                            "Directive: Order No. 227 - Not One Step Back from Clean Commits!"
                        )
                    );
                    println!(
                        "{}",
                        theme.red(
                            "FAILED: Non-compliant commits detected. Correct history before merge."
                        )
                    );
                    println!(
                        "{}",
                        theme.bold("========================================================")
                    );
                    ExitCode::FAILURE
                } else {
                    println!(
                        "{}",
                        theme.green("PASSED: Full ideological compliance verified. Glory to the collective!")
                    );
                    println!(
                        "{}",
                        theme.bold("========================================================")
                    );
                    ExitCode::SUCCESS
                }
            }
        }
        Some(Commands::Version(ver_args)) => {
            let cccp_version = env!("CCCP_CANONICAL_VERSION");
            let repo_dir = args.dir.as_deref().unwrap_or(std::path::Path::new("."));
            let gost_str =
                cccp::catalog::extract_gost_version(repo_dir).unwrap_or_else(|| "none".to_string());
            let repo_version_file = repo_dir.join("VERSION");
            let proj_version = if repo_version_file.is_file() {
                std::fs::read_to_string(&repo_version_file)
                    .ok()
                    .map(|s| s.trim().to_string())
            } else {
                None
            };

            if ver_args.format == "json" {
                println!(
                    "{}",
                    serde_json::json!({
                        "cccp": cccp_version,
                        "gost": gost_str,
                        "project": proj_version,
                    })
                );
            } else {
                println!(
                    "{} CCCP v{}",
                    theme.gold_bold("★"),
                    theme.bold(cccp_version)
                );
                println!("  • GOST Specification: {}", theme.cyan(&gost_str));
                if let Some(pv) = proj_version {
                    println!("  • Project Version:    {}", theme.green(&pv));
                }
            }
            ExitCode::SUCCESS
        }
        Some(Commands::GenVersion(semver)) => {
            if args.verbose > 0 {
                eprintln!("[cccp] Calculating predictive Semantic Version...");
            }
            let repo = match cccp::git::GitRepo::open(args.dir.as_deref()) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("{}: {}", theme.red_bold("Error"), e);
                    return ExitCode::FAILURE;
                }
            };
            let no_v = config.no_v;
            let predicted = match cccp::semver_calc::calculate_version(
                &repo,
                &config.default_base_version,
                no_v,
                semver.bump,
            ) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("{}: {}", theme.red_bold("Error"), e);
                    return ExitCode::FAILURE;
                }
            };

            if semver.write {
                let write_val = if predicted.is_release {
                    &predicted.target_version
                } else {
                    &predicted.dev_version
                };
                if let Err(e) = cccp::semver_calc::write_version_file(&repo.root_dir, write_val) {
                    eprintln!(
                        "{}: Failed to write VERSION file: {}",
                        theme.red_bold("Error"),
                        e
                    );
                    return ExitCode::FAILURE;
                }
                println!("Version information written to VERSION file: {}", write_val);
            }

            match semver.format {
                cli::VersionFormat::Clean => println!("{}", predicted.target_version),
                cli::VersionFormat::Dev => println!("{}", predicted.dev_version),
                cli::VersionFormat::Tag => println!("{}", predicted.tag),
                cli::VersionFormat::Json => {
                    let json = serde_json::to_string_pretty(&predicted).unwrap_or_else(|_| {
                        format!(r#"{{"version":"{}"}}"#, predicted.target_version)
                    });
                    println!("{}", json);
                }
            }
            ExitCode::SUCCESS
        }
        Some(Commands::Hook(hook)) => {
            if hook.install || hook.uninstall {
                let repo = match cccp::git::GitRepo::open(args.dir.as_deref()) {
                    Ok(r) => r,
                    Err(e) => {
                        eprintln!("{}: {}", theme.red_bold("Error"), e);
                        return ExitCode::FAILURE;
                    }
                };
                let install_opts = cli::InstallArgs {
                    force: hook.force,
                    hook_dir: hook.hook_dir.clone(),
                    uninstall: hook.uninstall,
                };
                if let Err(e) = cccp::hooks_install::handle_install(&install_opts, &repo, &theme) {
                    eprintln!("{}: {}", theme.red_bold("Error"), e);
                    ExitCode::FAILURE
                } else {
                    ExitCode::SUCCESS
                }
            } else if let Some(ref sub) = hook.hook {
                match sub {
                    cli::HookSubcommands::PreCommit => {
                        let repo = match cccp::git::GitRepo::open(args.dir.as_deref()) {
                            Ok(r) => r,
                            Err(e) => {
                                eprintln!("{}: {}", theme.red_bold("Error"), e);
                                return ExitCode::FAILURE;
                            }
                        };
                        match cccp::hook_runner::run_pre_commit(&repo, &theme, args.verbose) {
                            Ok(0) => ExitCode::SUCCESS,
                            Ok(code) => ExitCode::from(code as u8),
                            Err(e) => {
                                eprintln!("{}: {}", theme.red_bold("Error"), e);
                                ExitCode::FAILURE
                            }
                        }
                    }
                    cli::HookSubcommands::CommitMsg {
                        file,
                        source: _,
                        sha: _,
                    } => {
                        match cccp::hook_runner::run_commit_msg(file, &config, &theme, args.verbose)
                        {
                            Ok(0) => ExitCode::SUCCESS,
                            Ok(code) => ExitCode::from(code as u8),
                            Err(e) => {
                                eprintln!("{}: {}", theme.red_bold("Error"), e);
                                ExitCode::FAILURE
                            }
                        }
                    }
                    cli::HookSubcommands::PrePush { remote, url } => {
                        let repo = match cccp::git::GitRepo::open(args.dir.as_deref()) {
                            Ok(r) => r,
                            Err(e) => {
                                eprintln!("{}: {}", theme.red_bold("Error"), e);
                                return ExitCode::FAILURE;
                            }
                        };
                        match cccp::hook_runner::run_pre_push(
                            remote.as_deref(),
                            url.as_deref(),
                            None,
                            &repo,
                            &config,
                            &theme,
                            args.verbose,
                        ) {
                            Ok(0) => ExitCode::SUCCESS,
                            Ok(code) => ExitCode::from(code as u8),
                            Err(e) => {
                                eprintln!("{}: {}", theme.red_bold("Error"), e);
                                ExitCode::FAILURE
                            }
                        }
                    }
                    cli::HookSubcommands::PostCommit => {
                        match cccp::hook_runner::run_post_commit(&theme, args.verbose) {
                            Ok(0) => ExitCode::SUCCESS,
                            Ok(code) => ExitCode::from(code as u8),
                            Err(e) => {
                                eprintln!("{}: {}", theme.red_bold("Error"), e);
                                ExitCode::FAILURE
                            }
                        }
                    }
                    cli::HookSubcommands::ReferenceTransaction { state } => {
                        match cccp::hook_runner::run_reference_transaction(
                            state.as_deref(),
                            &theme,
                            args.verbose,
                        ) {
                            Ok(0) => ExitCode::SUCCESS,
                            Ok(code) => ExitCode::from(code as u8),
                            Err(e) => {
                                eprintln!("{}: {}", theme.red_bold("Error"), e);
                                ExitCode::FAILURE
                            }
                        }
                    }
                    cli::HookSubcommands::PostMerge { is_squash } => {
                        let repo = match cccp::git::GitRepo::open(args.dir.as_deref()) {
                            Ok(r) => r,
                            Err(e) => {
                                eprintln!("{}: {}", theme.red_bold("Error"), e);
                                return ExitCode::FAILURE;
                            }
                        };
                        match cccp::hook_runner::run_post_merge(
                            is_squash.as_deref(),
                            &repo,
                            &theme,
                            args.verbose,
                        ) {
                            Ok(0) => ExitCode::SUCCESS,
                            Ok(code) => ExitCode::from(code as u8),
                            Err(e) => {
                                eprintln!("{}: {}", theme.red_bold("Error"), e);
                                ExitCode::FAILURE
                            }
                        }
                    }
                }
            } else {
                let repo = match cccp::git::GitRepo::open(args.dir.as_deref()) {
                    Ok(r) => r,
                    Err(e) => {
                        eprintln!("{}: {}", theme.red_bold("Error"), e);
                        return ExitCode::FAILURE;
                    }
                };
                let install_opts = cli::InstallArgs {
                    force: hook.force,
                    hook_dir: hook.hook_dir.clone(),
                    uninstall: false,
                };
                if let Err(e) = cccp::hooks_install::handle_install(&install_opts, &repo, &theme) {
                    eprintln!("{}: {}", theme.red_bold("Error"), e);
                    ExitCode::FAILURE
                } else {
                    ExitCode::SUCCESS
                }
            }
        }
        Some(Commands::Status(status)) => {
            println!(
                "{} CCCP Repository Status (Gosplan State Inspection)",
                theme.red_bold("★")
            );
            match cccp::git::GitRepo::open(args.dir.as_deref()) {
                Ok(repo) => {
                    println!("  Root Directory : {}", repo.root_dir.display());
                    println!(
                        "  Branch         : {}",
                        repo.branch.as_deref().unwrap_or("HEAD (detached)")
                    );
                    println!(
                        "  HEAD Commit    : {} ({})",
                        repo.head_short_id, repo.head_date
                    );
                    if let Some(ref tag) = repo.latest_tag {
                        println!("  Latest SemVer  : {} (tag: {})", tag.version, tag.name);
                    } else {
                        println!(
                            "  Latest SemVer  : None (baseline: {})",
                            config.default_base_version
                        );
                    }
                    println!("  Commits Since  : {}", repo.commits_since_tag.len());
                    println!(
                        "  Working Tree   : {}",
                        if repo.is_dirty {
                            theme.yellow("dirty (uncommitted changes)")
                        } else {
                            theme.green("clean")
                        }
                    );
                    let details = repo.get_status_details();
                    if details.ahead > 0 || details.behind > 0 {
                        println!(
                            "  Remote Parity  : {} commit(s) ahead, {} commit(s) behind",
                            theme.yellow(&details.ahead.to_string()),
                            theme.cyan(&details.behind.to_string())
                        );
                    } else {
                        println!(
                            "  Remote Parity  : {}",
                            theme.green("up to date with tracking branch")
                        );
                    }
                    println!(
                        "  Hooks Status   : pre-commit [{}], pre-push [{}]",
                        if details.pre_commit_active {
                            theme.green("active")
                        } else {
                            theme.yellow("missing")
                        },
                        if details.pre_push_active {
                            theme.green("active")
                        } else {
                            theme.yellow("missing")
                        }
                    );

                    if !details.staged.is_empty()
                        || !details.unstaged.is_empty()
                        || !details.untracked.is_empty()
                    {
                        println!("\n  {}", theme.cyan("📂 Working Tree Modifications:"));
                        if !details.staged.is_empty() {
                            println!(
                                "    {} (staged for next commit):",
                                theme.green("✔ Changes to be committed")
                            );
                            for f in &details.staged {
                                println!("      • {}", theme.green(f));
                            }
                        }
                        if !details.unstaged.is_empty() {
                            println!(
                                "    {} (unstaged modifications):",
                                theme.yellow("⚡ Changes not staged for commit")
                            );
                            for f in &details.unstaged {
                                println!("      • {}", theme.yellow(f));
                            }
                        }
                        if !details.untracked.is_empty() {
                            println!("    {} (untracked files):", theme.dim("? Untracked files"));
                            for f in &details.untracked {
                                println!("      • {}", theme.dim(f));
                            }
                        }
                    }
                    if let Some(ref br) = repo.branch {
                        if let Some((tid, kind, slug)) = cccp::ddtdd::infer_ticket_from_branch(br) {
                            let msgs: Vec<&str> = repo
                                .commits_since_tag
                                .iter()
                                .map(|c| c.summary.as_str())
                                .collect();
                            let phase = cccp::ddtdd::infer_next_phase(&msgs);
                            println!(
                                "\n  {} {}",
                                theme.gold_bold("★ DD-TDD Phase Tracker:"),
                                theme.cyan(&format!("#{} ({}/{})", tid, kind, slug))
                            );
                            println!(
                                "    • Fase Atual : {} ({})",
                                theme.green(&phase.to_string()),
                                phase.description()
                            );
                            let next_cmd = match phase {
                                cccp::ddtdd::DdtddPhase::Ph3 => {
                                    "cccp commit \"especificar doc\" (ph3)"
                                }
                                cccp::ddtdd::DdtddPhase::Ph4 => {
                                    "cccp commit \"adicionar teste vermelho\" (ph4)"
                                }
                                cccp::ddtdd::DdtddPhase::Ph5 => {
                                    "cccp commit \"implementar funcionalidade\" (ph5)"
                                }
                                cccp::ddtdd::DdtddPhase::Ph6 => {
                                    "cccp commit \"refatorar código\" (ph6)"
                                }
                                cccp::ddtdd::DdtddPhase::Ph7 => {
                                    "cccp commit \"eliminar mutantes\" (ph7)"
                                }
                                cccp::ddtdd::DdtddPhase::Ph8 => {
                                    "cccp commit \"portão de qualidade\" (ph8)"
                                }
                                cccp::ddtdd::DdtddPhase::Ph9 => {
                                    "cccp close \"resumo do fechamento\""
                                }
                            };
                            println!("    • Próximo    : {}", theme.yellow(next_cmd));
                        }
                    }
                    if status.detailed {
                        for c in &repo.commits_since_tag {
                            println!("    • {} {}", theme.dim(&c.short_id), c.summary);
                        }
                    }
                }
                Err(err) => {
                    eprintln!("  {}: {}", theme.yellow("Warning"), err);
                }
            }
            ExitCode::SUCCESS
        }
        Some(Commands::Ticket(tickets)) => {
            eprintln!(
                "{}: {}",
                theme.red_bold("Error"),
                cccp::migration::redirect_ticket_command(&tickets)
            );
            ExitCode::FAILURE
        }
        Some(Commands::Sync(sync_args)) => {
            let sync_all = !sync_args.tickets && !sync_args.agents && !sync_args.catalog;
            let start_path = sync_args.dir.as_deref().or(args.dir.as_deref());
            let repo = cccp::git::GitRepo::open(start_path).ok();
            let repo_root = repo.as_ref().map(|r| r.root_dir.as_path()).or(start_path);

            let mut success = true;

            // 1. Sync tickets
            if sync_all || sync_args.tickets {
                if let Some(ref r) = repo {
                    println!("{} Synchronizing forge tickets...", theme.cyan("★"));
                    let tickets_opts = cli::TicketArgs {
                        remote: None,
                        output: None,
                        limit: 50,
                        state: "open".to_string(),
                        action: None,
                    };
                    if let Err(e) = cccp::tickets::sync_tickets(&tickets_opts, r, &config, &theme) {
                        eprintln!("{}: {}", theme.red_bold("Error"), e);
                        success = false;
                    }
                } else {
                    eprintln!(
                        "{}: Cannot sync tickets outside a git repository.",
                        theme.yellow("Warning")
                    );
                }
            }

            // 2. Sync cascading rules profile and specs (.gost/rules.toml / .gost/GOST.md)
            if let Some(root) = repo_root {
                if root.join(".gost/profile.toml").is_file()
                    || root.join(".rules/profile.toml").is_file()
                    || root.join("GOSTVER").is_file()
                {
                    println!(
                        "{} Assembling cascading rules specification (.gost/rules.toml)...",
                        theme.cyan("★")
                    );
                    if let Err(e) = cccp::profile::assemble_rules_specs(root) {
                        eprintln!(
                            "{}: Failed to assemble rules specs: {}",
                            theme.yellow("Warning"),
                            e
                        );
                    }
                }
            }

            // 3. Sync agents (AGENTS.md)
            if sync_all || sync_args.agents {
                println!("{} Synchronizing AGENTS.md directives...", theme.cyan("★"));
                if let Err(e) = cccp::agents::cmd_agent_update(None, None, repo_root, &theme) {
                    eprintln!("{}: {}", theme.red_bold("Error"), e);
                    success = false;
                }
            }

            // 3. Sync catalog (~/src)
            if sync_all || sync_args.catalog {
                println!("{} Synchronizing repository catalog...", theme.cyan("★"));
                let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
                let src_dir = std::path::Path::new(&home).join("src");
                match cccp::catalog::scan_and_add_from_src(&src_dir, Some(&config)) {
                    Ok(res) => {
                        println!(
                            "  Catalog updated: {} added, {} existing.",
                            res.added.len(),
                            res.skipped_existing.len()
                        );
                    }
                    Err(e) => {
                        eprintln!("{}: {}", theme.red_bold("Error"), e);
                        success = false;
                    }
                }
            }

            // 5. Sync catalog ticket counts
            if sync_args.catalog_tickets {
                println!(
                    "{} Synchronizing catalog ticket counts across all repositories...",
                    theme.cyan("★")
                );
                match cccp::catalog::update_catalog_tickets(&[], true, Some(&config)) {
                    Ok(report) => {
                        println!(
                            "  Catalog ticket counts updated for {} repository(ies).",
                            report.updated.len()
                        );
                    }
                    Err(e) => {
                        eprintln!("{}: {}", theme.red_bold("Error"), e);
                        success = false;
                    }
                }
            }

            if success {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Some(Commands::Forge(forges)) => {
            eprintln!(
                "{}: {}",
                theme.red_bold("Error"),
                cccp::migration::redirect_forge_command(&forges)
            );
            ExitCode::FAILURE
        }
        Some(Commands::Soviet(soviet)) => {
            if soviet.comrades {
                print_comrades(&theme, "table");
            } else if soviet.order227 {
                println!("{}", cultural::order_227(&theme));
            } else if soviet.anthem {
                println!("{}", cultural::soviet_anthem(&theme));
            } else if soviet.quote {
                println!("{}", cultural::revolutionary_quote(&theme));
            } else if soviet.plan {
                println!("{}", cultural::gosplan_plan(&theme));
            } else {
                println!("{}", cultural::gosplan_banner(&theme));
            }
            ExitCode::SUCCESS
        }
        Some(Commands::Tag(tag)) => {
            let start_path = args.dir.as_deref().map(std::path::Path::new);
            let repo = cccp::git::GitRepo::open(args.dir.as_deref()).ok();
            let repo_root = repo
                .as_ref()
                .map(|r| r.root_dir.as_path())
                .or(start_path)
                .unwrap_or(std::path::Path::new("."));

            let options = cccp::release::ReleaseTagOptions {
                version: tag.version.clone(),
                title: tag.title.clone(),
                message: tag.message.clone(),
                no_v: tag.no_v,
                sign: tag.sign,
            };

            match cccp::release::execute_release_tag(repo_root, &options) {
                Ok(tag_name) => {
                    println!(
                        "\n{}\n{} Release tag '{}' criada com sucesso e sincronizada com VERSION e CHANGELOG.md.\n\n{}\n  cccp push && cccp push origin {}\n",
                        theme.gold_bold("★ GOSPLAN RELEASE CONCLUÍDA COM SUCESSO ★"),
                        theme.green("✓"),
                        tag_name,
                        theme.cyan("Execute o comando para publicar as alterações no remote:"),
                        tag_name
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{}: {}", theme.red_bold("Erro ao criar release tag"), e);
                    ExitCode::FAILURE
                }
            }
        }
        Some(Commands::Changelog(ch)) => {
            let start_path = args.dir.as_deref().map(std::path::Path::new);
            let repo = cccp::git::GitRepo::open(args.dir.as_deref()).ok();
            let repo_root = repo
                .as_ref()
                .map(|r| r.root_dir.as_path())
                .or(start_path)
                .unwrap_or(std::path::Path::new("."));

            let options = cccp::release::ChangelogOptions {
                output: ch.output.clone(),
                dry_run: ch.dry_run,
                range: ch.range.clone(),
            };

            match cccp::release::cmd_changelog(repo_root, &options, &theme) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("{}: {}", theme.red_bold("Erro ao gerar CHANGELOG"), e);
                    ExitCode::FAILURE
                }
            }
        }
        Some(Commands::Push(push)) => {
            if push.all {
                let entries = cccp::catalog::load_catalog(Some(&config), None);
                let report = cccp::catalog::batch_push_catalog(&entries, push.dry_run, &theme);
                println!(
                    "{}",
                    cccp::catalog::format_batch_push_report(&report, &theme)
                );
                if !report.failed.is_empty() {
                    ExitCode::FAILURE
                } else {
                    ExitCode::SUCCESS
                }
            } else {
                cccp::push::handle_push(&push, args.dir.as_deref(), &theme)
            }
        }
        Some(Commands::Config(cfg)) => {
            if cfg.list {
                println!("{}", theme.bold("★ CCCP Hierarchical Configuration ★"));
                println!("commit_types = {}", config.commit_types.join(", "));
                println!("commit_scopes = {}", config.commit_scopes.join(", "));
                println!("commit_subscopes = {}", config.commit_subscopes.join(", "));
                println!("strict_types = {}", config.strict_types);
                println!("strict_scopes = {}", config.strict_scopes);
                println!("strict_subscopes = {}", config.strict_subscopes);
                println!("allow_any_scope = {}", config.allow_any_scope);
                println!("allow_any_subscope = {}", config.allow_any_subscope);
                println!("disable_subscopes = {}", config.disable_subscopes);
                println!(
                    "disable_multiple_scopes = {}",
                    config.disable_multiple_scopes
                );
                println!("default_base_version = {}", config.default_base_version);
                println!("no_v = {}", config.no_v);
                println!("tickets_file = {}", config.tickets_file);
                println!("agents_md_file = {}", config.agents_md_file);
                if let Some(ref hook) = config.post_push_hook {
                    println!("post_push_hook = {}", hook);
                }
                if !config.post_push_sync.is_empty() {
                    println!("post_push_sync = {}", config.post_push_sync.join(", "));
                }
                println!("ai_provider = {}", config.ai_provider);
                println!("ollama_model = {}", config.ollama_model);
                println!("ollama_host = {}", config.ollama_host);
                println!("ollama_temperature = {}", config.ollama_temperature);
                println!("gemini_model = {}", config.gemini_model);
                println!("gemini_temperature = {}", config.gemini_temperature);
                for (k, v) in &config.extra {
                    println!("{} = {}", k, v);
                }
            } else if let Some(ref key) = cfg.key {
                if key == "disable" {
                    let mut rules = Vec::new();
                    if let Some(ref first) = cfg.value {
                        for part in first.split(',') {
                            let clean = part.trim();
                            if !clean.is_empty() {
                                rules.push(clean.to_string());
                            }
                        }
                    }
                    for extra in &cfg.extra_args {
                        for part in extra.split(',') {
                            let clean = part.trim();
                            if !clean.is_empty() {
                                rules.push(clean.to_string());
                            }
                        }
                    }
                    let root = args
                        .dir
                        .clone()
                        .unwrap_or_else(|| std::path::PathBuf::from("."));
                    if let Err(e) = cccp::lua_rules::disable_rules_in_config(&root, &rules) {
                        eprintln!("{}: {}", theme.red_bold("Erro ao dispensar regras"), e);
                        return ExitCode::FAILURE;
                    } else {
                        println!(
                            "{} {}",
                            theme.green("✔ Regras dispensadas em .gost/config:"),
                            rules.join(", ")
                        );
                        return ExitCode::SUCCESS;
                    }
                } else if key == "enable" {
                    let mut rules = Vec::new();
                    if let Some(ref first) = cfg.value {
                        for part in first.split(',') {
                            let clean = part.trim();
                            if !clean.is_empty() {
                                rules.push(clean.to_string());
                            }
                        }
                    }
                    for extra in &cfg.extra_args {
                        for part in extra.split(',') {
                            let clean = part.trim();
                            if !clean.is_empty() {
                                rules.push(clean.to_string());
                            }
                        }
                    }
                    let root = args
                        .dir
                        .clone()
                        .unwrap_or_else(|| std::path::PathBuf::from("."));
                    if let Err(e) = cccp::lua_rules::enable_rules_in_config(&root, &rules) {
                        eprintln!("{}: {}", theme.red_bold("Erro ao habilitar regras"), e);
                        return ExitCode::FAILURE;
                    } else {
                        println!(
                            "{} {}",
                            theme.green("✔ Regras habilitadas em .gost/config:"),
                            rules.join(", ")
                        );
                        return ExitCode::SUCCESS;
                    }
                }
                if let Some(ref value) = cfg.value {
                    let target_path = if cfg.is_global {
                        config::find_global_config_path().unwrap_or_else(|| {
                            let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
                            std::path::PathBuf::from(home)
                                .join(".config")
                                .join("cccp")
                                .join("config")
                        })
                    } else {
                        std::path::PathBuf::from(".cccprc")
                    };
                    if let Err(e) = config::write_config_key(&target_path, key, value) {
                        eprintln!(
                            "{}: Failed to write config to '{}': {}",
                            theme.red_bold("Error"),
                            target_path.display(),
                            e
                        );
                        return ExitCode::FAILURE;
                    }
                    println!("Saved '{} = {}' into {}", key, value, target_path.display());
                } else {
                    let normalized = key.to_ascii_lowercase().replace('-', "_");
                    match normalized.as_str() {
                        "types" | "commit_types" => println!("{}", config.commit_types.join(", ")),
                        "scopes" | "commit_scopes" => {
                            println!("{}", config.commit_scopes.join(", "))
                        }
                        "strict_types" => println!("{}", config.strict_types),
                        "strict_scopes" => println!("{}", config.strict_scopes),
                        "default_base_version" => println!("{}", config.default_base_version),
                        "no_v" => println!("{}", config.no_v),
                        "ai_provider" | "provider" | "llm_provider" => {
                            println!("{}", config.ai_provider)
                        }
                        "ollama_model" => println!("{}", config.ollama_model),
                        "gemini_model" => println!("{}", config.gemini_model),
                        "ollama_host" | "ollama_url" => println!("{}", config.ollama_host),
                        "ollama_temperature" => println!("{}", config.ollama_temperature),
                        "gemini_temperature" => println!("{}", config.gemini_temperature),
                        "ai_temperature" | "temperature" => {
                            println!("{}", config.ollama_temperature)
                        }
                        _ => {
                            if let Some(v) = config.extra.get(&normalized) {
                                println!("{}", v);
                            } else {
                                eprintln!(
                                    "{}: Configuration key '{}' not set.",
                                    theme.yellow("Warning"),
                                    key
                                );
                            }
                        }
                    }
                }
            } else {
                println!("Use 'cccp config --list' or 'cccp config <key> [value]'");
            }
            ExitCode::SUCCESS
        }
        Some(Commands::Check(gost)) => {
            let start_dir = args
                .dir
                .as_deref()
                .unwrap_or_else(|| std::path::Path::new("."));
            let chosen_lang = gost.lang.as_deref().or(args.lang.as_deref());
            let effective_strict = gost.strict || gost.failures_only;
            let report = cccp::audit::run_gost_audit_full(
                start_dir,
                effective_strict,
                gost.failures_only,
                gost.scope.as_deref(),
                chosen_lang,
                &theme,
            );
            if report.is_success {
                ExitCode::SUCCESS
            } else if gost.force {
                if let Some(ref reason) = gost.reason {
                    println!();
                    println!("{}", theme.yellow("★ APROVAÇÃO FORÇADA (--force) ★"));
                    println!("{}: {}", theme.bold("Justificativa registrada"), reason);
                    ExitCode::SUCCESS
                } else {
                    eprintln!("{}", theme.red_bold("Erro: O uso de --force exige obrigatoriamente uma justificativa formal via --reason '<texto>'."));
                    ExitCode::FAILURE
                }
            } else {
                ExitCode::FAILURE
            }
        }
        Some(Commands::Completion(ref comp)) => {
            if let Some(ref query) = comp.candidates {
                if query == "repos" {
                    let candidates = cccp::completion::get_catalog_candidates(
                        Some(&config),
                        args.dir.as_deref(),
                    );
                    for c in candidates {
                        println!("{}", c);
                    }
                }
                return ExitCode::SUCCESS;
            }

            if let Some(ref action) = comp.action {
                match action {
                    cli::CompletionAction::Install(ref inst) => {
                        let shell = if inst.zsh {
                            clap_complete::Shell::Zsh
                        } else {
                            inst.shell.unwrap_or(clap_complete::Shell::Bash)
                        };
                        let target_path = inst
                            .path
                            .clone()
                            .or_else(|| cccp::completion::detect_rc_path(shell));
                        let Some(rc_path) = target_path else {
                            eprintln!(
                                "{}: Não foi possível determinar o arquivo de configuração para o shell.",
                                theme.red_bold("Erro")
                            );
                            return ExitCode::FAILURE;
                        };
                        match cccp::completion::install_completion_into_file(
                            &rc_path,
                            shell,
                            inst.dry_run,
                        ) {
                            Ok(_) => {
                                if inst.dry_run {
                                    println!(
                                        "{} [DRY-RUN] Script de autocompletion seria injetado em: {}",
                                        theme.yellow("★ [GOSPLAN]"),
                                        rc_path.display()
                                    );
                                } else {
                                    println!(
                                        "{} Autocompletion instalado com sucesso em: {}",
                                        theme.green("✓"),
                                        rc_path.display()
                                    );
                                    println!(
                                        "  Execute 'source {}' ou abra uma nova sessão de terminal.",
                                        rc_path.display()
                                    );
                                }
                                return ExitCode::SUCCESS;
                            }
                            Err(e) => {
                                eprintln!("{}: {}", theme.red_bold("Erro"), e);
                                return ExitCode::FAILURE;
                            }
                        }
                    }
                }
            }

            if let Some(shell) = comp.shell {
                let mut cmd = Cli::command();
                clap_complete::generate(shell, &mut cmd, "cccp", &mut std::io::stdout());
                ExitCode::SUCCESS
            } else {
                eprintln!(
                    "{}: Especifique o shell (ex.: cccp completion bash) ou use 'cccp completion install'.",
                    theme.red_bold("Erro")
                );
                ExitCode::FAILURE
            }
        }
        Some(Commands::Prompt(ref prompt_args)) => {
            if let Some(output) = cccp::prompt::generate_prompt(args.dir.as_deref(), prompt_args) {
                println!("{}", output);
            }
            ExitCode::SUCCESS
        }
        Some(Commands::Repo(catalog_args)) => match catalog_args.action {
            Some(cli::CatalogSubcommands::Assemble {
                repo,
                dry_run,
                auto_commit,
            }) => {
                let entries = cccp::catalog::load_catalog(Some(&config), None);
                if let Some(ref target) = repo {
                    match cccp::catalog::assemble_catalog_repo(
                        &entries,
                        target,
                        dry_run,
                        auto_commit,
                        Some(&config),
                        &theme,
                    ) {
                        Ok(()) => {
                            println!(
                                "{} Especificação GOST montada com sucesso para '{}'.",
                                theme.green("✓"),
                                target
                            );
                            ExitCode::SUCCESS
                        }
                        Err(e) => {
                            eprintln!(
                                "{} Falha ao montar GOST para '{}': {}",
                                theme.red("✗"),
                                target,
                                e
                            );
                            ExitCode::FAILURE
                        }
                    }
                } else {
                    let report = cccp::catalog::batch_assemble_gost(&entries, dry_run, &theme);
                    println!(
                        "{}",
                        cccp::catalog::format_batch_assemble_report(&report, &theme)
                    );
                    if !report.failed.is_empty() {
                        ExitCode::FAILURE
                    } else {
                        ExitCode::SUCCESS
                    }
                }
            }
            Some(cli::CatalogSubcommands::Init(newrepo_args)) => {
                match cccp::newrepo::cmd_newrepo(newrepo_args.into(), &theme) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(e) => {
                        eprintln!("{}: {}", theme.red_bold("Error"), e);
                        ExitCode::FAILURE
                    }
                }
            }
            Some(ref other) => {
                let msg =
                    cccp::migration::redirect_repo_catalog_command(other).unwrap_or_else(|| {
                        cccp::migration::format_gossnab_redirect(
                            "cccp repo",
                            "gossnab catalog list",
                        )
                    });
                eprintln!("{}: {}", theme.red_bold("Error"), msg);
                ExitCode::FAILURE
            }
            None => {
                let msg =
                    cccp::migration::format_gossnab_redirect("cccp repo", "gossnab catalog list");
                eprintln!("{}: {}", theme.red_bold("Error"), msg);
                ExitCode::FAILURE
            }
        },
        Some(Commands::Deps(deps_args)) => match deps_args.action {
            Some(cli::DepsSubcommands::List) => {
                cccp::deps::cmd_deps_list(&theme);
                ExitCode::SUCCESS
            }
            Some(cli::DepsSubcommands::Check { deps }) => {
                match cccp::deps::cmd_deps_check(&deps, &theme) {
                    Ok(true) => ExitCode::SUCCESS,
                    Ok(false) => ExitCode::FAILURE,
                    Err(e) => {
                        eprintln!("{}: {}", theme.red_bold("Error"), e);
                        ExitCode::FAILURE
                    }
                }
            }
            Some(cli::DepsSubcommands::Install { all, deps }) => {
                match cccp::deps::cmd_deps_install(&deps, all, &theme) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(e) => {
                        eprintln!("{}: {}", theme.red_bold("Error"), e);
                        ExitCode::FAILURE
                    }
                }
            }
            None => match cccp::deps::cmd_deps_check(&deps_args.deps, &theme) {
                Ok(true) => ExitCode::SUCCESS,
                Ok(false) => ExitCode::FAILURE,
                Err(e) => {
                    eprintln!("{}: {}", theme.red_bold("Error"), e);
                    ExitCode::FAILURE
                }
            },
        },
        Some(Commands::Agent(agent_args)) => {
            let start_path = args.dir.as_deref().map(std::path::Path::new);
            let repo = cccp::git::GitRepo::open(args.dir.as_deref()).ok();
            let repo_root = repo.as_ref().map(|r| r.root_dir.as_path()).or(start_path);

            match agent_args.action {
                Some(cli::AgentSubcommands::Update) | None => {
                    match cccp::agents::cmd_agent_update(
                        agent_args.url.as_deref(),
                        agent_args.file.as_deref(),
                        repo_root,
                        &theme,
                    ) {
                        Ok(()) => ExitCode::SUCCESS,
                        Err(e) => {
                            eprintln!("{}: {}", theme.red_bold("Error"), e);
                            ExitCode::FAILURE
                        }
                    }
                }
                Some(cli::AgentSubcommands::Check) => {
                    match cccp::agents::cmd_agent_check(
                        agent_args.url.as_deref(),
                        agent_args.file.as_deref(),
                        repo_root,
                        &theme,
                    ) {
                        Ok(true) => ExitCode::SUCCESS,
                        Ok(false) => ExitCode::FAILURE,
                        Err(e) => {
                            eprintln!("{}: {}", theme.red_bold("Error"), e);
                            ExitCode::FAILURE
                        }
                    }
                }
                Some(cli::AgentSubcommands::Set { key, value }) => {
                    match cccp::agents::cmd_agent_set(&key, &value, repo_root) {
                        Ok(()) => ExitCode::SUCCESS,
                        Err(e) => {
                            eprintln!("{}: {}", theme.red_bold("Error"), e);
                            ExitCode::FAILURE
                        }
                    }
                }
                Some(cli::AgentSubcommands::Get { key }) => {
                    match cccp::agents::cmd_agent_get(&key, repo_root) {
                        Ok(()) => ExitCode::SUCCESS,
                        Err(e) => {
                            eprintln!("{}: {}", theme.red_bold("Error"), e);
                            ExitCode::FAILURE
                        }
                    }
                }
                Some(cli::AgentSubcommands::Unset { key }) => {
                    match cccp::agents::cmd_agent_unset(&key, repo_root) {
                        Ok(()) => ExitCode::SUCCESS,
                        Err(e) => {
                            eprintln!("{}: {}", theme.red_bold("Error"), e);
                            ExitCode::FAILURE
                        }
                    }
                }
                Some(cli::AgentSubcommands::Fill) => {
                    match cccp::agents::cmd_agent_fill(
                        agent_args.url.as_deref(),
                        agent_args.file.as_deref(),
                        repo_root,
                        &theme,
                    ) {
                        Ok(()) => ExitCode::SUCCESS,
                        Err(e) => {
                            eprintln!("{}: {}", theme.red_bold("Error"), e);
                            ExitCode::FAILURE
                        }
                    }
                }
            }
        }

        Some(Commands::Update(update_args)) => {
            if update_args.check {
                match cccp::update::cmd_check_update(update_args.channel.as_deref()) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(err) => {
                        eprintln!("{}: {}", theme.red_bold("Error"), err);
                        ExitCode::FAILURE
                    }
                }
            } else {
                match cccp::update::cmd_update(&update_args) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(err) => {
                        eprintln!("{}: {}", theme.red_bold("Error"), err);
                        ExitCode::FAILURE
                    }
                }
            }
        }
        Some(Commands::Merge(merge_args)) => {
            let repo = match cccp::git::GitRepo::open(args.dir.as_deref()) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("{}: {}", theme.red_bold("Error"), e);
                    return ExitCode::FAILURE;
                }
            };

            // Inspect commits that the target branch would introduce
            let branch_rev = format!("HEAD..{}", merge_args.branch);
            let log_output = Command::new("git")
                .args(["log", &branch_rev, "--pretty=format:%B---COMMIT-END---"])
                .current_dir(&repo.root_dir)
                .output();

            let commits_text = match log_output {
                Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).to_string(),
                _ => {
                    eprintln!(
                        "{}: Branch '{}' does not exist or has no commit log relative to HEAD.",
                        theme.red_bold("Merge Lock Rejected"),
                        merge_args.branch
                    );
                    return ExitCode::FAILURE;
                }
            };

            let closing_ids = cccp::hook_runner::extract_closes_ids(&commits_text);
            if closing_ids.is_empty() && !merge_args.force {
                eprintln!(
                    "\n{}\n{}\nBranch '{}' does not contain any commit with canonical closing tag: '(closes #<id>)'.\n\n{}\n{}\n",
                    theme.red_bold("★ GOSPLAN QUALITY CONTROL: MERGE LOCK REJECTED ★"),
                    theme.gold_bold("«НИ ШАГУ НАЗАД!» — Order No. 227 (Strict DD-TDD Phase 9 Compliance)"),
                    merge_args.branch,
                    theme.cyan("Gosplan Directive: Every feature/fix branch MUST contain '(closes #<id>)' in its final commit before merge to main."),
                    theme.dim("If this merge is intentional and administrative, rerun with --force.")
                );
                return ExitCode::FAILURE;
            }

            println!(
                "{} Integrating branch '{}' (verified ticket closing tags: {:?})...",
                theme.cyan("★ [GOSPLAN]"),
                merge_args.branch,
                closing_ids
            );

            let mut git_merge = Command::new("git");
            git_merge.arg("merge");
            if let Some(ref msg) = merge_args.message {
                git_merge.args(["-m", msg]);
            }
            git_merge.arg(&merge_args.branch);
            git_merge.current_dir(&repo.root_dir);

            match git_merge.status() {
                Ok(st) if st.success() => {
                    println!(
                        "{} Branch '{}' merged successfully into current branch.",
                        theme.green("✓"),
                        merge_args.branch
                    );
                    // Automatically reconcile VERSION if diverged (e.g. parallel branches)
                    if let Err(e) = cccp::hook_runner::reconcile_merge_version(&repo, &theme) {
                        eprintln!(
                            "  {} Notice: Could not reconcile VERSION after merge: {}",
                            theme.yellow("!"),
                            e
                        );
                    }
                    // Automatically close tickets if not already closed by post-merge hook
                    if !closing_ids.is_empty() {
                        let comment =
                            "Fechado automaticamente pelo merge no CCCP / GOST DD-TDD Fase 9.";
                        let _ = cccp::tickets::close_tickets(
                            &repo,
                            &closing_ids,
                            Some(comment),
                            &theme,
                        );
                    }
                    ExitCode::SUCCESS
                }
                Ok(st) => {
                    eprintln!(
                        "{}: git merge exited with code {}",
                        theme.red_bold("Error"),
                        st.code().unwrap_or(1)
                    );
                    ExitCode::FAILURE
                }
                Err(e) => {
                    eprintln!(
                        "{}: Failed to invoke git merge: {}",
                        theme.red_bold("Error"),
                        e
                    );
                    ExitCode::FAILURE
                }
            }
        }
        Some(Commands::Profile(cmd)) => {
            let root_dir = match cccp::git::GitRepo::open(args.dir.as_deref()) {
                Ok(r) => r.root_dir,
                Err(_) => match std::env::current_dir() {
                    Ok(d) => d,
                    Err(e) => {
                        eprintln!("{}: {}", theme.red_bold("Error"), e);
                        return ExitCode::FAILURE;
                    }
                },
            };
            match cccp::profile::handle_profile_command(&root_dir, Some(cmd), &theme) {
                Ok(_) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("{}: {}", theme.red_bold("Error"), e);
                    ExitCode::FAILURE
                }
            }
        }
        Some(Commands::Upgrade(ref upgrade_args)) => {
            let root_dir = match cccp::git::GitRepo::open(args.dir.as_deref()) {
                Ok(r) => r.root_dir,
                Err(_) => match std::env::current_dir() {
                    Ok(d) => d,
                    Err(e) => {
                        eprintln!("{}: {}", theme.red_bold("Error"), e);
                        return ExitCode::FAILURE;
                    }
                },
            };
            match cccp::profile::handle_profile_upgrade(&root_dir, upgrade_args, &theme) {
                Ok(_) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("{}: {}", theme.red_bold("Error"), e);
                    ExitCode::FAILURE
                }
            }
        }
        Some(Commands::Epic(ref epic_cmd)) => {
            let repo = match cccp::git::GitRepo::open(args.dir.as_deref()) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("{}: {}", theme.red_bold("Error"), e);
                    return ExitCode::FAILURE;
                }
            };
            let res = match epic_cmd {
                cli::EpicCommand::Start(args) => {
                    cccp::governance::cmd_epic_start(&repo, &args.slug, &theme)
                }
                cli::EpicCommand::List => {
                    cccp::governance::cmd_epic_list(&repo, &theme).map(|_| ())
                }
                cli::EpicCommand::Finish(args) => {
                    cccp::governance::cmd_epic_finish(&repo, &args.slug, &theme)
                }
            };
            match res {
                Ok(_) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("{}: {}", theme.red_bold("Error"), e);
                    ExitCode::FAILURE
                }
            }
        }
        Some(Commands::Inbox(ref inbox_cmd)) => {
            let repo = match cccp::git::GitRepo::open(args.dir.as_deref()) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("{}: {}", theme.red_bold("Error"), e);
                    return ExitCode::FAILURE;
                }
            };
            let res = match inbox_cmd {
                cli::InboxCommand::List => {
                    cccp::governance::cmd_inbox_list(&repo, &theme).map(|_| ())
                }
                cli::InboxCommand::Review(args) => {
                    cccp::governance::cmd_inbox_review(&repo, &args.id, &theme).map(|_| ())
                }
                cli::InboxCommand::Accept(args) => {
                    cccp::governance::cmd_inbox_accept(&repo, &args.id, &theme)
                }
            };
            match res {
                Ok(_) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("{}: {}", theme.red_bold("Error"), e);
                    ExitCode::FAILURE
                }
            }
        }

        Some(Commands::Ci(ref ci_args)) => {
            let root = match cccp::git::GitRepo::open(args.dir.as_deref()) {
                Ok(r) => r.root_dir,
                Err(_) => args.dir.clone().unwrap_or_else(|| {
                    std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."))
                }),
            };
            match &ci_args.action {
                Some(cli::CiSubcommands::PublishArtifacts(pargs)) => {
                    let opts = cccp::ci_pipeline::PublishArtifactsOptions {
                        dist_dir: pargs.dist_dir.clone(),
                        target: pargs.target.clone(),
                        bucket: pargs.bucket.clone(),
                        endpoint: pargs.endpoint.clone(),
                        dry_run: pargs.dry_run,
                    };
                    match cccp::ci_pipeline::publish_artifacts(&root, &opts, &theme) {
                        Ok(_) => ExitCode::SUCCESS,
                        Err(e) => {
                            eprintln!("{}: {}", theme.red_bold("Error"), e);
                            ExitCode::FAILURE
                        }
                    }
                }
                Some(cli::CiSubcommands::DeploySite(dargs)) => {
                    let opts = cccp::ci_pipeline::DeploySiteOptions {
                        source: dargs.source.clone(),
                        branch: dargs.branch.clone(),
                        remote: dargs.remote.clone(),
                        cname: dargs.cname.clone(),
                        dry_run: dargs.dry_run,
                    };
                    match cccp::ci_pipeline::deploy_site(&root, &opts, &theme) {
                        Ok(_) => ExitCode::SUCCESS,
                        Err(e) => {
                            eprintln!("{}: {}", theme.red_bold("Error"), e);
                            ExitCode::FAILURE
                        }
                    }
                }
                Some(cli::CiSubcommands::Status) | None => {
                    cccp::act::run_act_status(&root);
                    ExitCode::SUCCESS
                }
                Some(cli::CiSubcommands::Run { job }) => {
                    match cccp::act::run_act_run(&root, job.as_deref(), &theme, args.verbose) {
                        Ok(_) => ExitCode::SUCCESS,
                        Err(e) => {
                            eprintln!("{}: {}", theme.red_bold("Error"), e);
                            ExitCode::FAILURE
                        }
                    }
                }
                Some(cli::CiSubcommands::Log { follow }) => {
                    match cccp::act::run_act_log(&root, *follow, &theme) {
                        Ok(_) => ExitCode::SUCCESS,
                        Err(e) => {
                            eprintln!("{}: {}", theme.red_bold("Error"), e);
                            ExitCode::FAILURE
                        }
                    }
                }
            }
        }
        Some(Commands::Package(ref pkg_cmd)) => match pkg_cmd {
            cli::PackageCommand::Upload(ref up) => {
                let repo_dir = args
                    .dir
                    .as_deref()
                    .unwrap_or_else(|| std::path::Path::new("."));
                match cccp::package::resolve_package_upload_config(
                    repo_dir,
                    up.app.as_deref(),
                    up.version.as_deref(),
                    up.filename.as_deref(),
                ) {
                    Ok(cfg) => {
                        let target_path = if up.path.is_absolute() {
                            up.path.clone()
                        } else {
                            repo_dir.join(&up.path)
                        };
                        match cccp::package::upload_package(&target_path, &cfg) {
                            Ok(report) => {
                                println!(
                                    "{} Pacote enviado com sucesso: {} ({} bytes)",
                                    theme.green("✓"),
                                    report.filename,
                                    report.size_bytes
                                );
                                println!("  URL: {}", report.url);
                                ExitCode::SUCCESS
                            }
                            Err(e) => {
                                eprintln!("{}: {}", theme.red_bold("Erro no upload de pacote"), e);
                                ExitCode::FAILURE
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("{}: {}", theme.red_bold("Configuração inválida"), e);
                        ExitCode::FAILURE
                    }
                }
            }
        },
        Some(Commands::Divan(ref divan_args)) => {
            eprintln!(
                "{}: {}",
                theme.red_bold("Error"),
                cccp::migration::redirect_divan_command(divan_args)
            );
            ExitCode::FAILURE
        }
        None => {
            let mut cmd = Cli::command();
            let _ = cmd.print_help();
            println!();
            ExitCode::SUCCESS
        }
    }
}

fn print_comrades(theme: &Theme, format: &str) {
    if format == "json" {
        println!(
            r#"[{{ "name": "Lumen Pink", "email": "hi@lumen.pink", "role": "Hero of Socialist Code & Project Architect" }}]"#
        );
    } else {
        println!();
        println!(
            "{}",
            theme.bold("★ CCCP Honorary Stakhanovite Brigade (Comrades of the Revolution) ★")
        );
        println!(
            "{}",
            theme.dim(
                "────────────────────────────────────────────────────────────────────────────"
            )
        );
        println!(
            "  • {} <hi@lumen.pink> — {}",
            theme.gold_bold("Lumen Pink"),
            theme.cyan("Hero of Socialist Code & Project Architect")
        );
        println!(
            "{}",
            theme.dim(
                "────────────────────────────────────────────────────────────────────────────"
            )
        );
        println!("Glory to the workers who maintain clean commits and strict SemVer!");
        println!();
    }
}
