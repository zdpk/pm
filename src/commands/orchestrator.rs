//! Daemon-owned service replacement, PM port reuse, and readiness publication.
//! Selection is validated before admission; the supervisor serializes mutations
//! and passes a cancellation check for each service/exclusive-group generation.

use crate::commands::db;
use crate::commands::run::build_port_env;
use crate::config::{load_config, logs_dir};
use crate::models::{PortKind, PortProject, PortService, Project};
use crate::project::{ProjConfig, ResolvedService, resolve_service_defaults};
use crate::routes;
use crate::services as svc_state;
use anyhow::{Context, Result};
use chrono::Utc;
use colored::Colorize;
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Resolve explicit/default selection before accepting a lifecycle request.
pub(crate) fn pick_services(
    config: &ProjConfig,
    target: Option<&str>,
) -> Result<Vec<(String, ResolvedService)>> {
    let mut keys: Vec<String> = match target {
        Some(name) => vec![name.to_string()],
        None if !config.default_services.is_empty() => config.default_services.clone(),
        None => config.services.keys().cloned().collect(),
    };
    keys.sort();
    keys.dedup();
    let mut groups = HashSet::new();
    keys.into_iter().map(|key| {
        let def = config.services.get(&key).with_context(|| format!("service '{key}' is not defined"))?;
        anyhow::ensure!(!def.external || def.exclusive_group.is_none(), "external adapters cannot belong to an exclusive group");
        if let Some(group) = &def.exclusive_group {
            anyhow::ensure!(!group.trim().is_empty(), "exclusive_group must not be empty");
            anyhow::ensure!(groups.insert(group.clone()), "selection includes multiple services in exclusive group '{group}'; select one service or set default_services");
        }
        let resolved = resolve_service_defaults(def, config.framework.as_deref())?;
        Ok((key, resolved))
    }).collect()
}

pub(crate) fn prepare(workspace: &str, project: &Project) -> Result<()> {
    let config = load_config()?;
    if config.dev.auto_start_docker && db::docker_available() {
        let pg = db::ensure_postgres(&config.dev.postgres_image)?;
        announce_container_state("pm-local-db", pg);
        let rd = db::ensure_redis(&config.dev.redis_image)?;
        announce_container_state("pm-local-redis", rd);
    }
    if let Err(error) = ensure_project_database(workspace, &project.name) {
        eprintln!("pm: database preparation: {error}");
    }
    Ok(())
}

fn service_cwd(project_dir: &Path, service_dir: &str) -> PathBuf {
    project_dir.join(service_dir)
}

/// Execute only while the supervisor holds the lifecycle lock. All replacements
/// stop first, retain their PM port, and publish a route only once ready.
pub(crate) struct Launch<'a> {
    pub request: &'a crate::supervisor::Request,
    pub project: &'a Project,
    pub directory: &'a Path,
    pub config: &'a ProjConfig,
    pub generation: u64,
}

