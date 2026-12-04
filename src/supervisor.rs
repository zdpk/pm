//! One daemon owns lifecycle mutations. The Unix socket is mode 0600 and never
//! exposed by the HTTP proxy. Requests carry scopes; later admissions supersede
//! earlier work in the same scope, including an in-progress start.
use crate::commands::{orchestrator, run::resolve_project, stop::stop_service};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::{
    fs::PermissionsExt,
    net::{UnixListener, UnixStream},
    process::CommandExt,
};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Run,
    Stop,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
    pub workspace: String,
    pub project: String,
    pub service: Option<String>,
    pub action: Action,
    #[serde(default)]
    pub command: Vec<String>,
    /// Invocation environment is forwarded in memory only, never journaled.
    #[serde(default)]
    pub environment: HashMap<String, String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Operation {
    pub generation: u64,
    pub workspace: String,
    pub project: String,
    pub service: String,
    pub action: Action,
    pub status: String,
    pub error: Option<String>,
}
#[derive(Default, Serialize, Deserialize)]
pub struct Ledger {
    pub sequence: u64,
    #[serde(default)]
    pub service_generations: HashMap<String, u64>,
    pub operations: HashMap<String, Operation>,
}
#[derive(Default)]
struct Coordinator {
    ledger: Mutex<Ledger>,
    execution: Mutex<()>,
    shutting_down: std::sync::atomic::AtomicBool,
}
struct ShutdownGuard(Arc<Coordinator>);
impl Drop for ShutdownGuard {
    fn drop(&mut self) {
        self.0
            .shutting_down
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }
}
struct Job {
    request: Request,
    config: crate::project::ProjConfig,
    project: crate::models::Project,
    directory: std::path::PathBuf,
    services: Vec<(String, String)>, // service, conflict scope
    generation: u64,
}
fn socket_path() -> std::path::PathBuf {
    crate::config::config_dir().join("control.sock")
}
fn ledger_path() -> std::path::PathBuf {
    crate::config::config_dir().join("operations.json")
}
pub fn load_operations() -> Result<Ledger> {
    let path = ledger_path();
    if !path.exists() {
        return Ok(Ledger::default());
    }
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}
fn save_operations(ledger: &Ledger) -> Result<()> {
    let path = ledger_path();
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(ledger)?)?;
    std::fs::rename(tmp, path)?;
    Ok(())
}
fn scope(workspace: &str, project: &str, service: &str, group: Option<&str>) -> String {
    format!(
        "{workspace}/{project}/{}:{}",
        if group.is_some() { "group" } else { "service" },
        group.unwrap_or(service)
    )
}
impl Coordinator {
    fn admit(&self, request: Request) -> Result<Job> {
        let (_, project, directory) =
            resolve_project(Some(format!("@{}/{}", request.workspace, request.project)))?;
        let config = crate::project::load_proj_config(&directory)?;
        let names: Vec<String> = if request.action == Action::Run {
            anyhow::ensure!(
                request.command.is_empty() || request.service.is_some(),
                "managed command requires --service"
            );
            orchestrator::pick_services(&config, request.service.as_deref())?
                .into_iter()
                .map(|(name, _)| name)
                .collect()
        } else if let Some(service) = &request.service {
            vec![service.clone()]
        } else {
            let mut names: HashSet<String> = config.services.keys().cloned().collect();
            names.extend(
                crate::services::list_project(&request.workspace, &request.project)?.into_keys(),
            );
            names.into_iter().collect()
        };
        let states = crate::services::list_project(&request.workspace, &request.project)?;
        let services: Vec<_> = names
            .into_iter()
            .map(|name| {
                let group = config
                    .services
                    .get(&name)
                    .and_then(|def| def.exclusive_group.as_deref())
                    .or_else(|| {
                        states
                            .get(&name)
                            .and_then(|state| state.exclusive_group.as_deref())
                    });
                let scope = scope(&request.workspace, &request.project, &name, group);
                (name, scope)
            })
            .collect();
        let mut ledger = self.ledger.lock().unwrap();
        ledger.sequence = ledger
            .sequence
            .checked_add(1)
            .context("request generation exhausted")?;
        let generation = ledger.sequence;
        for (service, scope) in &services {
            ledger.service_generations.insert(
                format!("{}/{}/{service}", request.workspace, request.project),
                generation,
            );
            ledger.operations.insert(
                scope.clone(),
                Operation {
                    generation,
                    workspace: request.workspace.clone(),
                    project: request.project.clone(),
                    service: service.clone(),
                    action: request.action,
                    status: "queued".into(),
                    error: None,
                },
            );
        }
        save_operations(&ledger)?;
        Ok(Job {
            request,
            config,
            project,
            directory,
            services,
            generation,
        })
    }
    fn current(&self, scope: &str, generation: u64, identity: &str) -> bool {
        let ledger = self.ledger.lock().unwrap();
        !self.shutting_down.load(std::sync::atomic::Ordering::SeqCst)
            && ledger
                .operations
                .get(scope)
                .is_some_and(|op| op.generation == generation)
            && ledger.service_generations.get(identity) == Some(&generation)
    }

