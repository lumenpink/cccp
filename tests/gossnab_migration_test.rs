use cccp::cli::{
    CatalogAliasArgs, CatalogAliasSubcommands, CatalogFilterArgs, CatalogSubcommands, DivanArgs,
    ForgeActions, ForgeArgs, RepoTopArgs, TicketAction, TicketArgs,
};
use cccp::migration::{
    redirect_divan_command, redirect_forge_command, redirect_repo_catalog_command,
    redirect_ticket_command,
};
use clap::Parser;

#[test]
fn test_redirect_ticket_command_variants_point_to_gossnab() {
    let args = TicketArgs::default();
    let msg_none = redirect_ticket_command(&args);
    assert!(msg_none.contains("gossnab ticket list"));
    assert!(msg_none.contains("v4.0.0"));

    let msg_new = redirect_ticket_command(&TicketArgs {
        action: Some(TicketAction::New {
            title: Some("feat: x".to_string()),
            body: Some("detalhe".to_string()),
            labels: vec![],
            remote: None,
        }),
        ..Default::default()
    });
    assert!(msg_new.contains("gossnab ticket create"));
    assert!(msg_new.contains("--title \"feat: x\""));

    let msg_close = redirect_ticket_command(&TicketArgs {
        action: Some(TicketAction::Close {
            ids: vec![10, 11],
            comment: Some("ok".to_string()),
        }),
        ..Default::default()
    });
    assert!(msg_close.contains("gossnab ticket close 10 11"));
    assert!(msg_close.contains("--comment \"ok\""));

    let msg_comment = redirect_ticket_command(&TicketArgs {
        action: Some(TicketAction::Comment {
            id: 42,
            message: Some("ola".to_string()),
        }),
        ..Default::default()
    });
    assert!(msg_comment.contains("gossnab ticket comment 42 \"ola\""));

    let msg_sync = redirect_ticket_command(&TicketArgs {
        action: Some(TicketAction::Sync {
            remote: None,
            output: None,
            limit: 50,
            state: "open".to_string(),
        }),
        ..Default::default()
    });
    assert!(msg_sync.contains("gossnab ticket sync"));

    let msg_divan = redirect_ticket_command(&TicketArgs {
        action: Some(TicketAction::Divan(DivanArgs {
            target: Some("prompt".to_string()),
            ..Default::default()
        })),
        ..Default::default()
    });
    assert!(msg_divan.contains("gossnab divan"));
}

#[test]
fn test_redirect_forge_and_divan_commands_point_to_gossnab() {
    let detect = redirect_forge_command(&ForgeArgs {
        action: Some(ForgeActions::Detect),
    });
    assert!(detect.contains("gossnab forge detect"));
    assert!(detect.contains("v4.0.0"));

    let issues = redirect_forge_command(&ForgeArgs {
        action: Some(ForgeActions::Issues {
            state: "all".to_string(),
        }),
    });
    assert!(issues.contains("gossnab forge issues -s all"));

    let prs = redirect_forge_command(&ForgeArgs {
        action: Some(ForgeActions::Prs {
            state: "closed".to_string(),
        }),
    });
    assert!(prs.contains("gossnab forge prs -s closed"));

    let divan = cccp::cli::Cli::try_parse_from([
        "cccp",
        "divan",
        "-r",
        "lumen/cccp",
        "--direct",
        "--dry-run",
        "-c",
        "9",
        "corrigir",
    ])
    .unwrap();
    if let Some(cccp::cli::Commands::Divan(d)) = divan.command {
        let msg = redirect_divan_command(&d);
        assert!(msg.contains("gossnab divan"));
        assert!(msg.contains("-r lumen/cccp"));
        assert!(msg.contains("--direct"));
        assert!(msg.contains("--dry-run"));
        assert!(msg.contains("--comment 9"));
        assert!(msg.contains("v4.0.0"));
    } else {
        panic!("Expected Commands::Divan");
    }
}

#[test]
fn test_redirect_repo_catalog_preserves_assemble_and_redirects_others() {
    assert!(
        redirect_repo_catalog_command(&CatalogSubcommands::Assemble {
            repo: None,
            dry_run: false,
            auto_commit: false,
        })
        .is_none(),
        "cccp repo assemble must remain owned by Maestro cccp"
    );

    let list = redirect_repo_catalog_command(&CatalogSubcommands::List(CatalogFilterArgs {
        dirty: true,
        ci: Some("fail".to_string()),
        ..Default::default()
    }))
    .unwrap();
    assert!(list.contains("gossnab catalog list"));
    assert!(list.contains("--dirty"));
    assert!(list.contains("--ci fail"));

    let top = redirect_repo_catalog_command(&CatalogSubcommands::Top(RepoTopArgs {
        interval: 5,
        filter: Some("fail".to_string()),
        sort: Some("status".to_string()),
    }))
    .unwrap();
    assert!(top.contains("gossnab catalog top -i 5 -f fail -s status"));

    let push = redirect_repo_catalog_command(&CatalogSubcommands::Push { dry_run: false }).unwrap();
    assert!(push.contains("gossnab batch push"));

    let add = redirect_repo_catalog_command(&CatalogSubcommands::Add {
        repo: "lumen/demo".to_string(),
        name: None,
        description: None,
        aliases: vec!["d".to_string()],
    })
    .unwrap();
    assert!(add.contains("gossnab catalog add lumen/demo"));

    let alias = redirect_repo_catalog_command(&CatalogSubcommands::Alias(CatalogAliasArgs {
        action: Some(CatalogAliasSubcommands::Add {
            repo: "demo".to_string(),
            aliases: vec!["x".to_string()],
        }),
        repo: None,
        aliases: vec![],
    }))
    .unwrap();
    assert!(alias.contains("gossnab catalog alias add demo x"));

    let rm = redirect_repo_catalog_command(&CatalogSubcommands::Remove {
        repo: "demo".to_string(),
        delete_dir: true,
    })
    .unwrap();
    assert!(rm.contains("gossnab catalog remove demo --delete-dir"));

    let upd = redirect_repo_catalog_command(&CatalogSubcommands::UpdateTickets {
        repos: vec![],
        all: true,
    })
    .unwrap();
    assert!(upd.contains("gossnab catalog update-tickets --all"));
}