/// Include the active Meshnet address in the readiness report.
pub(crate) fn spawn_service(
    launch: Launch<'_>,
    service: &str,
    current: &impl Fn() -> bool,
) -> Result<Option<String>> {
    let Launch {
        request,
        project,
        directory: project_dir,
        config,
        generation,
    } = launch;
    let workspace = &request.workspace;
    let command = &request.command;
    let invocation_env = &request.environment;
    let resolved =
        resolve_service_defaults(&config.services[service], config.framework.as_deref())?;
    let definition = &config.services[service];
    let existing = svc_state::list_project(workspace, &project.name)?;
    for (name, state) in existing {
        let group = match config.services.get(&name) {
            Some(definition) => definition.exclusive_group.as_ref(),
            None => state.exclusive_group.as_ref(),
        };
        if name == service
            || definition
                .exclusive_group
                .as_ref()
                .is_some_and(|g| Some(g) == group)
        {
            crate::commands::stop::stop_service(workspace, &project.name, &name)?;
        }
    }
    if !current() {
        return Ok(None);
    }
    let port = ensure_port(workspace, project, service, &resolved)?;
    anyhow::ensure!(
        definition.external
            || crate::process::wait_port_free(port, std::time::Duration::from_secs(2)),
        "{workspace}/{}/{service}: allocated port {port} is occupied; refusing to kill an unowned listener or change ports",
        project.name
    );
    let cwd = service_cwd(project_dir, &resolved.dir);
    anyhow::ensure!(
        cwd.is_dir(),
        "service directory does not exist: {}",
        cwd.display()
    );
    let log_path = open_service_log(workspace, &project.name, service)?;
    let stdout = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)?;
    let stderr = stdout.try_clone()?;
    let mut env = build_port_env(workspace, project)?;
    env.insert(
        env_var_for_kind(resolved.port_kind).into(),
        port.to_string(),
    );
    // The child journals its own identity before exec, so a supervisor crash
    // cannot leave an executed but unregistered application.
    let mut state = svc_state::ServiceState {
        creator_pid: std::process::id(),
        external: definition.external,
        port,
        generation,
        started_at: Utc::now(),
        log_path,
        dev_cmd: if command.is_empty() {
            resolved.dev_cmd.clone()
        } else {
            "[managed command override]".into()
        },
        exclusive_group: definition.exclusive_group.clone(),
        phase: svc_state::ServicePhase::Starting,
        ..Default::default()
    };
    let argv = if command.is_empty() {
        let (program, args) = split_dev_cmd(&resolved.dev_cmd);
        std::iter::once(program).chain(args).collect::<Vec<_>>()
    } else {
        command.to_vec()
    };
    anyhow::ensure!(
        !argv.is_empty() && !argv[0].is_empty(),
        "empty service command"
    );
    let mut cmd = Command::new(std::env::current_exe()?);
    cmd.arg("__service")
        .arg(workspace)
        .arg(&project.name)
        .arg(service)
        .arg(serde_json::to_string(&state)?)
        .arg("--")
        .args(argv)
        .current_dir(cwd)
        .env_clear()
        .envs(invocation_env)
        .envs(env)
        .env("PM_CONFIG_DIR", crate::config::config_dir())
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr));
    unsafe {
        cmd.pre_exec(|| {
            nix::unistd::setsid().map_err(std::io::Error::from)?;
            Ok(())
        });
    }
    let mut child = cmd.spawn()?;
    state.pid = child.id();
    let (exit_tx, exit_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = exit_tx.send(child.wait());
    });
    let start = std::time::Instant::now();
    let timeout = std::time::Duration::from_secs(definition.start_timeout_secs.unwrap_or(120));
    let mut note = None;
    let result = (|| -> Result<()> {
        loop {
            if let Some(record) = svc_state::get(workspace, &project.name, service)?
                && record.generation == generation
                && record.pid == state.pid
            {
                state = record;
            }
            if !current() {
                anyhow::bail!("superseded by a newer request");
            }
            if let Ok(status) = exit_rx.try_recv() {
                anyhow::bail!(
                    "service exited before readiness: {status:?}; see {}",
                    state.log_path.display()
                );
            }
            if state.start_token.is_some()
                && (crate::process::group_holds_port(state.pid, port)
                    || (definition.external
                        && std::net::TcpStream::connect_timeout(
                            &format!("127.0.0.1:{port}").parse()?,
                            std::time::Duration::from_millis(100),
                        )
                        .is_ok()))
            {
                state.group_members = crate::process::member_tokens(state.pid)?;
                state.phase = svc_state::ServicePhase::Running;
                svc_state::upsert(workspace, &project.name, service, state.clone())?;
                if !current() {
                    anyhow::bail!("superseded by a newer request");
                }
                routes::register_service(workspace, &project.name, service, port)?;
                if resolved.port_kind == PortKind::Frontend {
                    note = crate::commands::proxy::meshnet::publication_note(
                        workspace,
                        &project.name,
                        service,
                    );
                }
                return Ok(());
            }
            anyhow::ensure!(
                start.elapsed() < timeout,
                "service did not listen on assigned port {port} within {}s",
                timeout.as_secs()
            );
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    })();
    if let Err(error) = result {
        // This is a child we just created, so ownership is known even if its
        // journal could not be written. No foreign port owner is signalled.
        let cleanup = crate::process::terminate_group(state.pid);
        state.phase = svc_state::ServicePhase::Failed;
        state.error = Some(format!("{error:#}"));
        if let Err(cleanup_error) = cleanup {
            state.error = Some(format!("{error:#}; cleanup: {cleanup_error:#}"));
        }
        svc_state::upsert(workspace, &project.name, service, state)?;
        routes::unregister_service(workspace, &project.name, service)?;
        return Err(error);
    }
    Ok(note)
}

