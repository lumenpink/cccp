//! Fast-fail migration notices redirecting duplicated CLI commands to `gossnab` until `cccp v4.0.0`.

use crate::cli::{
    CatalogAliasSubcommands, CatalogSubcommands, DivanArgs, ForgeActions, ForgeArgs, TicketAction,
    TicketArgs,
};

pub fn format_gossnab_redirect(legacy_cmd: &str, gossnab_cmd: &str) -> String {
    format!(
        "O comando '{}' foi migrado para o Gossnab e será removido em definitivo no cccp v4.0.0.\n\
         O cccp permanece focado no papel de Maestro local.\n\n\
         Execute:\n  {}",
        legacy_cmd, gossnab_cmd
    )
}

pub fn redirect_ticket_command(args: &TicketArgs) -> String {
    let suggested = match args.action {
        Some(TicketAction::New {
            ref title,
            ref body,
            ref labels,
            ..
        }) => {
            let mut parts = vec!["gossnab ticket create".to_string()];
            if let Some(t) = title.as_deref().filter(|s| !s.trim().is_empty()) {
                parts.push(format!("--title \"{}\"", t.replace('"', "\\\"")));
            }
            if let Some(b) = body.as_deref().filter(|s| !s.trim().is_empty()) {
                parts.push(format!("--body \"{}\"", b.replace('"', "\\\"")));
            }
            if !labels.is_empty() {
                parts.push(format!("--labels {}", labels.join(",")));
            }
            parts.join(" ")
        }
        Some(TicketAction::List) | None => {
            format!("gossnab ticket list -s {} -l {}", args.state, args.limit)
        }
        Some(TicketAction::Close {
            ref ids,
            ref comment,
        }) => {
            let ids_str = ids
                .iter()
                .map(|id| id.to_string())
                .collect::<Vec<_>>()
                .join(" ");
            let mut cmd = format!("gossnab ticket close {}", ids_str);
            if let Some(c) = comment.as_deref().filter(|s| !s.trim().is_empty()) {
                cmd.push_str(&format!(" --comment \"{}\"", c.replace('"', "\\\"")));
            }
            cmd
        }
        Some(TicketAction::Comment { id, ref message }) => {
            let text = message.as_deref().unwrap_or("<mensagem>");
            format!(
                "gossnab ticket comment {} \"{}\"",
                id,
                text.replace('"', "\\\"")
            )
        }
        Some(TicketAction::Sync {
            ref output, limit, ..
        }) => {
            let mut cmd = format!("gossnab ticket sync -l {}", limit);
            if let Some(p) = output {
                cmd.push_str(&format!(" -o {}", p.display()));
            }
            cmd
        }
        Some(TicketAction::Divan(ref d)) => return redirect_divan_command(d),
    };

    format_gossnab_redirect("cccp ticket", &suggested)
}

pub fn redirect_forge_command(args: &ForgeArgs) -> String {
    let suggested = match args.action {
        Some(ForgeActions::Detect) | None => "gossnab forge detect".to_string(),
        Some(ForgeActions::Issues { ref state }) => {
            format!("gossnab forge issues -s {}", state)
        }
        Some(ForgeActions::Prs { ref state }) => format!("gossnab forge prs -s {}", state),
    };
    format_gossnab_redirect("cccp forge", &suggested)
}

pub fn redirect_divan_command(args: &DivanArgs) -> String {
    let (repo, prompt) = args.resolve_repo_and_prompt();
    let mut parts = vec!["gossnab divan".to_string()];

    if let Some(ref r) = repo {
        parts.push(format!("-r {}", r));
    }
    if args.local {
        parts.push("-l".to_string());
    } else if args.ollama {
        parts.push("-o".to_string());
    } else if args.gemini {
        parts.push("-g".to_string());
    } else if let Some(ref p) = args.provider {
        parts.push(format!("-p {}", p));
    }
    if let Some(ref m) = args.model {
        parts.push(format!("-m {}", m));
    }
    if args.direct {
        parts.push("--direct".to_string());
    }
    if args.dry_run {
        parts.push("--dry-run".to_string());
    }
    if let Some(c) = args.comment {
        parts.push(format!("--comment {}", c));
    }
    if let Some(ref p) = prompt {
        parts.push(format!("\"{}\"", p.replace('"', "\\\"")));
    }

    format_gossnab_redirect("cccp divan", &parts.join(" "))
}

