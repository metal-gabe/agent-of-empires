//! xtask: development tasks for agent-of-empires.

use clap::{CommandFactory, Parser, Subcommand};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[derive(Parser)]
#[command(name = "xtask")]
#[command(about = "Development tasks for agent-of-empires")]
struct Xtask {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate CLI documentation from clap definitions
    GenDocs,
    /// Generate the published `_meta.aoe` JSON Schema from the Rust types
    GenMetaSchema,
    /// Check that contrib skill files reference valid CLI commands
    CheckSkill,
}

fn main() {
    let args = Xtask::parse();
    match args.command {
        Commands::GenDocs => generate_cli_docs(),
        Commands::GenMetaSchema => generate_meta_schema(),
        Commands::CheckSkill => check_skill(),
    }
}

fn generate_cli_docs() {
    let markdown =
        strip_empty_subcommands(&clap_markdown::help_markdown::<agent_of_empires::cli::Cli>());

    let docs_dir = Path::new("docs/cli");
    fs::create_dir_all(docs_dir).expect("Failed to create docs/cli directory");

    let output_path = docs_dir.join("reference.md");
    fs::write(&output_path, markdown).expect("Failed to write CLI reference");

    println!("Generated CLI documentation at {}", output_path.display());
}

/// clap-markdown prints the heading even when every child is hidden.
fn strip_empty_subcommands(markdown: &str) -> String {
    let lines: Vec<&str> = markdown.lines().collect();
    let mut out = Vec::with_capacity(lines.len());
    for (i, line) in lines.iter().enumerate() {
        if *line == "###### **Subcommands:**" {
            let next = lines[i + 1..].iter().find(|l| !l.trim().is_empty());
            if !next.is_some_and(|l| l.starts_with("* ")) {
                continue;
            }
        }
        out.push(*line);
    }
    let mut joined = out.join("\n");
    if markdown.ends_with('\n') {
        joined.push('\n');
    }
    joined
}

const META_SCHEMA_PATH: &str = "assets/aoe-meta-v3.schema.json";

fn generate_meta_schema() {
    fs::write(
        META_SCHEMA_PATH,
        agent_of_empires::acp::aoe_meta::schema_json(),
    )
    .expect("Failed to write the _meta.aoe schema");
    println!("Generated _meta.aoe schema at {META_SCHEMA_PATH}");
}

#[derive(Default)]
struct CliTree {
    commands: BTreeSet<String>,
    parents: BTreeSet<String>,
    aliases: BTreeSet<String>,
}

impl CliTree {
    fn from_command(cmd: &clap::Command) -> Self {
        let mut tree = Self::default();
        tree.walk(cmd, "", false);
        tree
    }

    /// Walks every spelling of each command so `<alias> <sub>` resolves; any alias segment
    /// keeps the path out of the advisory.
    fn walk(&mut self, cmd: &clap::Command, prefix: &str, aliased: bool) {
        for sub in cmd.get_subcommands() {
            if sub.get_name() == "help" {
                continue;
            }
            let join = |name: &str| {
                if prefix.is_empty() {
                    name.to_string()
                } else {
                    format!("{prefix} {name}")
                }
            };
            let spellings = std::iter::once((sub.get_name(), false))
                .chain(sub.get_all_aliases().map(|alias| (alias, true)));
            for (name, is_alias) in spellings {
                let path = join(name);
                let aliased = aliased || is_alias;
                if sub.has_subcommands() {
                    self.parents.insert(path.clone());
                }
                if aliased {
                    self.aliases.insert(path.clone());
                } else {
                    self.commands.insert(path.clone());
                }
                self.walk(sub, &path, aliased);
            }
        }
    }

    fn is_known(&self, path: &str) -> bool {
        self.commands.contains(path) || self.aliases.contains(path)
    }
}

/// Fenced code and inline backtick spans only; spans are line-local.
fn code_spans(content: &str) -> Vec<&str> {
    // A `json` or `text` fence is data, and `#` truncation would misread a payload.
    fn is_shell_fence(info: &str) -> bool {
        matches!(
            info.trim(),
            "" | "sh" | "bash" | "shell" | "zsh" | "console" | "shell-session"
        )
    }

    let mut spans = Vec::new();
    // Tracks "inside" separately from "is shell" so a data fence's close cannot open a shell one.
    let mut fence: Option<bool> = None;
    for line in content.lines() {
        if let Some(info) = line.trim_start().strip_prefix("```") {
            fence = match fence {
                Some(_) => None,
                None => Some(is_shell_fence(info)),
            };
            continue;
        }
        if let Some(is_shell) = fence {
            if !is_shell {
                continue;
            }
            // `#` starts a shell comment; dropping the tail can only under-check.
            spans.push(line.split('#').next().unwrap_or(line));
            continue;
        }
        let parts: Vec<&str> = line.split('`').collect();
        if parts.len() % 2 == 1 {
            spans.extend(parts.iter().skip(1).step_by(2));
        }
    }
    spans
}

