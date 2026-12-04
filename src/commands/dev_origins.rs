//! Next.js dev servers reject cross-origin requests to `/_next/*` unless the
//! origin is listed in `allowedDevOrigins`. Through PM a frontend is always
//! reached from an origin that is not its own `127.0.0.1:<port>`: the
//! `*.localhost` route the dashboard hands out, and the Meshnet host once the
//! service is published. Next 16 blocks rather than warns, which shows up as a
//! page whose HMR socket answers 403 and whose scripts fail — from the very
//! address PM just printed. `pm run` says so before the browser does, naming
//! the hosts to add.
//!
//! The check is textual on purpose. A config file is TypeScript that may build
//! the list dynamically; PM looks for the required hosts among the file's
//! string literals and accepts a `*.suffix` wildcard, and never claims more
//! than "not found here".

use crate::models::PortKind;
use crate::project::ResolvedService;
use colored::Colorize;
use regex::Regex;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const CONFIG_NAMES: &[&str] = &[
    "next.config.ts",
    "next.config.mts",
    "next.config.cts",
    "next.config.js",
    "next.config.mjs",
    "next.config.cjs",
];

const SKIPPED_DIRS: &[&str] = &["node_modules", ".git", ".next", "target", "dist", "build"];

#[derive(Debug, PartialEq, Eq)]
pub struct Finding {
    pub service: String,
    /// Relative to the project directory.
    pub config: PathBuf,
    /// `false` when the file has no `allowedDevOrigins` at all.
    pub declared: bool,
    pub missing: Vec<String>,
}

/// Print one warning per frontend whose Next config does not allow the hosts
/// PM will reach it from. Silent for services without a locatable config.
pub fn warn(
    workspace: &str,
    project: &str,
    project_dir: &Path,
    services: &[(String, ResolvedService)],
    meshnet_hosts: &[String],
) {
    for finding in check(workspace, project, project_dir, services, meshnet_hosts) {
        let hosts = finding.missing.join(", ");
        let config = finding.config.display();
        if finding.declared {
            eprintln!(
                "{} {workspace}/{project}/{}: {config} allowedDevOrigins lacks {hosts} — Next blocks HMR and dev assets from those hosts",
                "!".yellow(),
                finding.service
            );
        } else {
            eprintln!(
                "{} {workspace}/{project}/{}: {config} has no allowedDevOrigins; add {hosts} or Next blocks HMR and dev assets from those hosts",
                "!".yellow(),
                finding.service
            );
        }
    }
}

pub fn check(
    workspace: &str,
    project: &str,
    project_dir: &Path,
    services: &[(String, ResolvedService)],
    meshnet_hosts: &[String],
) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (service, resolved) in services {
        if resolved.port_kind != PortKind::Frontend {
            continue;
        }
        let Some(config) = locate_config(project_dir, &resolved.dir, &resolved.dev_cmd) else {
            continue;
        };
        let Ok(text) = std::fs::read_to_string(&config) else {
            continue;
        };
        let mut required = vec![crate::routes::canonical_hostname(
            workspace, project, service,
        )];
        required.extend(meshnet_hosts.iter().cloned());
        if let Some(finding) = evaluate(&text, &required) {
            findings.push(Finding {
                service: service.clone(),
                config: config
                    .strip_prefix(project_dir)
                    .map(Path::to_path_buf)
                    .unwrap_or(config),
                declared: finding.0,
                missing: finding.1,
            });
        }
    }
    findings
}

/// `Some((declared, missing))` when at least one required host is not
/// allowed; `None` when the file allows them all.
fn evaluate(text: &str, required: &[String]) -> Option<(bool, Vec<String>)> {
    let declared = text.contains("allowedDevOrigins");
    let literals = string_literals(text);
    let missing: Vec<String> = required
        .iter()
        .filter(|host| !declared || !allows(&literals, host))
        .cloned()
        .collect();
    (!missing.is_empty()).then_some((declared, missing))
}