pub fn redirect_repo_catalog_command(action: &CatalogSubcommands) -> Option<String> {
    let (legacy, suggested) = match action {
        CatalogSubcommands::Assemble { .. } | CatalogSubcommands::Init(_) => return None,
        CatalogSubcommands::Add {
            repo,
            name,
            description,
            aliases,
        } => {
            let mut parts = vec![format!("gossnab catalog add {}", repo)];
            if let Some(n) = name {
                parts.push(format!("-n {}", n));
            }
            if let Some(d) = description {
                parts.push(format!("-d \"{}\"", d.replace('"', "\\\"")));
            }
            if !aliases.is_empty() {
                parts.push(format!("-a {}", aliases.join(",")));
            }
            ("cccp repo add", parts.join(" "))
        }
        CatalogSubcommands::AddNew { from_src } => {
            let cmd = match from_src {
                Some(p) => format!("gossnab catalog scan {}", p),
                None => "gossnab catalog scan".to_string(),
            };
            ("cccp repo add-new", cmd)
        }
        CatalogSubcommands::List(filter) => {
            let mut parts = vec!["gossnab catalog list".to_string()];
            if filter.dirty {
                parts.push("--dirty".to_string());
            }
            if filter.unpushed {
                parts.push("--unpushed".to_string());
            }
            if let Some(ref ci) = filter.ci {
                parts.push(format!("--ci {}", ci));
            }
            if let Some(t) = filter.min_tickets {
                parts.push(format!("-t {}", t));
            }
            if filter.reverse {
                parts.push("-r".to_string());
            }
            ("cccp repo list", parts.join(" "))
        }
        CatalogSubcommands::Top(top) => {
            let mut parts = vec![format!("gossnab catalog top -i {}", top.interval)];
            if let Some(ref f) = top.filter {
                parts.push(format!("-f {}", f));
            }
            if let Some(ref s) = top.sort {
                parts.push(format!("-s {}", s));
            }
            ("cccp repo top", parts.join(" "))
        }
        CatalogSubcommands::Alias(alias_args) => {
            let cmd = match &alias_args.action {
                Some(CatalogAliasSubcommands::Add { repo, aliases }) => {
                    format!("gossnab catalog alias add {} {}", repo, aliases.join(" "))
                }
                Some(CatalogAliasSubcommands::Remove { repo, aliases }) => {
                    format!(
                        "gossnab catalog alias remove {} {}",
                        repo,
                        aliases.join(" ")
                    )
                }
                Some(CatalogAliasSubcommands::List { repo }) => match repo {
                    Some(r) => format!("gossnab catalog alias list {}", r),
                    None => "gossnab catalog alias list".to_string(),
                },
                None => match (&alias_args.repo, alias_args.aliases.is_empty()) {
                    (Some(r), false) => format!(
                        "gossnab catalog alias add {} {}",
                        r,
                        alias_args.aliases.join(" ")
                    ),
                    (Some(r), true) => format!("gossnab catalog alias list {}", r),
                    _ => "gossnab catalog alias list".to_string(),
                },
            };
            ("cccp repo alias", cmd)
        }
        CatalogSubcommands::Push { .. } => ("cccp repo push", "gossnab batch push".to_string()),
        CatalogSubcommands::Remove { repo, delete_dir } => {
            let mut cmd = format!("gossnab catalog remove {}", repo);
            if *delete_dir {
                cmd.push_str(" --delete-dir");
            }
            ("cccp repo remove", cmd)
        }
        CatalogSubcommands::UpdateTickets { repos, all } => {
            let mut parts = vec!["gossnab catalog update-tickets".to_string()];
            if *all || repos.is_empty() {
                parts.push("--all".to_string());
            } else {
                parts.extend(repos.iter().cloned());
            }
            ("cccp repo update-tickets", parts.join(" "))
        }
    };

    Some(format_gossnab_redirect(legacy, &suggested))
}
