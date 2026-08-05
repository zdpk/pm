use super::config::{PRODUCT_DESCRIPTOR_LIMIT, parse_product_config};
use super::model::{Diagnostic, DiagnosticSeverity, ProductState, ProjectPortfolioEntry};
use super::root::{
    DescendantError, EffectiveRoot, ExpectedPathKind, read_bounded_descendant, resolve_descendant,
    resolve_effective_root, resolve_existing_path,
};
use super::scanner::{ProjectScanner, ScanOptions};
use crate::config::{load_config, load_manifest_read_only};
use crate::models::{Config, Manifest, Project};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, UNIX_EPOCH};

pub const PROJECTS_SCHEMA_VERSION: u8 = 1;
pub const PORTFOLIO_CACHE_TTL: Duration = Duration::from_secs(30);
const FINGERPRINT_ENTRY_LIMIT: usize = 10_000;
const LOG_DIAGNOSTIC_CODE_LIMIT: usize = 16;
const LOG_CLI_FAILURE_CODE_LIMIT: usize = 8;
const LOG_DIAGNOSTIC_CODE_LENGTH_LIMIT: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectPortfolioSummary {
    pub project_count: usize,
    pub configured_count: usize,
    pub active_change_count: usize,
    pub attention_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectPortfolioSnapshot {
    pub schema_version: u8,
    pub generated_at: DateTime<Utc>,
    pub stale: bool,
    pub summary: ProjectPortfolioSummary,
    pub projects: Vec<ProjectPortfolioEntry>,
    pub diagnostics: Vec<Diagnostic>,
}

impl ProjectPortfolioSnapshot {
    pub fn from_projects(projects: Vec<ProjectPortfolioEntry>) -> Self {
        let summary = ProjectPortfolioSummary::from_projects(&projects);
        Self {
            schema_version: PROJECTS_SCHEMA_VERSION,
            generated_at: Utc::now(),
            stale: false,
            summary,
            projects,
            diagnostics: Vec::new(),
        }
    }

    fn stale_after_refresh_failure(&self) -> Self {
        let mut snapshot = self.clone();
        snapshot.stale = true;
        if !snapshot
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "portfolio.refresh_failed")
        {
            snapshot.diagnostics.push(Diagnostic::warning(
                "portfolio.refresh_failed",
                "Project planning data could not be refreshed; showing the last known snapshot.",
            ));
        }
        snapshot
    }
}

impl ProjectPortfolioSummary {
    fn from_projects(projects: &[ProjectPortfolioEntry]) -> Self {
        Self {
            project_count: projects.len(),
            configured_count: projects
                .iter()
                .filter(|project| project.product.state == ProductState::Configured)
                .count(),
            active_change_count: projects
                .iter()
                .map(|project| project.planning.active_changes.len())
                .sum(),
            attention_count: projects
                .iter()
                .filter(|project| project_needs_attention(project))
                .count(),
        }
    }
}