    fn status(
        &self,
        scope: &str,
        generation: u64,
        status: &str,
        error: Option<String>,
    ) -> Result<()> {
        let mut ledger = self.ledger.lock().unwrap();
        if let Some(op) = ledger.operations.get_mut(scope)
            && op.generation == generation
        {
            op.status = status.into();
            op.error = error;
            save_operations(&ledger)?;
        }
        Ok(())
    }
    fn execute(&self, job: Job) -> Result<Vec<String>> {
        let _execution = self.execution.lock().unwrap();
        let mut messages = vec![];
        let mut failures = vec![];
        let mut prepared = false;
        for (service, scope) in &job.services {
            let identity = format!(
                "{}/{}/{service}",
                job.request.workspace, job.request.project
            );
            let current = || self.current(scope, job.generation, &identity);
            if !current() {
                messages.push(format!("{service}: superseded"));
                continue;
            }
            self.status(
                scope,
                job.generation,
                if job.request.action == Action::Run {
                    "starting"
                } else {
                    "stopping"
                },
                None,
            )?;
            let result = (|| -> Result<Option<String>> {
                if job.request.action == Action::Run {
                    if !prepared {
                        orchestrator::prepare(&job.request.workspace, &job.project)?;
                        prepared = true;
                    }
                    if !current() {
                        return Ok(None);
                    }
                    orchestrator::spawn_service(
                        orchestrator::Launch {
                            request: &job.request,
                            project: &job.project,
                            directory: &job.directory,
                            config: &job.config,
                            generation: job.generation,
                        },
                        service,
                        &current,
                    )
                } else {
                    // Stopping a group member cancels queued starts for that group
                    // but only stops the named service. Project-stop enumerates all.
                    stop_service(&job.request.workspace, &job.request.project, service)
                        .map(|()| None)
                }
            })();
            match result {
                Ok(note) if current() => {
                    self.status(scope, job.generation, "completed", None)?;
                    messages.push(format!(
                        "{}/{}/{service}: {} (request {}){}",
                        job.request.workspace,
                        job.request.project,
                        if job.request.action == Action::Run {
                            "running"
                        } else {
                            "stopped"
                        },
                        job.generation,
                        note.map(|note| format!(" {note}")).unwrap_or_default()
                    ));
                }
                Ok(_) => messages.push(format!("{service}: superseded")),
                Err(error) => {
                    self.status(scope, job.generation, "failed", Some(format!("{error:#}")))?;
                    if current() {
                        failures.push(format!("{service}: {error:#}"));
                    } else {
                        messages.push(format!("{service}: superseded"));
                    }
                }
            }
        }
        anyhow::ensure!(failures.is_empty(), "{}", failures.join("\n"));
        Ok(messages)
    }
}

/// Executed by the detached child before replacing itself with the app.
pub fn service_child(
    workspace: String,
    project: String,
    service: String,
    state: String,
    command: Vec<String>,
) -> Result<()> {
    let mut state: crate::services::ServiceState = serde_json::from_str(&state)?;
    anyhow::ensure!(!command.is_empty(), "empty managed command");
    state.pid = std::process::id();
    anyhow::ensure!(
        crate::process::process_group(state.pid) == Some(state.pid),
        "service must have its own process group"
    );
    state.started_at = chrono::Utc::now();
    state.start_token = Some(
        crate::foreground_processes::process_start_token(state.pid)
            .context("cannot read child process identity")?,
    );
    state.group_members = crate::process::member_tokens(state.pid)?;
    crate::services::journal_child(&workspace, &project, &service, state.clone())?;
    let error = std::process::Command::new(&command[0])
        .args(&command[1..])
        .exec();
    state.phase = crate::services::ServicePhase::Failed;
    state.error = Some(error.to_string());
    if crate::services::get(&workspace, &project, &service)?
        .is_some_and(|current| current.generation == state.generation && current.pid == state.pid)
    {
        crate::services::upsert(&workspace, &project, &service, state)?;
    }
    Err(error.into())
}