fn string_literals(text: &str) -> Vec<String> {
    static LITERAL: OnceLock<Regex> = OnceLock::new();
    let pattern =
        LITERAL.get_or_init(|| Regex::new(r#"'([^'\n]*)'|"([^"\n]*)"|`([^`]*)`"#).unwrap());
    pattern
        .captures_iter(text)
        .filter_map(|capture| {
            capture
                .get(1)
                .or_else(|| capture.get(2))
                .or_else(|| capture.get(3))
                .map(|m| m.as_str().to_string())
        })
        .collect()
}

/// Next accepts exact hosts and `*.suffix` wildcards.
fn allows(literals: &[String], host: &str) -> bool {
    literals.iter().any(|literal| {
        literal == host
            || literal == "*"
            || literal
                .strip_prefix('*')
                .is_some_and(|suffix| suffix.starts_with('.') && host.ends_with(suffix))
    })
}

/// The service directory first. Failing that, the project's only Next config,
/// or the one whose directory the service's launch script names — the
/// convention where `.project.yaml` points at a wrapper script that `cd`s into
/// the app. Anything else is unknown, and unknown is not a warning.
fn locate_config(project_dir: &Path, service_dir: &str, dev_cmd: &str) -> Option<PathBuf> {
    let cwd = project_dir.join(service_dir);
    if let Some(direct) = config_in(&cwd) {
        return Some(direct);
    }

    let candidates = find_configs(project_dir);
    if candidates.len() == 1 {
        return candidates.into_iter().next();
    }

    let script = dev_cmd
        .split_whitespace()
        .map(|token| cwd.join(token))
        .find(|path| path.is_file())?;
    let text = std::fs::read_to_string(script).ok()?;
    candidates
        .into_iter()
        .filter_map(|config| {
            let dir = config.parent()?.strip_prefix(project_dir).ok()?;
            let dir = dir.to_string_lossy().into_owned();
            (!dir.is_empty() && text.contains(&dir)).then_some((dir.len(), config))
        })
        .max_by_key(|(length, _)| *length)
        .map(|(_, config)| config)
}

fn config_in(dir: &Path) -> Option<PathBuf> {
    CONFIG_NAMES
        .iter()
        .map(|name| dir.join(name))
        .find(|path| path.is_file())
}

fn find_configs(project_dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = walkdir::WalkDir::new(project_dir)
        .max_depth(5)
        .into_iter()
        .filter_entry(|entry| {
            !entry.file_type().is_dir()
                || entry
                    .file_name()
                    .to_str()
                    .is_none_or(|name| !SKIPPED_DIRS.contains(&name))
        })
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| {
            entry
                .file_name()
                .to_str()
                .is_some_and(|name| CONFIG_NAMES.contains(&name))
        })
        .map(|entry| entry.into_path())
        .collect();
    found.sort();
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn required() -> Vec<String> {
        vec![
            "front.databank.personal.localhost".into(),
            "m5-air.nord".into(),
        ]
    }

    #[test]
    fn a_file_without_the_option_reports_every_host_as_undeclared() {
        let text = "const nextConfig = { devIndicators: false }";
        assert_eq!(evaluate(text, &required()), Some((false, required())));
    }

    #[test]
    fn exact_literals_satisfy_their_hosts() {
        let text = r#"allowedDevOrigins: ["127.0.0.1", "front.databank.personal.localhost", 'm5-air.nord']"#;
        assert_eq!(evaluate(text, &required()), None);
    }

    #[test]
    fn a_literal_anywhere_in_the_file_counts() {
        // asterisk keeps the host in a const above the config object.
        let text = "const HOST = 'm5-air.nord'\nallowedDevOrigins: [HOST, 'front.databank.personal.localhost']";
        assert_eq!(evaluate(text, &required()), None);
    }

    #[test]
    fn wildcards_match_by_suffix() {
        let text = "allowedDevOrigins: ['*.localhost', '*.nord']";
        assert_eq!(evaluate(text, &required()), None);
        let text = "allowedDevOrigins: ['*.personal.localhost']";
        assert_eq!(
            evaluate(text, &required()),
            Some((true, vec!["m5-air.nord".into()]))
        );
    }

    #[test]
    fn only_the_missing_hosts_are_reported() {
        let text = r#"allowedDevOrigins: ["127.0.0.1", "m5-air.nord"]"#;
        assert_eq!(
            evaluate(text, &required()),
            Some((true, vec!["front.databank.personal.localhost".into()]))
        );
    }

    #[test]
    fn locate_prefers_the_service_dir_then_the_launch_script() {
        let root = tempdir();
        std::fs::create_dir_all(root.join("web")).unwrap();
        std::fs::write(root.join("web/next.config.ts"), "x").unwrap();
        assert_eq!(
            locate_config(&root, "web", "pnpm dev"),
            Some(root.join("web/next.config.ts"))
        );

        // Two apps, launched through scripts that cd into them.
        std::fs::create_dir_all(root.join("app/frontend/learn")).unwrap();
        std::fs::create_dir_all(root.join("scripts")).unwrap();
        std::fs::write(root.join("app/frontend/learn/next.config.ts"), "x").unwrap();
        std::fs::write(
            root.join("scripts/run-learn.sh"),
            "cd \"$(dirname \"$0\")/../app/frontend/learn\"\nexec pnpm exec next dev",
        )
        .unwrap();
        assert_eq!(
            locate_config(&root, ".", "sh scripts/run-learn.sh"),
            Some(root.join("app/frontend/learn/next.config.ts"))
        );
        // A script that names no app directory is not guessed at.
        std::fs::write(root.join("scripts/run-other.sh"), "exec pnpm dev").unwrap();
        assert_eq!(locate_config(&root, ".", "sh scripts/run-other.sh"), None);
        std::fs::remove_dir_all(&root).unwrap();
    }

    fn tempdir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "pm-dev-origins-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}
