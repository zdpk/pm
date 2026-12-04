//! `pm proxy list` — the process view as a table.
//!
//! Projects the same joined snapshot the dashboard serves, but reads the state
//! files directly instead of asking the daemon for them. That is deliberate: a
//! stopped daemon is precisely when you want to know what PM manages, and the
//! answer does not depend on the daemon being up. Only the printed URLs do, so
//! a stopped daemon is called out rather than left to produce addresses that
//! silently fail to connect.
//!
//! Default output is what is running. `--all` adds what is declared and is not,
//! because "declared but never started" and "stopped" are answers, not absence.

use super::daemon;
use super::dashboard::{self, AppLifecycle, AppStatus, DashboardApp, ProcessMode};
use crate::config::load_config;
use crate::models::PortKind;
use crate::routes::load_routes;
use anyhow::Result;
use colored::Colorize;

pub fn cmd_list(all: bool) -> Result<()> {
    let config = load_config()?;
    let proxy_port = config.dev.proxy_port;
    // Route lookup only projects URLs here. An unreadable registry costs the
    // URL column, not the list, so it degrades the same way the daemon's own
    // reload does rather than failing the command.
    let routes = load_routes().unwrap_or_default();
    let meshnet = super::control::fetch_status()
        .map(|status| status.meshnet)
        .unwrap_or_default();
    let snapshot = dashboard::collect_snapshot(&routes, proxy_port, "pm", &meshnet.services)?;

    let mut rows: Vec<Row> = snapshot
        .apps
        .iter()
        .filter(|app| all || app.status.is_process_running())
        .map(Row::from_app)
        .collect();
    // The API orders by mode first, which suits a grouped page. A flat table
    // reads better with a project's services adjacent and alphabetical.
    rows.sort_by(|left, right| left.sort_key().cmp(&right.sort_key()));

    if snapshot.degraded {
        eprintln!(
            "{} port allocations could not be read; services that have never run are missing",
            "!".yellow()
        );
    }

    let counts = Counts::of(&snapshot.apps);
    if rows.is_empty() {
        print_empty(all);
    } else {
        print_rows(&rows);
    }
    print_summary(&counts, all);

    if counts.running > 0 && daemon::check_alive()?.is_none() {
        println!();
        println!(
            "{} daemon not running — the URLs above will not resolve until {}",
            "!".yellow(),
            "pm proxy start".dimmed()
        );
    }

    Ok(())
}

// ── Row projection ──

struct Row {
    app: String,
    kind: String,
    pid: String,
    port: String,
    status: AppStatus,
    url: String,
}

impl Row {
    fn from_app(app: &DashboardApp) -> Self {
        Self {
            app: format!("{}/{}/{}", app.workspace, app.project, app.service),
            kind: kind_label(app).to_string(),
            pid: live_pid(app)
                .map(|pid| pid.to_string())
                .unwrap_or_else(dash),
            port: app
                .upstream_port
                .map(|port| port.to_string())
                .unwrap_or_else(dash),
            status: app.status,
            url: display_url(app).map(str::to_string).unwrap_or_else(dash),
        }
    }

    fn sort_key(&self) -> (&str, &str) {
        (self.app.as_str(), self.pid.as_str())
    }
}

/// A stale record keeps the PID of the process that died, and PIDs are reused.
/// Printing one under a column headed PID invites signalling whatever now holds
/// that number, so a row that is not running reports no PID at all. The number
/// stays in the API payload, where it is labelled by an explicit stale status.
fn live_pid(app: &DashboardApp) -> Option<u32> {
    app.pid.filter(|_| app.status.is_process_running())
}

fn dash() -> String {
    "—".to_string()
}

/// A foreground process has no port allocation and therefore no declared kind,
/// so the column reports what it actually is rather than an empty cell that
/// would read as missing data.
fn kind_label(app: &DashboardApp) -> &'static str {
    match app.kind {
        Some(PortKind::Frontend) => "frontend",
        Some(PortKind::Backend) => "backend",
        Some(PortKind::Database) => "database",
        Some(PortKind::Redis) => "redis",
        Some(PortKind::Infra) => "infra",
        None if app.mode == Some(ProcessMode::Foreground) => "foreground",
        None => "unknown",
    }
}

pub(super) fn status_label(status: AppStatus) -> &'static str {
    match status {
        AppStatus::Queued => "queued",
        AppStatus::Starting => "starting",
        AppStatus::Stopping => "stopping",
        AppStatus::Stopped => "stopped",
        AppStatus::Failed => "failed",
        AppStatus::Running => "running",
        AppStatus::RouteMissing => "no route",
        AppStatus::RouteMismatch => "route mismatch",
        AppStatus::Stale => "stopped",
        AppStatus::NotStarted => "never started",
    }
}

/// Prefer an active Meshnet listener, then the local route.
fn display_url(app: &DashboardApp) -> Option<&str> {
    if !app.status.is_process_running() {
        return None;
    }
    app.meshnet_urls
        .first()
        .map(String::as_str)
        .or(app.url.as_deref())
}

// ── Rendering ──