fn split_dev_cmd(dev_cmd: &str) -> (String, Vec<String>) {
    let mut iter = dev_cmd.split_whitespace();
    let program = iter.next().unwrap_or("").to_string();
    let args: Vec<String> = iter.map(|s| s.to_string()).collect();
    (program, args)
}

fn env_var_for_kind(kind: PortKind) -> &'static str {
    kind.env_key()
}

// ── Port allocation ──

fn ensure_port(
    workspace: &str,
    project: &Project,
    service_key: &str,
    resolved: &ResolvedService,
) -> Result<u16> {
    use crate::config::{load_ports, save_ports};

    let _lock = crate::registry_lock::RegistryLock::acquire("ports")?;
    let project_key = format!("{workspace}/{}", project.name);
    let mut ports = load_ports()?;

    // Existing assignment?
    if let Some(p) = ports
        .projects
        .get(&project_key)
        .and_then(|p| p.services.get(service_key))
    {
        return Ok(p.port);
    }

    // Allocate a fresh port within the kind's range.
    let port = pick_random_port(&ports, resolved.port_kind)?;

    let entry = ports
        .projects
        .entry(project_key)
        .or_insert_with(|| PortProject {
            workspace: workspace.to_string(),
            project: project.name.clone(),
            path: String::new(),
            services: Default::default(),
        });
    entry.services.insert(
        service_key.to_string(),
        PortService {
            kind: resolved.port_kind,
            env: resolved.port_kind.env_key().to_string(),
            port,
            locked: false,
        },
    );
    save_ports(&ports)?;
    Ok(port)
}

fn pick_random_port(ports: &crate::models::PortsData, kind: PortKind) -> Result<u16> {
    use std::net::TcpListener;
    let range = ports
        .ranges
        .get(&kind)
        .ok_or_else(|| anyhow::anyhow!("no port range configured for {}", kind.as_str()))?;
    let used: HashSet<u16> = ports
        .projects
        .values()
        .flat_map(|p| p.services.values().map(|s| s.port))
        .collect();
    let span = u32::from(range.end) - u32::from(range.start) + 1;
    // Time-seeded offset (matches existing `pm ports assign` behaviour).
    let seed = chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default() as u64;
    for offset in 0..span {
        let step =
            ((seed.wrapping_add(u64::from(offset).wrapping_mul(7919))) % u64::from(span)) as u16;
        let candidate = range.start + step;
        if used.contains(&candidate) {
            continue;
        }
        if TcpListener::bind(("127.0.0.1", candidate)).is_ok() {
            return Ok(candidate);
        }
    }
    Err(anyhow::anyhow!(
        "no available port in {} range",
        kind.as_str()
    ))
}

// ── Database helpers ──

