//! CLI sends lifecycle requests to the single owner; stop retains its journal
//! until process-group termination and port release have both been verified.
use crate::services::{self, ServicePhase};
use anyhow::Result;

pub fn run(mut service: Option<String>, mut project: Option<String>) -> Result<()> {
    if project.is_none() && service.as_ref().is_some_and(|value| value.starts_with('@')) {
        project = service.take();
    }
    let (workspace, project, _) = crate::commands::run::resolve_project(project)?;
    crate::supervisor::submit(crate::supervisor::Request {
        environment: std::env::vars().collect(),
        workspace,
        project: project.name,
        service,
        action: crate::supervisor::Action::Stop,
        command: vec![],
    })
}

pub(crate) fn stop_service(workspace: &str, project: &str, service: &str) -> Result<()> {
    let Some(mut state) = services::get(workspace, project, service)? else {
        return crate::routes::unregister_service(workspace, project, service).map(|_| ());
    };
    // An explicit declaration can migrate a legacy attach record without
    // claiming ownership of Docker/container listeners.
    if let Ok((_, _, directory)) =
        crate::commands::run::resolve_project(Some(format!("@{workspace}/{project}")))
        && let Ok(config) = crate::project::load_proj_config(&directory)
        && config
            .services
            .get(service)
            .is_some_and(|definition| definition.external)
    {
        state.external = true;
    }
    if state.phase == ServicePhase::Stopped {
        return Ok(());
    }
    state.phase = ServicePhase::Stopping;
    services::upsert(workspace, project, service, state.clone())?;
    crate::routes::unregister_service(workspace, project, service)?;
    crate::commands::proxy::meshnet::refresh();
    let result = (|| -> Result<()> {
        crate::process::terminate_owned(&state)?;
        anyhow::ensure!(
            state.external
                || crate::process::wait_port_free(state.port, std::time::Duration::from_secs(2)),
            "port {} remains occupied after stopping {workspace}/{project}/{service}",
            state.port
        );
        Ok(())
    })();
    state.phase = if result.is_ok() {
        ServicePhase::Stopped
    } else {
        ServicePhase::Failed
    };
    state.error = result.as_ref().err().map(|error| format!("{error:#}"));
    services::upsert(workspace, project, service, state)?;
    result
}