fn print_rows(rows: &[Row]) {
    let app_width = column_width(rows.iter().map(|row| row.app.as_str()), "APP");
    let kind_width = column_width(rows.iter().map(|row| row.kind.as_str()), "KIND");
    let pid_width = column_width(rows.iter().map(|row| row.pid.as_str()), "PID");
    let port_width = column_width(rows.iter().map(|row| row.port.as_str()), "PORT");
    let status_width = column_width(rows.iter().map(|row| status_label(row.status)), "STATUS");

    println!();
    println!(
        "{}",
        format!(
            "  {:<app_width$}  {:<kind_width$}  {:<pid_width$}  {:<port_width$}  {:<status_width$}  URL",
            "APP", "KIND", "PID", "PORT", "STATUS",
        )
        .dimmed()
    );

    for row in rows {
        let status = format!("{:<status_width$}", status_label(row.status));
        println!(
            "  {:<app_width$}  {:<kind_width$}  {:<pid_width$}  {:<port_width$}  {}  {}",
            row.app,
            row.kind,
            row.pid,
            row.port,
            colorize_status(row.status, status),
            row.url
        );
    }
}

/// Padding is applied before colouring so the ANSI escapes sit outside the
/// cell; colouring first would make every width calculation count them.
pub(super) fn colorize_status(status: AppStatus, padded: String) -> String {
    match status {
        AppStatus::Running => padded.green().to_string(),
        AppStatus::RouteMissing
        | AppStatus::RouteMismatch
        | AppStatus::Queued
        | AppStatus::Starting
        | AppStatus::Stopping
        | AppStatus::Failed => padded.yellow().to_string(),
        AppStatus::Stale | AppStatus::NotStarted | AppStatus::Stopped => {
            padded.dimmed().to_string()
        }
    }
}

pub(super) fn column_width<'a>(values: impl Iterator<Item = &'a str>, header: &str) -> usize {
    values
        .map(|value| value.chars().count())
        .chain(std::iter::once(header.chars().count()))
        .max()
        .unwrap_or_else(|| header.chars().count())
}

fn print_empty(all: bool) {
    println!();
    if all {
        println!("  {}", "(no apps declared or running)".dimmed());
    } else {
        println!("  {}", "(no apps running)".dimmed());
    }
}