fn read_invocations(content: &str) -> Vec<Vec<String>> {
    let re = regex::Regex::new(r"\baoe[ \t]+([a-z][a-z0-9 \t-]*)").unwrap();
    let mut invocations = Vec::new();
    for span in code_spans(content) {
        for cap in re.captures_iter(span) {
            let words: Vec<String> = cap[1]
                .split_whitespace()
                // A leading `-` is a flag, not a subcommand.
                .take_while(|w| {
                    !w.starts_with('-') && w.chars().all(|c| c.is_ascii_lowercase() || c == '-')
                })
                .map(str::to_string)
                .collect();
            if !words.is_empty() {
                invocations.push(words);
            }
        }
    }
    invocations
}

/// `Ok(Some(path))` credits a canonical command, `Ok(None)` an alias or bare prefix, and
/// `Err` is text to report as nonexistent.
fn resolve_invocation(words: &[String], cli: &CliTree) -> Result<Option<String>, String> {
    let mut resolved: Option<(String, usize)> = None;
    let mut path = String::new();
    for (index, word) in words.iter().enumerate() {
        if path.is_empty() {
            path = word.clone();
        } else {
            path = format!("{path} {word}");
        }
        if cli.is_known(&path) {
            resolved = Some((path.clone(), index + 1));
        }
    }

    let Some((resolved, consumed)) = resolved else {
        return Err(words[0].clone());
    };
    if cli.parents.contains(&resolved) {
        if let Some(next) = words.get(consumed) {
            return Err(format!("{resolved} {next}"));
        }
    }
    Ok(cli.commands.contains(&resolved).then_some(resolved))
}

fn check_invocations(content: &str, cli: &CliTree) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut referenced = BTreeSet::new();
    let mut unknown = BTreeSet::new();
    for words in read_invocations(content) {
        match resolve_invocation(&words, cli) {
            Ok(Some(path)) => {
                referenced.insert(path);
            }
            Ok(None) => {}
            Err(bad) => {
                unknown.insert(bad);
            }
        }
    }
    (referenced, unknown)
}

enum VersionRule {
    /// clawhub manages the version via `_meta.json`, so a static field would go stale.
    Forbidden,
    /// The Hermes Skills Hub requires a top-level `version:` field.
    Required,
}

fn check_skill() {
    let skills = [
        ("contrib/openclaw-skill/SKILL.md", VersionRule::Forbidden),
        ("contrib/hermes-skill/SKILL.md", VersionRule::Required),
    ];

    let cli = CliTree::from_command(&agent_of_empires::cli::Cli::command());

    let mut has_error = false;
    let mut referenced: BTreeSet<String> = BTreeSet::new();

    for (path_str, version_rule) in &skills {
        let skill_path = Path::new(path_str);
        if !skill_path.exists() {
            eprintln!("Skill file not found: {}", skill_path.display());
            has_error = true;
            continue;
        }

        let content = fs::read_to_string(skill_path).expect("Failed to read SKILL.md");

        if check_skill_file(path_str, &content, version_rule, &cli, &mut referenced) {
            has_error = true;
        }
    }

    let mut missing_from_skill = Vec::new();
    for cli_cmd in &cli.commands {
        let mentioned = referenced.iter().any(|s| {
            s == cli_cmd
                || cli_cmd.starts_with(&format!("{} ", s))
                || s.starts_with(&format!("{} ", cli_cmd))
        });
        if !mentioned {
            missing_from_skill.push(cli_cmd.clone());
        }
    }

    if !missing_from_skill.is_empty() {
        println!("Advisory: CLI commands not referenced in any skill file:");
        for cmd in &missing_from_skill {
            println!("  aoe {}", cmd);
        }
    }

    if has_error {
        std::process::exit(1);
    }

    println!("Skill check passed.");
}

fn check_skill_file(
    path_str: &str,
    content: &str,
    version_rule: &VersionRule,
    cli: &CliTree,
    referenced: &mut BTreeSet<String>,
) -> bool {
    let mut has_error = false;

    let has_version = content
        .strip_prefix("---\n")
        .and_then(|s| s.split_once("\n---"))
        .is_some_and(|(frontmatter, _)| {
            frontmatter.lines().any(|line| line.starts_with("version:"))
        });

    match version_rule {
        VersionRule::Forbidden if has_version => {
            eprintln!(
                "ERROR: {} frontmatter must not contain a top-level `version:` field; \
                 clawhub's _meta.json is the source of truth",
                path_str
            );
            has_error = true;
        }
        VersionRule::Required if !has_version => {
            eprintln!(
                "ERROR: {} frontmatter must contain a top-level `version:` field; \
                 the Hermes Skills Hub requires it",
                path_str
            );
            has_error = true;
        }
        _ => {}
    }

    let (found, unknown) = check_invocations(content, cli);
    for bad in unknown {
        eprintln!("ERROR: {path_str} references command 'aoe {bad}' which does not exist in CLI");
        has_error = true;
    }

    referenced.extend(found);
    has_error
}
