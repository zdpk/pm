// PM supports Unix only — macOS and Linux. It signals processes, spawns
// detached sessions, and holds advisory file locks, none of which had a
// maintained Windows path. Saying so here fails the build with one clear
// message instead of scattering per-function stubs that read as support.
#[cfg(not(unix))]
compile_error!("PM supports Unix only (macOS and Linux).");

mod cli;
mod commands;
mod config;
mod config_migration;
mod error;
mod foreground_processes;
mod git;
mod history;
mod log_rotation;
mod models;
mod path;
mod planning;
mod plugin;
mod process;
mod project;
mod reconcile;
mod registry_lock;
mod restore;
mod routes;
mod services;
mod state;
mod supervisor;
mod templates;
#[cfg(test)]
mod test_support;

use anyhow::Result;
use clap::{Parser, error::ErrorKind};
use cli::{Cli, Commands};

fn main() -> Result<()> {
    match Cli::try_parse() {
        Ok(cli) => {
            // Before anything reads state, so no command sees an empty
            // configuration directory that is about to be filled by the move.
            match config_migration::migrate_legacy_config_dir() {
                Ok(Some(migration)) => config_migration::report(&migration),
                Ok(None) => {}
                Err(error) => return Err(error),
            }
            dispatch(cli)
        }
        Err(err) => {
            if err.kind() == ErrorKind::InvalidSubcommand {
                let args: Vec<String> = std::env::args().collect();
                if let Some(name) = args.get(1)
                    && let Some(plugin) = plugin::find_plugin(name)
                {
                    let plugin_args: Vec<String> = args.iter().skip(2).cloned().collect();
                    return plugin::run_plugin(&plugin, &plugin_args);
                }
            }

            err.exit();
        }
    }
}

fn dispatch(cli: Cli) -> Result<()> {
    match cli.command {
        Commands::Init { force } => commands::init::run(force),
        Commands::Add {
            path,
            name,
            tags,
            note,
            force,
        } => commands::add::run(path, name, tags, note, force),
        Commands::Link {
            path,
            name,
            workspace,
            tags,
            note,
        } => commands::link::run(path, name, workspace, tags, note),
        Commands::List {
            all,
            tags,
            path,
            remote,
            no_status,
            sort,
            reverse,
            filter,
        } => commands::list::run(commands::list::ListOptions {
            all,
            tags_filter: tags,
            show_path: path,
            show_remote: remote,
            no_status,
            sort,
            reverse,
            filter,
        }),
        Commands::Switch { target } => commands::switch::run(target),
        Commands::Use { workspace } => commands::use_ws::run(workspace),
        Commands::Path { target } => commands::path::run(target),
        Commands::Remove {
            project,
            yes,
            force,
            recursive,
        } => commands::remove::run(project, yes, force, recursive),
        Commands::Workspace(ws_cmd) => commands::workspace::run(ws_cmd),
        Commands::Sync {
            workspace,
            yes,
            jobs,
            adopt,
            prune,
            remotes,
            dry_run,
        } => {
            if remotes {
                commands::sync::run_remotes(workspace, yes, dry_run)
            } else {
                commands::sync::run(workspace, yes, jobs, adopt, prune, dry_run)
            }
        }
        Commands::Repo(repo_cmd) => commands::repo::run(repo_cmd),
        Commands::Ports(ports_cmd) => commands::ports::run(ports_cmd),
        Commands::Run {
            positional,
            command,
            service,
        } => commands::run::run(positional, command, service),
        Commands::ServiceChild {
            workspace,
            project,
            service,
            state,
            command,
        } => supervisor::service_child(workspace, project, service, state, command),
        Commands::Completion { shell } => commands::completion::run(shell),
        Commands::History { limit } => commands::history::run(limit),
        Commands::Check => commands::check::run(),
        Commands::Plugin(command) => commands::plugin::run(command),
        Commands::Project(cmd) => commands::project::run(cmd),
        Commands::Planning(cmd) => commands::planning::run(cmd),
        Commands::Db(cmd) => commands::db::run(cmd),
        Commands::Proxy(cmd) => commands::proxy::run(cmd),
        Commands::Daemon { foreground } => commands::proxy::run_daemon(foreground),
        Commands::Logs { service, project } => commands::logs::run(service, project),
        Commands::Stop { service, project } => commands::stop::run(service, project),
        Commands::Upgrade => commands::upgrade::run(),
    }
}