/// Counts every managed service, not only the listed rows, so the default view
/// can say what it is holding back. Nothing is printed when the empty state has
/// already said the same thing — a tally of zeros is noise, not confirmation.
fn print_summary(counts: &Counts, all: bool) {
    let hidden = counts.stopped + counts.never_started;
    if all {
        if counts.running + hidden == 0 {
            return;
        }
        println!();
        println!(
            "{} running · {} stopped · {} never started",
            counts.running, counts.stopped, counts.never_started
        );
        return;
    }

    if counts.running + hidden == 0 {
        return;
    }
    let reveal = format!("{hidden} not running — pm proxy list --all");
    println!();
    match (counts.running, hidden) {
        (0, _) => println!("{}", reveal.dimmed()),
        (running, 0) => println!("{running} running"),
        (running, _) => println!("{running} running {}", format!("({reveal})").dimmed()),
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Counts {
    running: usize,
    stopped: usize,
    never_started: usize,
}

impl Counts {
    fn of(apps: &[DashboardApp]) -> Self {
        let mut counts = Self::default();
        for app in apps {
            match app.state {
                AppLifecycle::Running => counts.running += 1,
                AppLifecycle::Stopped
                | AppLifecycle::Queued
                | AppLifecycle::Starting
                | AppLifecycle::Stopping
                | AppLifecycle::Failed => counts.stopped += 1,
                AppLifecycle::NeverStarted => counts.never_started += 1,
            }
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(service: &str, status: AppStatus, state: AppLifecycle) -> DashboardApp {
        DashboardApp {
            workspace: "personal".to_string(),
            project: "blog".to_string(),
            service: service.to_string(),
            kind: Some(PortKind::Frontend),
            mode: Some(ProcessMode::Background),
            pid: Some(4242),
            upstream_port: Some(17790),
            started_at: None,
            url: Some("http://front.blog.personal.localhost:7100/".to_string()),
            meshnet_urls: Vec::new(),
            error: None,
            status,
            state,
        }
    }

    fn visible(apps: &[DashboardApp], all: bool) -> Vec<String> {
        apps.iter()
            .filter(|app| all || app.status.is_process_running())
            .map(|app| app.service.clone())
            .collect()
    }

    #[test]
    fn default_view_hides_stopped_and_never_started() {
        let apps = vec![
            app("front", AppStatus::Running, AppLifecycle::Running),
            app("back", AppStatus::Stale, AppLifecycle::Stopped),
            app("admin", AppStatus::NotStarted, AppLifecycle::NeverStarted),
        ];
        assert_eq!(visible(&apps, false), vec!["front".to_string()]);
    }

    #[test]
    fn all_view_includes_every_lifecycle() {
        let apps = vec![
            app("front", AppStatus::Running, AppLifecycle::Running),
            app("back", AppStatus::Stale, AppLifecycle::Stopped),
            app("admin", AppStatus::NotStarted, AppLifecycle::NeverStarted),
        ];
        assert_eq!(
            visible(&apps, true),
            vec!["front".to_string(), "back".to_string(), "admin".to_string()]
        );
    }

    /// A routing fault is not a liveness fault, so the default view must still
    /// show the process — that is the case the user needs to see most.
    #[test]
    fn default_view_keeps_running_processes_with_broken_routes() {
        let apps = vec![
            app("front", AppStatus::RouteMissing, AppLifecycle::Running),
            app("back", AppStatus::RouteMismatch, AppLifecycle::Running),
        ];
        assert_eq!(
            visible(&apps, false),
            vec!["front".to_string(), "back".to_string()]
        );
    }

    #[test]
    fn meshnet_url_is_preferred_over_the_local_hostname() {
        let mut running = app("front", AppStatus::Running, AppLifecycle::Running);
        running.meshnet_urls = vec!["http://box.nord:17790/".to_string()];
        assert_eq!(display_url(&running), Some("http://box.nord:17790/"));
    }

    #[test]
    fn local_hostname_is_used_when_no_meshnet_mapping_exists() {
        let running = app("front", AppStatus::Running, AppLifecycle::Running);
        assert_eq!(
            display_url(&running),
            Some("http://front.blog.personal.localhost:7100/")
        );
    }

    #[test]
    fn a_service_without_any_url_renders_a_placeholder_not_an_empty_cell() {
        let mut stopped = app("front", AppStatus::Stale, AppLifecycle::Stopped);
        stopped.url = None;
        assert_eq!(display_url(&stopped), None);
        assert_eq!(Row::from_app(&stopped).url, "—");
    }

    /// A never-started service has no PID, and an omitted value must not be
    /// printed as something that could be mistaken for one.
    #[test]
    fn missing_pid_renders_a_placeholder() {
        let mut declared = app("front", AppStatus::NotStarted, AppLifecycle::NeverStarted);
        declared.pid = None;
        assert_eq!(Row::from_app(&declared).pid, "—");
    }

    /// The stale record still carries the dead process's PID. PIDs are reused,
    /// so the table must not offer it as though it could be signalled.
    #[test]
    fn stale_records_do_not_print_the_dead_pid() {
        let stopped = app("front", AppStatus::Stale, AppLifecycle::Stopped);
        assert_eq!(stopped.pid, Some(4242));
        assert_eq!(Row::from_app(&stopped).pid, "—");
    }

    #[test]
    fn a_running_process_prints_its_pid() {
        let running = app("front", AppStatus::Running, AppLifecycle::Running);
        assert_eq!(Row::from_app(&running).pid, "4242");
    }

    #[test]
    fn declared_port_is_reported_for_a_service_that_has_never_run() {
        let mut declared = app("front", AppStatus::NotStarted, AppLifecycle::NeverStarted);
        declared.pid = None;
        assert_eq!(Row::from_app(&declared).port, "17790");
    }

    #[test]
    fn foreground_process_reports_its_mode_as_its_kind() {
        let mut foreground = app("pnpm", AppStatus::Running, AppLifecycle::Running);
        foreground.kind = None;
        foreground.mode = Some(ProcessMode::Foreground);
        assert_eq!(kind_label(&foreground), "foreground");
    }

    #[test]
    fn untracked_background_process_without_a_declaration_is_unknown() {
        let mut untracked = app("front", AppStatus::Running, AppLifecycle::Running);
        untracked.kind = None;
        assert_eq!(kind_label(&untracked), "unknown");
    }

    #[test]
    fn rows_sort_by_qualified_app_name() {
        let mut rows: Vec<Row> = [
            app("front", AppStatus::Running, AppLifecycle::Running),
            app("back", AppStatus::Running, AppLifecycle::Running),
            app("admin", AppStatus::Running, AppLifecycle::Running),
        ]
        .iter()
        .map(Row::from_app)
        .collect();
        rows.sort_by(|left, right| left.sort_key().cmp(&right.sort_key()));
        let names: Vec<&str> = rows.iter().map(|row| row.app.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "personal/blog/admin",
                "personal/blog/back",
                "personal/blog/front"
            ]
        );
    }

    #[test]
    fn counts_partition_every_app_by_lifecycle() {
        let apps = vec![
            app("front", AppStatus::Running, AppLifecycle::Running),
            app("back", AppStatus::RouteMissing, AppLifecycle::Running),
            app("worker", AppStatus::Stale, AppLifecycle::Stopped),
            app("admin", AppStatus::NotStarted, AppLifecycle::NeverStarted),
        ];
        assert_eq!(
            Counts::of(&apps),
            Counts {
                running: 2,
                stopped: 1,
                never_started: 1,
            }
        );
    }

    #[test]
    fn column_width_never_shrinks_below_its_header() {
        assert_eq!(column_width(["a", "bb"].into_iter(), "STATUS"), 6);
        assert_eq!(column_width(["running long"].into_iter(), "STATUS"), 12);
        assert_eq!(column_width(std::iter::empty(), "PORT"), 4);
    }
}
