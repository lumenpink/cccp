use cccp::profile::{
    assemble_rules_specs, parse_latest_version_from_catalog, read_profile_config,
    write_profile_config, ProfileConfig,
};
use tempfile::tempdir;

#[test]
fn test_read_and_write_profile_toml() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let cfg = ProfileConfig {
        url: "https://lilya.2lp.in".to_string(),
        version: "2.2.0".to_string(),
        languages: vec!["rust".to_string()],
        locales: vec!["pt-br".to_string(), "en".to_string()],
    };

    write_profile_config(root, &cfg).expect("write profile.toml");

    assert!(
        root.join(".gost/profile.toml").is_file(),
        ".gost/profile.toml must be written as SSOT"
    );
    assert!(
        !root.join(".rules/profile.toml").exists(),
        ".rules/profile.toml must NOT be created"
    );

    let read_back = read_profile_config(root).expect("read profile.toml");
    assert_eq!(read_back.url, "https://lilya.2lp.in");
    assert_eq!(read_back.version, "2.2.0");
    assert_eq!(read_back.languages, vec!["rust".to_string()]);
    assert_eq!(
        read_back.locales,
        vec!["pt-br".to_string(), "en".to_string()]
    );
}

#[test]
fn test_resolve_version_from_versions_json() {
    let sample_json = r#"{
        "standard": "lilya",
        "tier": "operational",
        "latest": "2.2.0",
        "versions": ["2.2.0", "2.1.0", "2.0.0"]
    }"#;

    let latest = parse_latest_version_from_catalog(sample_json).expect("parse versions.json");
    assert_eq!(latest, "2.2.0");
}

#[test]
fn test_assemble_rules_into_dot_gost() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let cfg = ProfileConfig {
        url: "https://lilya.2lp.in".to_string(),
        version: "2.2.0".to_string(),
        languages: vec!["rust".to_string()],
        locales: vec![],
    };
    write_profile_config(root, &cfg).unwrap();

    // Assemble specifications
    let assembled = assemble_rules_specs(root).expect("assemble rules");
    assert!(!assembled.is_empty());

    let gost_dir = root.join(".gost");
    assert!(
        gost_dir.join("rules.toml").is_file(),
        "rules.toml must exist in .gost/"
    );

    // Must NOT generate legacy .rules/ or legacy files
    assert!(
        !root.join(".rules").exists(),
        ".rules directory must NOT be created for GOST v3"
    );
    assert!(
        !gost_dir.join("rules.json").exists(),
        "rules.json must NOT be generated"
    );
    assert!(
        !gost_dir.join("PROFILE.md").exists(),
        "PROFILE.md must NOT be generated"
    );
}

#[test]
fn test_mutation_catalog_invalid_payload_returns_none() {
    let invalid_json = r#"{"invalid": "schema"}"#;
    assert!(parse_latest_version_from_catalog(invalid_json).is_none());
}

#[test]
fn test_mutation_missing_profile_config_returns_not_found() {
    let dir = tempdir().unwrap();
    assert!(read_profile_config(dir.path()).is_err());
}

#[test]
fn test_mutation_build_canonical_rules_urls_clean_slashes() {
    let (md, toml) =
        cccp::profile::build_canonical_rules_urls("https://example.org/rules///", "3.0.0");
    assert_eq!(md, "https://example.org/rules/3.0.0/RULES.md");
    assert_eq!(toml, "https://example.org/rules/3.0.0/RULES.toml");
}
