use cccp::cultural::Theme;
use cccp::newrepo::{cmd_newrepo, format_gossnab_migration_command, NewrepoOptions};
use tempfile::tempdir;

#[test]
fn test_cccp_repo_new_fails_fast_without_creating_files() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("legacy-proj");
    let theme = Theme::init(true);

    let opts = NewrepoOptions {
        name: Some("legacy-proj".to_string()),
        root: Some(root.clone()),
        sync: false,
        quiet: true,
        ..NewrepoOptions::default()
    };

    let res = cmd_newrepo(opts, &theme);
    assert!(
        res.is_err(),
        "cccp repo new/init must fail fast and redirect to gossnab new"
    );

    let err = res.unwrap_err();
    assert!(
        err.contains("gossnab new"),
        "Migration notice must mention 'gossnab new': {}",
        err
    );
    assert!(
        err.contains("v4.0.0"),
        "Migration notice must mention permanent removal in v4.0.0: {}",
        err
    );
    assert!(
        !root.exists(),
        "Deprecated cccp repo new/init must create zero files or directories"
    );
}

#[test]
fn test_format_gossnab_migration_command_with_all_options() {
    let opts = NewrepoOptions {
        name: Some("api-rust".to_string()),
        root: None,
        desc: Some("Serviço central".to_string()),
        lang: "rust,shell".to_string(),
        license: "MIT".to_string(),
        profile: "profiles/lumen.md".to_string(),
        git: true,
        hooks: false,
        ci: true,
        sync: false,
        quiet: true,
    };

    let cmd = format_gossnab_migration_command(&opts);
    assert!(cmd.starts_with("gossnab new api-rust"));
    assert!(cmd.contains("--lang \"rust,shell\""));
    assert!(cmd.contains("--license \"MIT\""));
    assert!(cmd.contains("--desc \"Serviço central\""));
    assert!(cmd.contains("--no-hooks"));
    assert!(cmd.contains("--no-assemble"));
}

#[test]
fn test_format_gossnab_migration_command_without_name_uses_placeholder() {
    let opts = NewrepoOptions {
        name: None,
        root: None,
        ..NewrepoOptions::default()
    };

    let cmd = format_gossnab_migration_command(&opts);
    assert!(cmd.starts_with("gossnab new <nome>"));

    let res = cmd_newrepo(opts, &Theme::init(true));
    assert!(res.is_err());
    let err = res.unwrap_err();
    assert!(err.contains("gossnab new <nome>"));
    assert!(err.contains("v4.0.0"));
}