fn ensure_project_database(workspace: &str, project: &str) -> Result<()> {
    let port = crate::config::load_ports()?.shared.postgres_port;
    let cs = db::admin_connection_string("127.0.0.1", port);
    let mut client = match cs
        .parse::<postgres::Config>()?
        .connect_timeout(std::time::Duration::from_secs(2))
        .connect(postgres::NoTls)
    {
        Ok(c) => c,
        Err(e) => {
            // Postgres not yet ready; warn but don't fail the whole orchestrator.
            return Err(anyhow::anyhow!("connect Postgres: {e}"));
        }
    };

    let new_name = crate::commands::run::local_database_name(workspace, project);

    // v0.3.0 migration notice (one-time on first orchestrator run).
    let legacy = db::legacy_v03_databases(&mut client, workspace, project).unwrap_or_default();
    db::emit_v03_migration_notice(&legacy, &new_name);

    let created = db::ensure_database_on_loopback(&mut client, "127.0.0.1", &new_name)?;
    if created {
        eprintln!("  {} created database \"{}\"", "✓".green(), new_name);
    }
    Ok(())
}

// ── Logging ──

fn open_service_log(workspace: &str, project: &str, service: &str) -> Result<PathBuf> {
    let dir = logs_dir();
    fs::create_dir_all(&dir).ok();
    let name = format!("{workspace}_{project}_{service}.log");
    let path = dir.join(name);

    // Rotate before re-opening so the new spawn writes to a fresh `.log`
    // when the previous run accumulated more than MAX_BYTES.
    let _ = crate::log_rotation::rotate_if_needed(
        &path,
        crate::log_rotation::MAX_BYTES,
        crate::log_rotation::KEEP,
    );

    // Touch the file so subsequent OpenOptions::append succeeds.
    OpenOptions::new().create(true).append(true).open(&path)?;
    Ok(path)
}

// ── Output ──

fn announce_container_state(name: &str, state: db::ContainerState) {
    use db::ContainerState::*;
    let msg = match state {
        Created => format!("created {name}"),
        Started => format!("started {name}"),
        AlreadyRunning => format!("{name} already running"),
        ExternalInUse => format!("skipped {name} (external port owner detected)"),
    };
    eprintln!("  {} {}", "✓".green(), msg);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_dev_cmd_simple() {
        let (p, a) = split_dev_cmd("cargo run");
        assert_eq!(p, "cargo");
        assert_eq!(a, vec!["run".to_string()]);
    }

    #[test]
    fn split_dev_cmd_multi_arg() {
        let (p, a) = split_dev_cmd("pnpm next dev --turbopack");
        assert_eq!(p, "pnpm");
        assert_eq!(a, vec!["next", "dev", "--turbopack"]);
    }

    #[test]
    fn split_dev_cmd_single_program() {
        let (p, a) = split_dev_cmd("flutter");
        assert_eq!(p, "flutter");
        assert!(a.is_empty());
    }

    #[test]
    fn service_cwd_keeps_home_project_paths_absolute() {
        let project_dir = Path::new("/Users/test/ws/personal/app");
        assert_eq!(
            service_cwd(project_dir, "apps/web"),
            PathBuf::from("/Users/test/ws/personal/app/apps/web")
        );
    }

    #[test]
    fn defaults_choose_one_service_per_group() {
        let config: ProjConfig = serde_yaml::from_str("language: ts\nconfig_version: local\ndefault_services: [back, front]\nservices:\n  back: {framework: axum}\n  front: {framework: nextjs, exclusive_group: screen}\n  storybook: {framework: nextjs, exclusive_group: screen}\n").unwrap();
        assert_eq!(pick_services(&config, None).unwrap().len(), 2);
        let mut all = config.clone();
        all.default_services.clear();
        assert!(
            pick_services(&all, None)
                .unwrap_err()
                .to_string()
                .contains("exclusive group")
        );
        assert_eq!(
            pick_services(&all, Some("storybook")).unwrap()[0].0,
            "storybook"
        );
        assert!(pick_services(&all, Some("typo")).is_err());
    }
}
