//! Migration notice stub for removed legacy `cccp repo new` / `cccp repo init`.
//! Repository creation belongs to `gossnab new`; this subcommand fails fast until v4.0.0.

use crate::cultural::Theme;
use std::path::PathBuf;

pub const DEFAULT_LANGUAGES: &str = "shell";
pub const DEFAULT_LICENSE: &str = "GPL-3.0";

/// Options captured by `cccp repo init` / `cccp repo new` to suggest the `gossnab new` equivalent.
#[derive(Debug, Clone)]
pub struct NewrepoOptions {
    pub name: Option<String>,
    pub root: Option<PathBuf>,
    pub desc: Option<String>,
    pub lang: String,
    pub license: String,
    pub profile: String,
    pub git: bool,
    pub hooks: bool,
    pub ci: bool,
    pub sync: bool,
    pub quiet: bool,
}

impl Default for NewrepoOptions {
    fn default() -> Self {
        Self {
            name: None,
            root: None,
            desc: None,
            lang: DEFAULT_LANGUAGES.to_string(),
            license: DEFAULT_LICENSE.to_string(),
            profile: String::new(),
            git: true,
            hooks: true,
            ci: true,
            sync: true,
            quiet: false,
        }
    }
}

/// Formats the equivalent `gossnab new` invocation from legacy `cccp repo new/init` options.
pub fn format_gossnab_migration_command(opts: &NewrepoOptions) -> String {
    let target_name = opts
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            opts.root
                .as_ref()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
        })
        .unwrap_or("<nome>");

    let mut parts = vec![format!("gossnab new {}", target_name)];

    let lang = opts.lang.trim();
    if !lang.is_empty() && lang != DEFAULT_LANGUAGES {
        parts.push(format!("--lang \"{}\"", lang));
    }

    let license = opts.license.trim();
    if !license.is_empty() && license != DEFAULT_LICENSE {
        parts.push(format!("--license \"{}\"", license));
    }

    if let Some(desc) = opts
        .desc
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        parts.push(format!("--desc \"{}\"", desc.replace('"', "\\\"")));
    }

    if !opts.hooks {
        parts.push("--no-hooks".to_string());
    }

    if !opts.sync {
        parts.push("--no-assemble".to_string());
    }

    parts.join(" ")
}

/// Fails fast instructing the user to run `gossnab new`; subcommand slated for removal in v4.0.0.
pub fn cmd_newrepo(opts: NewrepoOptions, _theme: &Theme) -> Result<(), String> {
    let suggested = format_gossnab_migration_command(&opts);
    Err(format!(
        "O comando 'cccp repo new' / 'cccp repo init' foi descontinuado e será removido em definitivo no cccp v4.0.0.\n\
         A criação de novos repositórios no padrão GOST v3 + Lilya agora é responsabilidade exclusiva do Gossnab.\n\n\
         Execute:\n  {}",
        suggested
    ))
}