/// Reconcile interrupted transitions before admitting any new request. Running
/// applications survive daemon restarts; incomplete launches are stopped.
fn recover() -> Result<()> {
    let data = crate::services::load()?;
    for (key, services) in data.projects {
        let Some((workspace, project)) = key.split_once('/') else {
            continue;
        };
        let config = resolve_project(Some(format!("@{key}")))
            .ok()
            .and_then(|(_, _, directory)| crate::project::load_proj_config(&directory).ok());
        let mut ordered: Vec<_> = services.into_iter().collect();
        ordered.sort_by(|a, b| {
            b.1.generation
                .cmp(&a.1.generation)
                .then(b.1.started_at.cmp(&a.1.started_at))
        });
        let mut groups = HashSet::new();
        for (name, mut state) in ordered {
            use crate::services::ServicePhase;
            if let Some(definition) = config
                .as_ref()
                .and_then(|config| config.services.get(&name))
            {
                state.exclusive_group = definition.exclusive_group.clone();
                state.external = definition.external;
            }
            if matches!(state.phase, ServicePhase::Starting | ServicePhase::Stopping) {
                let result = crate::process::terminate_owned(&state);
                state.phase = ServicePhase::Failed;
                state.error = Some(match result {
                    Ok(()) => "daemon restarted during transition".into(),
                    Err(error) => format!("recovery requires attention: {error:#}"),
                });
                crate::routes::unregister_service(workspace, project, &name)?;
            } else if state.phase == ServicePhase::Running
                && !crate::process::group_members(state.pid)?.is_empty()
            {
                if crate::process::owns_group(&state)? {
                    state.start_token = crate::foreground_processes::process_start_token(state.pid)
                        .or(state.start_token);
                    state.group_members = crate::process::member_tokens(state.pid)?;
                    if let Some(group) = &state.exclusive_group
                        && !groups.insert(group.clone())
                    {
                        // Migration retains the most recently recorded running
                        // instance in each explicitly configured group.
                        crate::process::terminate_owned(&state)?;
                        crate::routes::unregister_service(workspace, project, &name)?;
                        state.phase = ServicePhase::Stopped;
                    }
                } else {
                    state.phase = ServicePhase::Failed;
                    state.error =
                        Some("recorded process identity no longer matches; no signal sent".into());
                    crate::routes::unregister_service(workspace, project, &name)?;
                }
            }
            crate::services::upsert(workspace, project, &name, state)?;
        }
    }
    Ok(())
}

pub async fn serve(shutdown: Arc<tokio::sync::Notify>) -> Result<()> {
    recover()?;
    let mut ledger = load_operations()?;
    ledger.sequence = ledger.sequence.max(
        crate::services::load()?
            .projects
            .values()
            .flat_map(|services| services.values())
            .map(|state| state.generation)
            .max()
            .unwrap_or(0),
    );
    for operation in ledger.operations.values_mut() {
        if matches!(
            operation.status.as_str(),
            "queued" | "starting" | "stopping"
        ) {
            operation.status = "failed".into();
            operation.error = Some("daemon restarted; submit a new request".into());
        }
    }
    save_operations(&ledger)?;
    let coordinator = Arc::new(Coordinator {
        ledger: Mutex::new(ledger),
        ..Default::default()
    });
    let _shutdown_guard = ShutdownGuard(coordinator.clone());
    let path = socket_path();
    if path.exists() {
        std::fs::remove_file(&path)?;
    }
    let listener = UnixListener::bind(&path).context("binding lifecycle Unix socket")?;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
    listener.set_nonblocking(true)?;
    let listener = tokio::net::UnixListener::from_std(listener)?;
    loop {
        let stream = tokio::select! {
            result = listener.accept() => result?.0,
            _ = shutdown.notified() => break,
        };
        let coordinator = coordinator.clone();
        let stream = stream.into_std()?;
        stream.set_nonblocking(false)?;
        // A slow/abandoned local client cannot block accepting newer intents.
        tokio::task::spawn_blocking(move || {
            let mut stream = stream;
            let result = (|| -> Result<Vec<String>> {
                stream.set_read_timeout(Some(Duration::from_secs(5)))?;
                let mut input = String::new();
                let bytes = BufReader::new((&stream).take(65537)).read_line(&mut input)?;
                anyhow::ensure!(
                    bytes <= 65536 && input.ends_with('\n'),
                    "invalid or oversized lifecycle request"
                );
                let request = serde_json::from_str(&input)?;
                let job = coordinator.admit(request)?;
                coordinator.execute(job)
            })();
            let response = match result {
                Ok(messages) => serde_json::json!({"ok": true, "messages": messages}),
                Err(error) => serde_json::json!({"ok": false, "error": format!("{error:#}")}),
            };
            let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
            let _ = writeln!(stream, "{response}");
        });
    }
    let _ = std::fs::remove_file(path);
    Ok(())
}

pub fn submit(request: Request) -> Result<()> {
    crate::commands::proxy::daemon::ensure_running()?;
    for message in submit_to_socket(request)? {
        println!("{message}");
    }
    Ok(())
}

/// Send one request to the running daemon's lifecycle socket and wait for its
/// outcome. The daemon uses this for dashboard-initiated requests too, so a
/// mutation passes through the same admission and the same serialized
/// execution whatever surface it came from.
pub fn submit_to_socket(request: Request) -> Result<Vec<String>> {
    let mut stream = UnixStream::connect(socket_path())
        .context("daemon has no lifecycle socket; restart it after installing the updated PM")?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    writeln!(stream, "{}", serde_json::to_string(&request)?)?;
    let mut response = String::new();
    BufReader::new(stream).read_line(&mut response)?;
    let value: serde_json::Value = serde_json::from_str(&response)?;
    anyhow::ensure!(
        value["ok"] == true,
        "{}",
        value["error"]
            .as_str()
            .unwrap_or("lifecycle request failed")
    );
    Ok(value["messages"]
        .as_array()
        .map(|messages| {
            messages
                .iter()
                .filter_map(|message| message.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default())
}