fn project_needs_attention(project: &ProjectPortfolioEntry) -> bool {
    let needs_attention = |diagnostic: &Diagnostic| {
        matches!(
            diagnostic.severity,
            DiagnosticSeverity::Warning | DiagnosticSeverity::Error
        )
    };

    project.diagnostics.iter().any(needs_attention)
        || project.planning.diagnostics.iter().any(needs_attention)
        || project
            .planning
            .capabilities
            .iter()
            .flat_map(|capability| &capability.diagnostics)
            .any(needs_attention)
        || project
            .planning
            .active_changes
            .iter()
            .flat_map(|change| &change.diagnostics)
            .any(needs_attention)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ProjectFingerprint(u64);

#[derive(Debug, Clone)]
struct CachedProject {
    fingerprint: ProjectFingerprint,
    entry: ProjectPortfolioEntry,
}

struct IncrementalScan {
    snapshot: ProjectPortfolioSnapshot,
    projects: BTreeMap<String, CachedProject>,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct PlanningScanLogSummary {
    projects: u64,
    active_changes: u64,
    archived_changes: u64,
    diagnostics_info: u64,
    diagnostics_warning: u64,
    diagnostics_error: u64,
    diagnostic_codes: BTreeMap<String, u64>,
    diagnostic_codes_truncated: bool,
    cli_failure_codes: BTreeMap<String, u64>,
    cli_failure_codes_truncated: bool,
}

impl PlanningScanLogSummary {
    fn from_snapshot(snapshot: &ProjectPortfolioSnapshot) -> Self {
        let mut summary = Self {
            projects: bounded_count(snapshot.projects.len()),
            active_changes: snapshot.projects.iter().fold(0, |count, project| {
                count.saturating_add(bounded_count(project.planning.active_changes.len()))
            }),
            archived_changes: snapshot.projects.iter().fold(0, |count, project| {
                count.saturating_add(bounded_count(project.planning.archived_count))
            }),
            ..Self::default()
        };

        for diagnostic in &snapshot.diagnostics {
            summary.observe_diagnostic(diagnostic);
        }
        for project in &snapshot.projects {
            for diagnostic in &project.diagnostics {
                summary.observe_diagnostic(diagnostic);
            }
            for diagnostic in &project.planning.diagnostics {
                summary.observe_diagnostic(diagnostic);
            }
            for capability in &project.planning.capabilities {
                for diagnostic in &capability.diagnostics {
                    summary.observe_diagnostic(diagnostic);
                }
            }
            for change in &project.planning.active_changes {
                for diagnostic in &change.diagnostics {
                    summary.observe_diagnostic(diagnostic);
                }
            }
        }

        summary
    }

    fn observe_diagnostic(&mut self, diagnostic: &Diagnostic) {
        match diagnostic.severity {
            DiagnosticSeverity::Info => {
                self.diagnostics_info = self.diagnostics_info.saturating_add(1);
            }
            DiagnosticSeverity::Warning => {
                self.diagnostics_warning = self.diagnostics_warning.saturating_add(1);
            }
            DiagnosticSeverity::Error => {
                self.diagnostics_error = self.diagnostics_error.saturating_add(1);
            }
        }

        let code = sanitized_log_code(&diagnostic.code);
        insert_bounded_code(
            &mut self.diagnostic_codes,
            &mut self.diagnostic_codes_truncated,
            code,
            LOG_DIAGNOSTIC_CODE_LIMIT,
        );
        if code.starts_with("openspec.cli_") {
            insert_bounded_code(
                &mut self.cli_failure_codes,
                &mut self.cli_failure_codes_truncated,
                code,
                LOG_CLI_FAILURE_CODE_LIMIT,
            );
        }
    }

    fn changes(&self) -> u64 {
        self.active_changes.saturating_add(self.archived_changes)
    }
}

#[derive(Default)]
struct CacheState {
    last_good: Option<ProjectPortfolioSnapshot>,
    last_attempt: Option<Instant>,
    last_attempt_failed: bool,
    projects: BTreeMap<String, CachedProject>,
    refresh_generation: u64,
}

/// Daemon-scoped, in-memory planning snapshot cache.
///
/// `get_or_refresh` is synchronous by design. HTTP callers must execute it
/// through `tokio::task::spawn_blocking`; synchronous CLI callers may invoke it
/// directly. The mutex remains held during refresh, which provides single-flight
/// behavior without blocking a Tokio worker thread.
pub struct PortfolioCache {
    ttl: Duration,
    options: ScanOptions,
    state: Mutex<CacheState>,
    published_generation: AtomicU64,
}

impl PortfolioCache {
    pub fn new(options: ScanOptions) -> Self {
        Self::with_ttl(options, PORTFOLIO_CACHE_TTL)
    }

    fn with_ttl(options: ScanOptions, ttl: Duration) -> Self {
        Self {
            ttl,
            options,
            state: Mutex::new(CacheState::default()),
            published_generation: AtomicU64::new(0),
        }
    }

    pub fn get_or_refresh(&self) -> Result<ProjectPortfolioSnapshot> {
        self.refresh(false)
    }

    /// Bypass the TTL unless another refresh was already in flight when this
    /// request arrived. Concurrent revalidation requests share that result.
    pub fn revalidate(&self) -> Result<ProjectPortfolioSnapshot> {
        self.refresh(true)
    }

    fn refresh(&self, revalidate: bool) -> Result<ProjectPortfolioSnapshot> {
        let started = Instant::now();
        let observed_generation = self.published_generation.load(Ordering::Acquire);
        let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        let shared_revalidation = revalidate && state.refresh_generation != observed_generation;
        let cached = if shared_revalidation {
            Self::latest_result(&state)
        } else if revalidate {
            None
        } else {
            self.cached_result(&state)
        };
        if let Some(cached) = cached {
            log_planning_scan_completion(started, revalidate, true, shared_revalidation, &cached);
            return cached;
        }

        log_planning_scan_start(revalidate);
        let result = match self.scan_now(&state.projects) {
            Ok(scan) => {
                state.projects = scan.projects;
                Ok(Self::record_success(&mut state, scan.snapshot))
            }
            Err(error) => Self::record_failure(&mut state, error),
        };
        let generation = Self::advance_generation(&mut state);
        drop(state);
        self.published_generation
            .store(generation, Ordering::Release);
        log_planning_scan_completion(started, revalidate, false, false, &result);
        result
    }

    fn scan_now(&self, previous: &BTreeMap<String, CachedProject>) -> Result<IncrementalScan> {
        let config = load_config().context("loading PM configuration for project planning")?;
        let manifest =
            load_manifest_read_only().context("loading PM manifest for project planning")?;
        let options = resolved_scan_options(&config, &self.options);
        let scanner = ProjectScanner::new(options.clone());
        Ok(scan_manifest_incremental(
            &config,
            &manifest,
            &options,
            previous,
            |project| scanner.scan_project(&config, project),
        ))
    }

    #[cfg(test)]
    fn get_or_refresh_with<F>(&self, refresh: F) -> Result<ProjectPortfolioSnapshot>
    where
        F: FnOnce() -> Result<ProjectPortfolioSnapshot>,
    {
        self.get_or_refresh_with_mode(false, refresh)
    }

    #[cfg(test)]
    fn revalidate_with<F>(&self, refresh: F) -> Result<ProjectPortfolioSnapshot>
    where
        F: FnOnce() -> Result<ProjectPortfolioSnapshot>,
    {
        self.get_or_refresh_with_mode(true, refresh)
    }

    #[cfg(test)]
    fn get_or_refresh_with_mode<F>(
        &self,
        revalidate: bool,
        refresh: F,
    ) -> Result<ProjectPortfolioSnapshot>
    where
        F: FnOnce() -> Result<ProjectPortfolioSnapshot>,
    {
        let started = Instant::now();
        let observed_generation = self.published_generation.load(Ordering::Acquire);
        let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        let shared_revalidation = revalidate && state.refresh_generation != observed_generation;
        let cached = if shared_revalidation {
            Self::latest_result(&state)
        } else if revalidate {
            None
        } else {
            self.cached_result(&state)
        };
        if let Some(cached) = cached {
            log_planning_scan_completion(started, revalidate, true, shared_revalidation, &cached);
            return cached;
        }

        log_planning_scan_start(revalidate);
        let result = match refresh() {
            Ok(snapshot) => Ok(Self::record_success(&mut state, snapshot)),
            Err(error) => Self::record_failure(&mut state, error),
        };
        let generation = Self::advance_generation(&mut state);
        drop(state);
        self.published_generation
            .store(generation, Ordering::Release);
        log_planning_scan_completion(started, revalidate, false, false, &result);
        result
    }

    fn cached_result(&self, state: &CacheState) -> Option<Result<ProjectPortfolioSnapshot>> {
        if !state
            .last_attempt
            .is_some_and(|attempt| attempt.elapsed() < self.ttl)
        {
            return None;
        }
        Self::latest_result(state)
    }

    fn latest_result(state: &CacheState) -> Option<Result<ProjectPortfolioSnapshot>> {
        match (&state.last_good, state.last_attempt_failed) {
            (Some(snapshot), true) => Some(Ok(snapshot.stale_after_refresh_failure())),
            (Some(snapshot), false) => Some(Ok(snapshot.clone())),
            (None, true) => Some(Err(anyhow::anyhow!(
                "project portfolio refresh is temporarily unavailable"
            ))),
            (None, false) => None,
        }
    }

    fn advance_generation(state: &mut CacheState) -> u64 {
        state.refresh_generation = state.refresh_generation.wrapping_add(1);
        state.refresh_generation
    }

    fn record_success(
        state: &mut CacheState,
        snapshot: ProjectPortfolioSnapshot,
    ) -> ProjectPortfolioSnapshot {
        state.last_good = Some(snapshot.clone());
        state.last_attempt = Some(Instant::now());
        state.last_attempt_failed = false;
        snapshot
    }

    fn record_failure(
        state: &mut CacheState,
        error: anyhow::Error,
    ) -> Result<ProjectPortfolioSnapshot> {
        state.last_attempt = Some(Instant::now());
        state.last_attempt_failed = true;
        if let Some(snapshot) = &state.last_good {
            Ok(snapshot.stale_after_refresh_failure())
        } else {
            Err(error)
        }
    }
}

fn bounded_count(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

fn sanitized_log_code(code: &str) -> &str {
    if !code.is_empty()
        && code.len() <= LOG_DIAGNOSTIC_CODE_LENGTH_LIMIT
        && code.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-')
        })
    {
        code
    } else {
        "diagnostic.invalid_code"
    }
}

fn insert_bounded_code(
    codes: &mut BTreeMap<String, u64>,
    truncated: &mut bool,
    code: &str,
    limit: usize,
) {
    if let Some(count) = codes.get_mut(code) {
        *count = count.saturating_add(1);
    } else if codes.len() < limit {
        codes.insert(code.to_owned(), 1);
    } else {
        *truncated = true;
    }
}

fn formatted_log_codes(codes: &BTreeMap<String, u64>) -> String {
    if codes.is_empty() {
        return "none".to_owned();
    }
    codes
        .iter()
        .map(|(code, count)| format!("{code}:{count}"))
        .collect::<Vec<_>>()
        .join(",")
}

fn planning_scan_completion_line(
    started: Instant,
    revalidate: bool,
    cache_hit: bool,
    shared: bool,
    result: &Result<ProjectPortfolioSnapshot>,
) -> String {
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let (outcome, summary) = match result {
        Ok(snapshot) => (
            if snapshot.stale { "stale" } else { "fresh" },
            PlanningScanLogSummary::from_snapshot(snapshot),
        ),
        Err(_) => ("error", PlanningScanLogSummary::default()),
    };

    format!(
        "pm-daemon: planning_scan event=complete request={} cache={} shared={} outcome={} duration_ms={} projects={} changes={} active_changes={} archived_changes={} diagnostics_info={} diagnostics_warning={} diagnostics_error={} diagnostic_codes={} diagnostic_codes_truncated={} openspec_cli_failures={} openspec_cli_failures_truncated={}",
        if revalidate { "revalidate" } else { "read" },
        if cache_hit { "hit" } else { "miss" },
        shared,
        outcome,
        duration_ms,
        summary.projects,
        summary.changes(),
        summary.active_changes,
        summary.archived_changes,
        summary.diagnostics_info,
        summary.diagnostics_warning,
        summary.diagnostics_error,
        formatted_log_codes(&summary.diagnostic_codes),
        summary.diagnostic_codes_truncated,
        formatted_log_codes(&summary.cli_failure_codes),
        summary.cli_failure_codes_truncated,
    )
}

fn log_planning_scan_start(revalidate: bool) {
    eprintln!(
        "pm-daemon: planning_scan event=start request={} cache=miss",
        if revalidate { "revalidate" } else { "read" }
    );
}

fn log_planning_scan_completion(
    started: Instant,
    revalidate: bool,
    cache_hit: bool,
    shared: bool,
    result: &Result<ProjectPortfolioSnapshot>,
) {
    eprintln!(
        "{}",
        planning_scan_completion_line(started, revalidate, cache_hit, shared, result)
    );
}

fn resolved_scan_options(config: &Config, options: &ScanOptions) -> ScanOptions {
    let mut resolved = options.clone();
    resolved.config_repo_root =
        ProjectScanner::new(options.clone()).resolved_config_repo_root(config);
    resolved
}

fn scan_manifest_incremental<F>(
    config: &Config,
    manifest: &Manifest,
    options: &ScanOptions,
    previous: &BTreeMap<String, CachedProject>,
    mut scan_project: F,
) -> IncrementalScan
where
    F: FnMut(&Project) -> ProjectPortfolioEntry,
{
    let system_workspaces: BTreeSet<&str> = manifest
        .workspaces
        .iter()
        .filter(|workspace| workspace.is_system())
        .map(|workspace| workspace.name.as_str())
        .collect();
    let mut manifest_projects = BTreeMap::new();
    let mut duplicates = BTreeSet::new();

    for project in &manifest.projects {
        if project.workspace.starts_with('.')
            || system_workspaces.contains(project.workspace.as_str())
        {
            continue;
        }
        let id = format!("{}/{}", project.workspace, project.name);
        match manifest_projects.entry(id.clone()) {
            Entry::Vacant(entry) => {
                entry.insert(project);
            }
            Entry::Occupied(_) => {
                duplicates.insert(id);
            }
        }
    }

    let mut projects = Vec::with_capacity(manifest_projects.len());
    let mut cached_projects = BTreeMap::new();
    for (id, project) in manifest_projects {
        let fingerprint =
            fingerprint_project(config, project, options, duplicates.contains(&id)).ok();
        let mut entry = match (fingerprint, previous.get(&id)) {
            (Some(current), Some(cached)) if cached.fingerprint == current => cached.entry.clone(),
            _ => scan_project(project),
        };

        entry
            .diagnostics
            .retain(|diagnostic| diagnostic.code != "manifest.duplicate_project");
        if duplicates.contains(&id) {
            entry.diagnostics.push(Diagnostic::error(
                "manifest.duplicate_project",
                "The manifest contains duplicate entries for this project identity.",
            ));
        }

        if let Some(fingerprint) = fingerprint {
            cached_projects.insert(
                id,
                CachedProject {
                    fingerprint,
                    entry: entry.clone(),
                },
            );
        }
        projects.push(entry);
    }

    IncrementalScan {
        snapshot: ProjectPortfolioSnapshot::from_projects(projects),
        projects: cached_projects,
    }
}

#[derive(Debug, Clone, Copy)]
enum FingerprintError {
    Unavailable,
    EntryLimit,
}

#[derive(Debug)]
enum SourcePath {
    Present(PathBuf),
    Missing,
    Invalid,
}

struct FingerprintBuilder {
    hasher: DefaultHasher,
    entries: usize,
}

impl FingerprintBuilder {
    fn new() -> Self {
        Self {
            hasher: DefaultHasher::new(),
            entries: 0,
        }
    }

    fn bump_entry(&mut self) -> std::result::Result<(), FingerprintError> {
        self.entries += 1;
        if self.entries > FINGERPRINT_ENTRY_LIMIT {
            return Err(FingerprintError::EntryLimit);
        }
        Ok(())
    }

    fn finish(self) -> ProjectFingerprint {
        ProjectFingerprint(self.hasher.finish())
    }
}

fn fingerprint_project(
    config: &Config,
    project: &Project,
    options: &ScanOptions,
    duplicate: bool,
) -> std::result::Result<ProjectFingerprint, FingerprintError> {
    let mut fingerprint = FingerprintBuilder::new();
    config.base_root.hash(&mut fingerprint.hasher);
    duplicate.hash(&mut fingerprint.hasher);
    serde_json::to_vec(project)
        .map_err(|_| FingerprintError::Unavailable)?
        .hash(&mut fingerprint.hasher);

    let resolution = resolve_effective_root(config, project);
    root_state_code(resolution.state).hash(&mut fingerprint.hasher);
    let Some(root) = resolution.root else {
        return Ok(fingerprint.finish());
    };

    let descriptor = fingerprint_fixed_source(
        &root,
        &root.path().join(".pm").join("product.yaml"),
        ExpectedPathKind::File,
        &mut fingerprint,
    )?;
    let technical = fingerprint_fixed_source(
        &root,
        &root.path().join(".project.yaml"),
        ExpectedPathKind::File,
        &mut fingerprint,
    )?;

    let mut inferred_planning = false;
    let mut configured_planning = None;
    if let SourcePath::Present(path) = &descriptor {
        let read = read_bounded_descendant(root.path(), path, PRODUCT_DESCRIPTOR_LIMIT)
            .map_err(|_| FingerprintError::Unavailable)?;
        if let Ok(product) = parse_product_config(&read.bytes) {
            product.prd.as_str().hash(&mut fingerprint.hasher);
            fingerprint_descendant(
                &root,
                &product.prd,
                ExpectedPathKind::File,
                &mut fingerprint,
            )?;
            if let Some(planning) = product.planning {
                planning.root.as_str().hash(&mut fingerprint.hasher);
                configured_planning = Some(planning.root);
            }
        }
    } else if matches!(descriptor, SourcePath::Missing) {
        inferred_planning = true;
    }

    fingerprint_guide_source(
        &root,
        project,
        options.config_repo_root.as_deref(),
        &technical,
        &mut fingerprint,
    )?;

    if let Some(relative) = configured_planning {
        let provider = fingerprint_descendant(
            &root,
            &relative,
            ExpectedPathKind::Directory,
            &mut fingerprint,
        )?;
        if let SourcePath::Present(provider) = provider {
            fingerprint_openspec(&root, &provider, &mut fingerprint)?;
        }
    } else if inferred_planning {
        fingerprint_inferred_openspec(&root, &mut fingerprint)?;
    }

    Ok(fingerprint.finish())
}

fn fingerprint_fixed_source(
    root: &EffectiveRoot,
    candidate: &Path,
    expected: ExpectedPathKind,
    fingerprint: &mut FingerprintBuilder,
) -> std::result::Result<SourcePath, FingerprintError> {
    fingerprint_resolution(
        root,
        resolve_existing_path(root.path(), candidate, expected),
        fingerprint,
    )
}

fn fingerprint_descendant(
    root: &EffectiveRoot,
    relative: &super::config::SafeRelativePath,
    expected: ExpectedPathKind,
    fingerprint: &mut FingerprintBuilder,
) -> std::result::Result<SourcePath, FingerprintError> {
    fingerprint_resolution(
        root,
        resolve_descendant(root, relative, expected),
        fingerprint,
    )
}

fn fingerprint_resolution(
    root: &EffectiveRoot,
    resolution: std::result::Result<PathBuf, DescendantError>,
    fingerprint: &mut FingerprintBuilder,
) -> std::result::Result<SourcePath, FingerprintError> {
    match resolution {
        Ok(path) => {
            0u8.hash(&mut fingerprint.hasher);
            path.strip_prefix(root.path())
                .map_err(|_| FingerprintError::Unavailable)?
                .hash(&mut fingerprint.hasher);
            fingerprint_metadata(&path, fingerprint)?;
            Ok(SourcePath::Present(path))
        }
        Err(DescendantError::Missing) => {
            1u8.hash(&mut fingerprint.hasher);
            Ok(SourcePath::Missing)
        }
        Err(DescendantError::EscapesRoot) => {
            2u8.hash(&mut fingerprint.hasher);
            Ok(SourcePath::Invalid)
        }
        Err(DescendantError::NotFile) => {
            3u8.hash(&mut fingerprint.hasher);
            Ok(SourcePath::Invalid)
        }
        Err(DescendantError::NotDirectory) => {
            4u8.hash(&mut fingerprint.hasher);
            Ok(SourcePath::Invalid)
        }
        Err(DescendantError::Unreadable) => Err(FingerprintError::Unavailable),
    }
}

fn fingerprint_metadata(
    path: &Path,
    fingerprint: &mut FingerprintBuilder,
) -> std::result::Result<(), FingerprintError> {
    let metadata = fs::metadata(path).map_err(|_| FingerprintError::Unavailable)?;
    metadata.len().hash(&mut fingerprint.hasher);
    metadata.is_file().hash(&mut fingerprint.hasher);
    metadata.is_dir().hash(&mut fingerprint.hasher);
    metadata
        .permissions()
        .readonly()
        .hash(&mut fingerprint.hasher);
    match metadata.modified() {
        Ok(modified) => match modified.duration_since(UNIX_EPOCH) {
            Ok(duration) => {
                duration.as_secs().hash(&mut fingerprint.hasher);
                duration.subsec_nanos().hash(&mut fingerprint.hasher);
            }
            Err(_) => 0u8.hash(&mut fingerprint.hasher),
        },
        Err(_) => return Err(FingerprintError::Unavailable),
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        metadata.dev().hash(&mut fingerprint.hasher);
        metadata.ino().hash(&mut fingerprint.hasher);
        metadata.mode().hash(&mut fingerprint.hasher);
    }
    Ok(())
}

fn fingerprint_guide_source(
    root: &EffectiveRoot,
    project: &Project,
    config_repo_root: Option<&Path>,
    technical: &SourcePath,
    fingerprint: &mut FingerprintBuilder,
) -> std::result::Result<(), FingerprintError> {
    let Some(config_repo_root) = config_repo_root else {
        return Ok(());
    };

    let from_project_yaml = if let SourcePath::Present(path) = technical {
        read_bounded_descendant(root.path(), path, super::technical::PROJECT_CONFIG_LIMIT)
            .ok()
            .and_then(|read| serde_yaml::from_slice::<crate::project::ProjConfig>(&read.bytes).ok())
            .map(|config| (config.language, config.framework))
    } else {
        None
    };
    let (language, framework) = from_project_yaml
        .or_else(|| {
            project
                .proj
                .as_ref()
                .map(|config| (config.language.clone(), config.framework.clone()))
        })
        .unwrap_or_default();

    if !safe_identifier(&language)
        || framework
            .as_deref()
            .is_some_and(|framework| !safe_identifier(framework))
    {
        return Ok(());
    }
    let guide = match framework {
        Some(framework) => config_repo_root
            .join(&language)
            .join(framework)
            .join("manifest.yaml"),
        None => config_repo_root
            .join(&language)
            .join("common")
            .join("manifest.yaml"),
    };
    fingerprint_external_metadata(&guide, fingerprint)
}

fn safe_identifier(value: &str) -> bool {
    !value.is_empty()
        && !value.contains(['/', '\\'])
        && Path::new(value)
            .components()
            .all(|component| matches!(component, std::path::Component::Normal(_)))
}

fn fingerprint_external_metadata(
    path: &Path,
    fingerprint: &mut FingerprintBuilder,
) -> std::result::Result<(), FingerprintError> {
    match fs::metadata(path) {
        Ok(_) => {
            0u8.hash(&mut fingerprint.hasher);
            fingerprint_metadata(path, fingerprint)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            1u8.hash(&mut fingerprint.hasher);
            Ok(())
        }
        Err(_) => Err(FingerprintError::Unavailable),
    }
}

fn fingerprint_inferred_openspec(
    root: &EffectiveRoot,
    fingerprint: &mut FingerprintBuilder,
) -> std::result::Result<(), FingerprintError> {
    let candidate = root.path().join("openspec");
    let provider =
        fingerprint_fixed_source(root, &candidate, ExpectedPathKind::Directory, fingerprint)?;
    let SourcePath::Present(provider) = provider else {
        return Ok(());
    };

    let mut recognizable = false;
    for marker in ["config.yaml", "specs", "changes"] {
        let marker = fingerprint_fixed_source(
            root,
            &provider.join(marker),
            if marker == "config.yaml" {
                ExpectedPathKind::File
            } else {
                ExpectedPathKind::Directory
            },
            fingerprint,
        )?;
        recognizable |= !matches!(marker, SourcePath::Missing);
    }
    if recognizable {
        fingerprint_openspec(root, &provider, fingerprint)?;
    }
    Ok(())
}

fn fingerprint_openspec(
    root: &EffectiveRoot,
    provider: &Path,
    fingerprint: &mut FingerprintBuilder,
) -> std::result::Result<(), FingerprintError> {
    fingerprint_fixed_source(
        root,
        &provider.join("config.yaml"),
        ExpectedPathKind::File,
        fingerprint,
    )?;

    for capability in
        fingerprint_directory_members(root, &provider.join("specs"), false, fingerprint)?
    {
        if let SourcePath::Present(capability) = capability {
            fingerprint_fixed_source(
                root,
                &capability.join("spec.md"),
                ExpectedPathKind::File,
                fingerprint,
            )?;
        }
    }

    for change in fingerprint_directory_members(root, &provider.join("changes"), true, fingerprint)?
    {
        if let SourcePath::Present(change) = change {
            fingerprint_change(root, &change, fingerprint)?;
        }
    }

    for archived in fingerprint_directory_members(
        root,
        &provider.join("changes").join("archive"),
        false,
        fingerprint,
    )? {
        if let SourcePath::Present(archived) = archived {
            fingerprint_change(root, &archived, fingerprint)?;
        }
    }
    Ok(())
}

fn fingerprint_change(
    root: &EffectiveRoot,
    change: &Path,
    fingerprint: &mut FingerprintBuilder,
) -> std::result::Result<(), FingerprintError> {
    for name in [".openspec.yaml", "proposal.md", "design.md", "tasks.md"] {
        fingerprint_fixed_source(
            root,
            &change.join(name),
            ExpectedPathKind::File,
            fingerprint,
        )?;
    }
    for capability in
        fingerprint_directory_members(root, &change.join("specs"), false, fingerprint)?
    {
        if let SourcePath::Present(capability) = capability {
            fingerprint_fixed_source(
                root,
                &capability.join("spec.md"),
                ExpectedPathKind::File,
                fingerprint,
            )?;
        }
    }
    Ok(())
}

fn fingerprint_directory_members(
    root: &EffectiveRoot,
    candidate: &Path,
    exclude_archive: bool,
    fingerprint: &mut FingerprintBuilder,
) -> std::result::Result<Vec<SourcePath>, FingerprintError> {
    let directory =
        fingerprint_fixed_source(root, candidate, ExpectedPathKind::Directory, fingerprint)?;
    let SourcePath::Present(directory) = directory else {
        return Ok(Vec::new());
    };

    let mut entries = Vec::new();
    for entry in fs::read_dir(&directory).map_err(|_| FingerprintError::Unavailable)? {
        fingerprint.bump_entry()?;
        entries.push(entry.map_err(|_| FingerprintError::Unavailable)?);
    }
    entries.sort_by_key(|entry| entry.file_name());

    let mut directories = Vec::new();
    for entry in entries {
        let name = entry.file_name();
        let name_text = name.to_string_lossy();
        if name_text.starts_with('.') || (exclude_archive && name_text == "archive") {
            continue;
        }
        name.hash(&mut fingerprint.hasher);
        let metadata =
            fs::symlink_metadata(entry.path()).map_err(|_| FingerprintError::Unavailable)?;
        metadata
            .file_type()
            .is_symlink()
            .hash(&mut fingerprint.hasher);
        metadata.is_dir().hash(&mut fingerprint.hasher);
        metadata.is_file().hash(&mut fingerprint.hasher);
        if metadata.file_type().is_symlink() {
            fs::read_link(entry.path())
                .map_err(|_| FingerprintError::Unavailable)?
                .hash(&mut fingerprint.hasher);
            directories.push(SourcePath::Invalid);
        } else if metadata.is_dir() {
            fingerprint_metadata(&entry.path(), fingerprint)?;
            directories.push(SourcePath::Present(entry.path()));
        } else {
            directories.push(SourcePath::Invalid);
        }
    }
    Ok(directories)
}

fn root_state_code(state: super::model::RootState) -> u8 {
    match state {
        super::model::RootState::Available => 0,
        super::model::RootState::Missing => 1,
        super::model::RootState::Unreadable => 2,
        super::model::RootState::InvalidLink => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::super::model::{
        ArtifactState, CapabilitySummary, ChangeSummary, PlanningState, PlanningSummary, PrdState,
        PrdSummary, ProductSummary, RootState, TechnicalProfileState, TechnicalProfileSummary,
        ValidationState,
    };
    use super::*;
    use crate::models::Project;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Barrier};
    use std::thread;
    use tempfile::tempdir;

    fn project(id: &str, configured: bool, attention: bool) -> ProjectPortfolioEntry {
        let (workspace, project) = id.split_once('/').unwrap();
        let mut entry = ProjectPortfolioEntry {
            id: id.into(),
            workspace: workspace.into(),
            project: project.into(),
            root_state: RootState::Available,
            product: ProductSummary::fallback(
                project,
                if configured {
                    ProductState::Configured
                } else {
                    ProductState::Missing
                },
            ),
            prd: PrdSummary::with_state(PrdState::NotConfigured),
            technical_profile: TechnicalProfileSummary::with_state(TechnicalProfileState::Missing),
            planning: PlanningSummary::with_state(PlanningState::NotConfigured),
            freshness: None,
            diagnostics: Vec::new(),
        };
        if attention {
            entry.diagnostics.push(Diagnostic::warning(
                "project.test_attention",
                "This project needs attention.",
            ));
        }
        entry
    }

    fn snapshot(generated_at: DateTime<Utc>) -> ProjectPortfolioSnapshot {
        let mut snapshot = ProjectPortfolioSnapshot::from_projects(vec![
            project("work/api", true, false),
            project("work/web", false, true),
        ]);
        snapshot.generated_at = generated_at;
        snapshot
    }

    fn test_cache(ttl: Duration) -> PortfolioCache {
        PortfolioCache::with_ttl(ScanOptions::default(), ttl)
    }

    #[test]
    fn summary_counts_projects_configuration_and_attention() {
        let summary = ProjectPortfolioSummary::from_projects(&[
            project("work/api", true, false),
            project("work/web", false, true),
        ]);

        assert_eq!(summary.project_count, 2);
        assert_eq!(summary.configured_count, 1);
        assert_eq!(summary.active_change_count, 0);
        assert_eq!(summary.attention_count, 1);
    }

    #[test]
    fn planning_scan_log_is_bounded_and_never_includes_messages_or_raw_errors() {
        let mut entry = project("work/api", true, false);
        entry.diagnostics.push(Diagnostic::warning(
            "project.warning",
            "credential=project-entry-secret",
        ));
        entry.planning.diagnostics.push(Diagnostic::error(
            "openspec.layout_missing",
            "private path: /tmp/private-project/openspec",
        ));
        for index in 0..20 {
            entry.planning.diagnostics.push(Diagnostic::warning(
                format!("planning.test_{index:02}"),
                format!("private diagnostic message {index}"),
            ));
        }
        entry.planning.capabilities.push(CapabilitySummary {
            id: "private-capability-id".into(),
            spec: ArtifactState::Missing,
            source_modified_at: None,
            diagnostics: vec![Diagnostic::new(
                "openspec.capability_spec_missing",
                DiagnosticSeverity::Info,
                "private capability message",
            )],
        });
        entry.planning.active_changes.push(ChangeSummary {
            id: "private-change-id".into(),
            schema: None,
            readiness: None,
            tasks: None,
            delivery: None,
            validation: ValidationState::Unavailable,
            archive_candidate: None,
            source_modified_at: None,
            diagnostics: vec![Diagnostic::warning(
                "openspec.cli_timeout",
                "raw CLI output with token=change-secret",
            )],
        });
        entry.planning.archived_count = 3;
        let mut snapshot = ProjectPortfolioSnapshot::from_projects(vec![entry]);
        snapshot.diagnostics.push(Diagnostic::new(
            "unsafe code /tmp/credential",
            DiagnosticSeverity::Info,
            "portfolio-secret",
        ));

        let summary = PlanningScanLogSummary::from_snapshot(&snapshot);
        assert_eq!(summary.projects, 1);
        assert_eq!(summary.active_changes, 1);
        assert_eq!(summary.archived_changes, 3);
        assert_eq!(summary.diagnostics_info, 2);
        assert_eq!(summary.diagnostics_warning, 22);
        assert_eq!(summary.diagnostics_error, 1);
        assert_eq!(summary.diagnostic_codes.len(), LOG_DIAGNOSTIC_CODE_LIMIT);
        assert!(summary.diagnostic_codes_truncated);
        assert_eq!(
            summary.cli_failure_codes.get("openspec.cli_timeout"),
            Some(&1)
        );

        let result = Ok(snapshot);
        let line = planning_scan_completion_line(Instant::now(), true, true, true, &result);
        assert!(line.contains("request=revalidate cache=hit shared=true outcome=fresh"));
        assert!(line.contains("projects=1 changes=4 active_changes=1 archived_changes=3"));
        assert!(line.contains("diagnostics_info=2 diagnostics_warning=22 diagnostics_error=1"));
        assert!(line.contains("diagnostic.invalid_code:1"));
        assert!(line.contains("openspec_cli_failures=openspec.cli_timeout:1"));
        assert!(line.contains("diagnostic_codes_truncated=true"));
        for private_value in [
            "private-capability-id",
            "private-change-id",
            "/tmp/",
            "credential",
            "project-entry-secret",
            "portfolio-secret",
            "change-secret",
            "raw CLI output",
        ] {
            assert!(!line.contains(private_value));
        }
        assert!(line.len() < 2_500);

        let mut stale_snapshot = result.as_ref().unwrap().clone();
        stale_snapshot.stale = true;
        let stale_result = Ok(stale_snapshot);
        let stale_line =
            planning_scan_completion_line(Instant::now(), false, true, false, &stale_result);
        assert!(stale_line.contains("request=read cache=hit shared=false outcome=stale"));

        let failure: Result<ProjectPortfolioSnapshot> =
            Err(anyhow::anyhow!("raw error: token=portfolio-secret"));
        let failure_line =
            planning_scan_completion_line(Instant::now(), false, false, false, &failure);
        assert!(failure_line.contains("cache=miss shared=false outcome=error"));
        assert!(!failure_line.contains("portfolio-secret"));
        assert!(!failure_line.contains("raw error"));
    }

    #[test]
    fn fresh_snapshot_is_reused_within_ttl() {
        let cache = test_cache(Duration::from_secs(30));
        let calls = AtomicUsize::new(0);
        let generated_at = Utc::now();

        let first = cache
            .get_or_refresh_with(|| {
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(snapshot(generated_at))
            })
            .unwrap();
        let second = cache
            .get_or_refresh_with(|| {
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(snapshot(Utc::now()))
            })
            .unwrap();

        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(first, second);
    }

    #[test]
    fn failed_refresh_returns_last_good_as_stale_without_changing_generation_time() {
        let cache = test_cache(Duration::ZERO);
        let generated_at = Utc::now();
        cache
            .get_or_refresh_with(|| Ok(snapshot(generated_at)))
            .unwrap();

        let stale = cache
            .get_or_refresh_with(|| Err(anyhow::anyhow!("raw local failure")))
            .unwrap();

        assert!(stale.stale);
        assert_eq!(stale.generated_at, generated_at);
        assert_eq!(
            stale
                .diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.code == "portfolio.refresh_failed")
                .count(),
            1
        );
        assert!(
            !serde_json::to_string(&stale)
                .unwrap()
                .contains("raw local failure")
        );
    }

    #[test]
    fn initial_refresh_failure_is_not_retried_within_ttl() {
        let cache = test_cache(Duration::from_secs(30));
        let calls = AtomicUsize::new(0);

        cache
            .get_or_refresh_with(|| {
                calls.fetch_add(1, Ordering::SeqCst);
                Err(anyhow::anyhow!("first raw local failure"))
            })
            .unwrap_err();
        let cached_error = cache
            .get_or_refresh_with(|| {
                calls.fetch_add(1, Ordering::SeqCst);
                Err(anyhow::anyhow!("second raw local failure"))
            })
            .unwrap_err();

        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(
            cached_error.to_string(),
            "project portfolio refresh is temporarily unavailable"
        );

        let recovered_at = Utc::now();
        let recovered = cache
            .revalidate_with(|| {
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(snapshot(recovered_at))
            })
            .unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert_eq!(recovered.generated_at, recovered_at);
        assert!(!recovered.stale);
    }

    #[test]
    fn refresh_is_single_flight_across_threads() {
        let cache = Arc::new(test_cache(Duration::from_secs(30)));
        let calls = Arc::new(AtomicUsize::new(0));
        let start = Arc::new(Barrier::new(3));
        let generated_at = Utc::now();
        let mut workers = Vec::new();

        for _ in 0..2 {
            let cache = Arc::clone(&cache);
            let calls = Arc::clone(&calls);
            let start = Arc::clone(&start);
            workers.push(thread::spawn(move || {
                start.wait();
                cache
                    .get_or_refresh_with(|| {
                        calls.fetch_add(1, Ordering::SeqCst);
                        thread::sleep(Duration::from_millis(25));
                        Ok(snapshot(generated_at))
                    })
                    .unwrap()
            }));
        }

        start.wait();
        let snapshots: Vec<_> = workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .collect();

        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(snapshots[0], snapshots[1]);
    }

    #[test]
    fn concurrent_revalidation_bypasses_ttl_once_and_coalesces() {
        let cache = Arc::new(test_cache(Duration::from_secs(30)));
        let initial_generation = Utc::now();
        cache
            .get_or_refresh_with(|| Ok(snapshot(initial_generation)))
            .unwrap();

        let calls = Arc::new(AtomicUsize::new(0));
        let start = Arc::new(Barrier::new(3));
        let refreshed_generation = initial_generation + chrono::Duration::seconds(1);
        let mut workers = Vec::new();
        for _ in 0..2 {
            let cache = Arc::clone(&cache);
            let calls = Arc::clone(&calls);
            let start = Arc::clone(&start);
            workers.push(thread::spawn(move || {
                start.wait();
                cache
                    .revalidate_with(|| {
                        calls.fetch_add(1, Ordering::SeqCst);
                        thread::sleep(Duration::from_millis(50));
                        Ok(snapshot(refreshed_generation))
                    })
                    .unwrap()
            }));
        }

        start.wait();
        let snapshots: Vec<_> = workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .collect();

        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(snapshots[0], snapshots[1]);
        assert_eq!(snapshots[0].generated_at, refreshed_generation);
    }

    #[test]
    fn absent_config_repo_uses_the_same_bundled_guide_root_for_fingerprints() {
        let temp = tempdir().unwrap();
        let base_root = temp.path().join("base");
        let project_root = base_root.join("default/api");
        fs::create_dir_all(&project_root).unwrap();
        fs::write(
            project_root.join(".project.yaml"),
            "language: rust\nframework: axum\nconfig_version: local\n",
        )
        .unwrap();
        let config = Config {
            base_root: base_root.to_string_lossy().into_owned(),
            config_repo: None,
            ..Config::default()
        };
        let project = Project::new("api".into(), "default".into(), "api".into(), "api".into());
        let unresolved = ScanOptions::default();
        let scanner = ProjectScanner::new(unresolved.clone());
        let scanner_root = scanner
            .resolved_config_repo_root(&config)
            .expect("repository checkout contains bundled configs");
        let resolved = resolved_scan_options(&config, &unresolved);

        assert_eq!(
            resolved.config_repo_root.as_deref(),
            Some(scanner_root.as_path())
        );
        assert_ne!(
            fingerprint_project(&config, &project, &unresolved, false).unwrap(),
            fingerprint_project(&config, &project, &resolved, false).unwrap()
        );
        let entry = scanner.scan_project(&config, &project);
        let guide = entry
            .technical_profile
            .guide
            .expect("scanner should expose the bundled rust/axum guide");
        assert_eq!(guide.id, "rust/axum");
        assert!(guide.available);
    }

    #[test]
    fn task_edit_rescans_only_the_changed_project() {
        let temp = tempdir().unwrap();
        let base_root = temp.path().join("base");
        let mut manifest = Manifest::default();
        for name in ["api", "web"] {
            let change = base_root
                .join("default")
                .join(name)
                .join("openspec")
                .join("changes")
                .join("feature");
            fs::create_dir_all(&change).unwrap();
            fs::write(change.join("tasks.md"), "- [ ] first\n").unwrap();
            manifest.projects.push(Project::new(
                name.into(),
                "default".into(),
                name.into(),
                name.into(),
            ));
        }
        let config = Config {
            base_root: base_root.to_string_lossy().into_owned(),
            ..Config::default()
        };
        let options = ScanOptions::default();
        let scanner = ProjectScanner::new(options.clone());
        let mut scans = BTreeMap::<String, usize>::new();

        let first =
            scan_manifest_incremental(&config, &manifest, &options, &BTreeMap::new(), |project| {
                *scans.entry(project.name.clone()).or_default() += 1;
                scanner.scan_project(&config, project)
            });
        assert_eq!(scans.get("api"), Some(&1));
        assert_eq!(scans.get("web"), Some(&1));

        fs::write(
            base_root.join("default/api/openspec/changes/feature/tasks.md"),
            "- [x] first\n- [ ] second\n",
        )
        .unwrap();
        let second =
            scan_manifest_incremental(&config, &manifest, &options, &first.projects, |project| {
                *scans.entry(project.name.clone()).or_default() += 1;
                scanner.scan_project(&config, project)
            });

        assert_eq!(scans.get("api"), Some(&2));
        assert_eq!(scans.get("web"), Some(&1));
        assert_eq!(second.snapshot.projects.len(), 2);
    }

    #[test]
    fn duplicate_manifest_identity_keeps_the_first_project_like_full_scan() {
        let temp = tempdir().unwrap();
        let config = Config {
            base_root: temp.path().to_string_lossy().into_owned(),
            ..Config::default()
        };
        let first = Project::new(
            "api".into(),
            "work".into(),
            "first/repository".into(),
            "first".into(),
        );
        let second = Project::new(
            "api".into(),
            "work".into(),
            "second/repository".into(),
            "second".into(),
        );
        let manifest = Manifest {
            projects: vec![first, second],
            ..Manifest::default()
        };
        let options = ScanOptions::default();
        let scanner = ProjectScanner::new(options.clone());
        let mut scanned_dirs = Vec::new();

        let incremental =
            scan_manifest_incremental(&config, &manifest, &options, &BTreeMap::new(), |project| {
                scanned_dirs.push(project.dir.clone());
                scanner.scan_project(&config, project)
            });
        let full = scanner.scan_manifest(&config, &manifest);

        assert_eq!(scanned_dirs, vec!["first"]);
        assert_eq!(incremental.snapshot.projects, full);
    }
}
