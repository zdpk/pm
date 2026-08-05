use crate::planning::model::{
    ArchivedChangeSummary, ArtifactReadiness, ArtifactState, CapabilitySummary, ChangeSummary,
    Diagnostic, PlanningProviderKind, PlanningSource, PlanningState, PlanningSummary, TaskProgress,
    ValidationState, latest_time,
};
use crate::planning::root::{
    DescendantError, DescendantReadError, EffectiveRoot, ExpectedPathKind,
    descendant_file_modified_at, read_bounded_descendant, resolve_existing_path,
};
use pulldown_cmark::{Event, Options, Parser};
use serde::Deserialize;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub const OPENSPEC_CONFIG_LIMIT: usize = 128 * 1024;
pub const CHANGE_METADATA_LIMIT: usize = 64 * 1024;
pub const MARKDOWN_LIMIT: usize = 2 * 1024 * 1024;
pub const TASK_LIMIT: usize = 10_000;
pub const OPENSPEC_VALIDATION_OUTPUT_LIMIT: usize = 2 * 1024 * 1024;
pub const OPENSPEC_VALIDATION_TIMEOUT: Duration = Duration::from_secs(2);
const DIRECTORY_ENTRY_LIMIT: usize = 10_000;
const PROJECT_SCAN_ENTRY_LIMIT: usize = 25_000;
const PROJECT_SCAN_RECOGNIZED_BYTES_LIMIT: u64 = 64 * 1024 * 1024;
const SUPPORTED_SCHEMA: &str = "spec-driven";
const SUPPORTED_VALIDATION_MAJOR: u64 = 1;

#[derive(Debug, Clone, Copy)]
struct ScanBudget {
    entries: usize,
    recognized_bytes: u64,
}

const DEFAULT_SCAN_BUDGET: ScanBudget = ScanBudget {
    entries: PROJECT_SCAN_ENTRY_LIMIT,
    recognized_bytes: PROJECT_SCAN_RECOGNIZED_BYTES_LIMIT,
};

pub trait PlanningProvider {
    fn scan(
        &self,
        effective_root: &EffectiveRoot,
        provider_root: &Path,
        source: PlanningSource,
    ) -> PlanningSummary;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct OpenSpecProvider;

impl PlanningProvider for OpenSpecProvider {
    fn scan(
        &self,
        effective_root: &EffectiveRoot,
        provider_root: &Path,
        source: PlanningSource,
    ) -> PlanningSummary {
        scan_openspec(effective_root, provider_root, source)
    }
}

/// Locate the conventional OpenSpec tree only when it contains a recognizable
/// project-level marker. This never creates or adopts repository state.
pub fn discover_inferred_root(
    effective_root: &EffectiveRoot,
) -> Result<Option<PathBuf>, Diagnostic> {
    let candidate = effective_root.path().join("openspec");
    let root = match resolve_existing_path(
        effective_root.path(),
        &candidate,
        ExpectedPathKind::Directory,
    ) {
        Ok(root) => root,
        Err(DescendantError::Missing) => return Ok(None),
        Err(DescendantError::EscapesRoot) => {
            return Err(Diagnostic::error(
                "openspec.path_escape",
                "The conventional OpenSpec root resolves outside the project.",
            ));
        }
        Err(DescendantError::NotDirectory | DescendantError::NotFile) => {
            return Err(Diagnostic::error(
                "openspec.not_directory",
                "The conventional OpenSpec root is not a directory.",
            ));
        }
        Err(DescendantError::Unreadable) => {
            return Err(Diagnostic::error(
                "openspec.unreadable",
                "The conventional OpenSpec root cannot be inspected.",
            ));
        }
    };

    Ok(has_recognizable_marker(&root).then_some(root))
}

fn scan_openspec(
    effective_root: &EffectiveRoot,
    provider_root: &Path,
    source: PlanningSource,
) -> PlanningSummary {
    scan_openspec_with_runner(
        effective_root,
        provider_root,
        source,
        &SystemOpenSpecValidationRunner::default(),
    )
}

fn scan_openspec_with_runner(
    effective_root: &EffectiveRoot,
    provider_root: &Path,
    source: PlanningSource,
    validation_runner: &dyn OpenSpecValidationRunner,
) -> PlanningSummary {
    scan_openspec_with_runner_and_budget(
        effective_root,
        provider_root,
        source,
        validation_runner,
        DEFAULT_SCAN_BUDGET,
    )
}

fn scan_openspec_with_runner_and_budget(
    effective_root: &EffectiveRoot,
    provider_root: &Path,
    source: PlanningSource,
    validation_runner: &dyn OpenSpecValidationRunner,
    budget: ScanBudget,
) -> PlanningSummary {
    let root = match resolve_existing_path(
        effective_root.path(),
        provider_root,
        ExpectedPathKind::Directory,
    ) {
        Ok(root) => root,
        Err(error) => return unavailable_summary(error, source),
    };
    if let Err(diagnostic) = enforce_scan_budget(&root, budget) {
        let mut summary = PlanningSummary::with_state(PlanningState::Degraded);
        summary.provider = Some(PlanningProviderKind::Openspec);
        summary.source = Some(source);
        summary.diagnostics.push(diagnostic);
        return summary;
    }

    let mut provider_diagnostics = Vec::new();
    if !has_recognizable_marker(&root) {
        provider_diagnostics.push(Diagnostic::warning(
            "openspec.layout_missing",
            "The OpenSpec root has no recognizable project markers.",
        ));
    }
    let project_schema = read_project_schema(&root, &mut provider_diagnostics);
    let capabilities = scan_capabilities(effective_root.path(), &root, &mut provider_diagnostics);
    let mut active_changes = scan_active_changes(
        effective_root.path(),
        &root,
        &project_schema,
        &mut provider_diagnostics,
    );
    let archived_changes =
        scan_archived_changes(effective_root.path(), &root, &mut provider_diagnostics);
    enrich_change_validations(
        effective_root.path(),
        &mut active_changes,
        validation_runner,
        &mut provider_diagnostics,
    );
    let nested_has_diagnostics = capabilities
        .iter()
        .any(|capability| !capability.diagnostics.is_empty())
        || active_changes
            .iter()
            .any(|change| !change.diagnostics.is_empty());
    let state = if provider_diagnostics.is_empty() && !nested_has_diagnostics {
        PlanningState::Available
    } else {
        PlanningState::Degraded
    };
    let source_modified_at = latest_time(
        std::iter::once(project_schema.modified_at)
            .chain(capabilities.iter().map(|item| item.source_modified_at))
            .chain(active_changes.iter().map(|item| item.source_modified_at))
            .chain(archived_changes.iter().map(|item| item.source_modified_at)),
    );

    PlanningSummary {
        state,
        provider: Some(PlanningProviderKind::Openspec),
        source: Some(source),
        capabilities,
        active_changes,
        archived_count: archived_changes.len(),
        archived_changes,
        source_modified_at,
        diagnostics: provider_diagnostics,
    }
}

fn has_recognizable_marker(root: &Path) -> bool {
    [
        ("config.yaml", ExpectedPathKind::File),
        ("specs", ExpectedPathKind::Directory),
        ("changes", ExpectedPathKind::Directory),
    ]
    .iter()
    .any(|(name, expected)| {
        fs::symlink_metadata(root.join(name)).is_ok_and(|metadata| {
            !metadata.file_type().is_symlink()
                && match expected {
                    ExpectedPathKind::File => metadata.is_file(),
                    ExpectedPathKind::Directory => metadata.is_dir(),
                }
        })
    })
}

fn enforce_scan_budget(root: &Path, budget: ScanBudget) -> Result<(), Diagnostic> {
    let mut entries = 0usize;
    let mut recognized_bytes = 0u64;

    for item in walkdir::WalkDir::new(root).follow_links(false) {
        let entry = match item {
            Ok(entry) => entry,
            // The normal scanner reports inaccessible recognized directories
            // at their narrowest scope. They do not consume an unknown budget.
            Err(_) => continue,
        };
        entries = entries.saturating_add(1);
        if entries > budget.entries {
            return Err(Diagnostic::error(
                "openspec.scan_budget_exceeded",
                "The OpenSpec tree exceeds the supported aggregate scan budget.",
            ));
        }
        if !entry.file_type().is_file() || !is_recognized_artifact_name(entry.file_name()) {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        recognized_bytes = recognized_bytes.saturating_add(metadata.len());
        if recognized_bytes > budget.recognized_bytes {
            return Err(Diagnostic::error(
                "openspec.scan_budget_exceeded",
                "The OpenSpec tree exceeds the supported aggregate scan budget.",
            ));
        }
    }
    Ok(())
}

fn is_recognized_artifact_name(name: &std::ffi::OsStr) -> bool {
    matches!(
        name.to_str(),
        Some(
            "config.yaml" | ".openspec.yaml" | "proposal.md" | "design.md" | "tasks.md" | "spec.md"
        )
    )
}

trait OpenSpecValidationRunner {
    fn validate(
        &self,
        project_root: &Path,
        change_id: &str,
    ) -> Result<ValidationProcessOutput, ValidationRunError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ValidationProcessOutput {
    success: bool,
    stdout: Vec<u8>,
    stdout_truncated: bool,
    stderr_truncated: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ValidationRunError {
    Missing,
    Unavailable,
    Timeout,
}

#[derive(Debug, Clone)]
struct SystemOpenSpecValidationRunner {
    executable: OsString,
    timeout: Duration,
    output_limit: usize,
}

impl Default for SystemOpenSpecValidationRunner {
    fn default() -> Self {
        Self {
            executable: OsString::from("openspec"),
            timeout: OPENSPEC_VALIDATION_TIMEOUT,
            output_limit: OPENSPEC_VALIDATION_OUTPUT_LIMIT,
        }
    }
}

impl OpenSpecValidationRunner for SystemOpenSpecValidationRunner {
    fn validate(
        &self,
        project_root: &Path,
        change_id: &str,
    ) -> Result<ValidationProcessOutput, ValidationRunError> {
        let mut command = Command::new(&self.executable);
        command
            .arg("validate")
            .arg(change_id)
            .arg("--type")
            .arg("change")
            .arg("--strict")
            .arg("--json")
            .arg("--no-interactive")
            .current_dir(project_root)
            .env("OPENSPEC_TELEMETRY", "0")
            .env("DO_NOT_TRACK", "1")
            .env("OPENSPEC_CONCURRENCY", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        configure_validation_process_group(&mut command);

        let mut child = command.spawn().map_err(|error| {
            if error.kind() == io::ErrorKind::NotFound {
                ValidationRunError::Missing
            } else {
                ValidationRunError::Unavailable
            }
        })?;
        let Some(stdout) = child.stdout.take() else {
            terminate_validation_process(&mut child);
            return Err(ValidationRunError::Unavailable);
        };
        let Some(stderr) = child.stderr.take() else {
            terminate_validation_process(&mut child);
            return Err(ValidationRunError::Unavailable);
        };
        let output_limit = self.output_limit;
        let stdout_reader = thread::spawn(move || capture_stream(stdout, output_limit));
        let stderr_reader = thread::spawn(move || capture_stream(stderr, output_limit));

        let deadline = Instant::now() + self.timeout;
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    terminate_validation_process_group(child.id());
                    break status;
                }
                Ok(None) if Instant::now() < deadline => {
                    thread::sleep(Duration::from_millis(5));
                }
                Ok(None) => {
                    terminate_validation_process(&mut child);
                    let _ = join_capture(stdout_reader);
                    let _ = join_capture(stderr_reader);
                    return Err(ValidationRunError::Timeout);
                }
                Err(_) => {
                    terminate_validation_process(&mut child);
                    let _ = join_capture(stdout_reader);
                    let _ = join_capture(stderr_reader);
                    return Err(ValidationRunError::Unavailable);
                }
            }
        };

        let stdout = join_capture(stdout_reader)?;
        let stderr = join_capture(stderr_reader)?;
        Ok(ValidationProcessOutput {
            success: status.success(),
            stdout: stdout.bytes,
            stdout_truncated: stdout.truncated,
            stderr_truncated: stderr.truncated,
        })
    }
}

#[derive(Debug)]
struct CapturedStream {
    bytes: Vec<u8>,
    truncated: bool,
}

fn capture_stream(mut stream: impl Read, output_limit: usize) -> io::Result<CapturedStream> {
    let mut bytes = Vec::with_capacity(output_limit.min(64 * 1024));
    let mut truncated = false;
    let mut buffer = [0u8; 16 * 1024];
    loop {
        let count = match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        let remaining = output_limit.saturating_sub(bytes.len());
        let retained = remaining.min(count);
        bytes.extend_from_slice(&buffer[..retained]);
        truncated |= retained < count;
    }
    Ok(CapturedStream { bytes, truncated })
}

fn join_capture(
    reader: thread::JoinHandle<io::Result<CapturedStream>>,
) -> Result<CapturedStream, ValidationRunError> {
    reader
        .join()
        .map_err(|_| ValidationRunError::Unavailable)?
        .map_err(|_| ValidationRunError::Unavailable)
}

#[cfg(unix)]
fn configure_validation_process_group(command: &mut Command) {
    use std::os::unix::process::CommandExt;

    command.process_group(0);
}

#[cfg(not(unix))]
fn configure_validation_process_group(_command: &mut Command) {}

#[cfg(unix)]
fn terminate_validation_process_group(process_id: u32) {
    use nix::sys::signal::{Signal, killpg};
    use nix::unistd::Pid;

    if let Ok(process_id) = i32::try_from(process_id) {
        let _ = killpg(Pid::from_raw(process_id), Signal::SIGKILL);
    }
}

#[cfg(not(unix))]
fn terminate_validation_process_group(_process_id: u32) {}

fn terminate_validation_process(child: &mut Child) {
    terminate_validation_process_group(child.id());
    let _ = child.kill();
    let _ = child.wait();
}

#[derive(Debug, Deserialize)]
struct ValidationDocument {
    version: String,
    #[serde(default)]
    results: Option<ValidationResults>,
    #[serde(default)]
    items: Option<Vec<LegacyValidationItem>>,
}

#[derive(Debug, Deserialize)]
struct ValidationResults {
    changes: Vec<ValidationChange>,
}

#[derive(Debug, Deserialize)]
struct ValidationChange {
    name: String,
    valid: bool,
}

#[derive(Debug, Deserialize)]
struct LegacyValidationItem {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    valid: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ParsedValidation {
    Valid,
    Invalid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ValidationParseError {
    Malformed,
    Incompatible,
}

fn parse_validation_document(
    bytes: &[u8],
    expected_change_id: &str,
) -> Result<ParsedValidation, ValidationParseError> {
    let document: ValidationDocument =
        serde_json::from_slice(bytes).map_err(|_| ValidationParseError::Malformed)?;
    if validation_major(&document.version) != Some(SUPPORTED_VALIDATION_MAJOR) {
        return Err(ValidationParseError::Incompatible);
    }

    if let Some(results) = document.results {
        if results.changes.len() != 1 {
            return Err(ValidationParseError::Incompatible);
        }
        let change = &results.changes[0];
        if change.name != expected_change_id {
            return Err(ValidationParseError::Incompatible);
        }
        return Ok(if change.valid {
            ParsedValidation::Valid
        } else {
            ParsedValidation::Invalid
        });
    }

    let Some(items) = document.items else {
        return Err(ValidationParseError::Incompatible);
    };
    if items.len() != 1 {
        return Err(ValidationParseError::Incompatible);
    }
    let item = &items[0];
    if item.id != expected_change_id || item.kind != "change" {
        return Err(ValidationParseError::Incompatible);
    }
    Ok(if item.valid {
        ParsedValidation::Valid
    } else {
        ParsedValidation::Invalid
    })
}

fn validation_major(version: &str) -> Option<u64> {
    version.split('.').next()?.parse().ok()
}

fn cli_safe_change_id(change_id: &str) -> bool {
    let mut bytes = change_id.bytes();
    bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphanumeric())
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

fn enrich_change_validations(
    project_root: &Path,
    changes: &mut [ChangeSummary],
    runner: &dyn OpenSpecValidationRunner,
    provider_diagnostics: &mut Vec<Diagnostic>,
) {
    // Validation is intentionally serialized: the adapter never has more than
    // one OpenSpec subprocess in flight for a project scan.
    for change in changes {
        if !cli_safe_change_id(&change.id) {
            change.diagnostics.push(Diagnostic::warning(
                "openspec.cli_unsafe_identifier",
                "The change identifier is not safe for OpenSpec CLI validation.",
            ));
            continue;
        }
        let output = match runner.validate(project_root, &change.id) {
            Ok(output) => output,
            Err(ValidationRunError::Missing | ValidationRunError::Unavailable) => {
                provider_diagnostics.push(Diagnostic::warning(
                    "openspec.cli_unavailable",
                    "OpenSpec validation is unavailable; filesystem checks still ran.",
                ));
                break;
            }
            Err(ValidationRunError::Timeout) => {
                change.diagnostics.push(Diagnostic::warning(
                    "openspec.cli_timeout",
                    "OpenSpec validation timed out; filesystem checks still ran.",
                ));
                continue;
            }
        };

        if output.stdout_truncated || output.stderr_truncated {
            change.diagnostics.push(Diagnostic::warning(
                "openspec.cli_output_limit",
                "OpenSpec validation output exceeded the supported size limit.",
            ));
            if !output.success {
                change.diagnostics.push(Diagnostic::error(
                    "openspec.cli_nonzero",
                    "OpenSpec validation exited unsuccessfully.",
                ));
            }
            continue;
        }

        if !output.success {
            if matches!(
                parse_validation_document(&output.stdout, &change.id),
                Ok(ParsedValidation::Invalid)
            ) {
                change.set_validation(ValidationState::Invalid);
            }
            change.diagnostics.push(Diagnostic::error(
                "openspec.cli_nonzero",
                "OpenSpec validation exited unsuccessfully.",
            ));
            continue;
        }

        match parse_validation_document(&output.stdout, &change.id) {
            Ok(ParsedValidation::Valid) => change.set_validation(ValidationState::Valid),
            Ok(ParsedValidation::Invalid) => {
                change.set_validation(ValidationState::Invalid);
                change.diagnostics.push(Diagnostic::error(
                    "openspec.cli_invalid",
                    "OpenSpec reported that this change is invalid.",
                ));
            }
            Err(ValidationParseError::Malformed) => {
                change.diagnostics.push(Diagnostic::warning(
                    "openspec.cli_malformed_output",
                    "OpenSpec validation returned malformed JSON.",
                ));
            }
            Err(ValidationParseError::Incompatible) => {
                change.diagnostics.push(Diagnostic::warning(
                    "openspec.cli_incompatible",
                    "OpenSpec validation returned an incompatible JSON document.",
                ));
            }
        }
    }
}

fn unavailable_summary(error: DescendantError, source: PlanningSource) -> PlanningSummary {
    let (state, diagnostic) = match error {
        DescendantError::Missing => (
            PlanningState::Missing,
            Diagnostic::warning(
                "openspec.missing",
                "The configured OpenSpec root is missing.",
            ),
        ),
        DescendantError::EscapesRoot => (
            PlanningState::Invalid,
            Diagnostic::error(
                "openspec.path_escape",
                "The configured OpenSpec root resolves outside the project.",
            ),
        ),
        DescendantError::NotDirectory | DescendantError::NotFile => (
            PlanningState::Invalid,
            Diagnostic::error(
                "openspec.not_directory",
                "The configured OpenSpec root is not a directory.",
            ),
        ),
        DescendantError::Unreadable => (
            PlanningState::Unavailable,
            Diagnostic::error(
                "openspec.unreadable",
                "The configured OpenSpec root cannot be inspected.",
            ),
        ),
    };
    let mut summary = PlanningSummary::with_state(state);
    summary.provider = Some(PlanningProviderKind::Openspec);
    summary.source = Some(source);
    summary.diagnostics.push(diagnostic);
    summary
}

#[derive(Debug, Deserialize)]
struct OpenSpecConfig {
    #[serde(default)]
    schema: Option<String>,
}

#[derive(Debug, Clone)]
struct ProjectSchema {
    schema: Option<String>,
    usable: bool,
    modified_at: Option<chrono::DateTime<chrono::Utc>>,
}

fn read_project_schema(root: &Path, diagnostics: &mut Vec<Diagnostic>) -> ProjectSchema {
    let path = root.join("config.yaml");
    let read = match read_bounded_descendant(root, &path, OPENSPEC_CONFIG_LIMIT) {
        Ok(read) => read,
        Err(DescendantReadError::Missing) => {
            return ProjectSchema {
                schema: None,
                usable: true,
                modified_at: None,
            };
        }
        Err(DescendantReadError::EscapesRoot) => {
            diagnostics.push(Diagnostic::error(
                "openspec.config_path_escape",
                "OpenSpec project configuration resolves outside its root.",
            ));
            return ProjectSchema {
                schema: None,
                usable: false,
                modified_at: None,
            };
        }
        Err(DescendantReadError::NotFile) => {
            diagnostics.push(Diagnostic::error(
                "openspec.config_not_file",
                "OpenSpec project configuration is not a regular file.",
            ));
            return ProjectSchema {
                schema: None,
                usable: false,
                modified_at: None,
            };
        }
        Err(DescendantReadError::TooLarge { .. }) => {
            diagnostics.push(Diagnostic::error(
                "openspec.config_too_large",
                "OpenSpec project configuration exceeds the supported size limit.",
            ));
            return ProjectSchema {
                schema: None,
                usable: false,
                modified_at: None,
            };
        }
        Err(DescendantReadError::Unreadable) => {
            diagnostics.push(Diagnostic::error(
                "openspec.config_unreadable",
                "OpenSpec project configuration cannot be inspected.",
            ));
            return ProjectSchema {
                schema: None,
                usable: false,
                modified_at: None,
            };
        }
    };
    let timestamp = read.modified_at;
    let config: OpenSpecConfig = match serde_yaml::from_slice(&read.bytes) {
        Ok(config) => config,
        Err(_) => {
            diagnostics.push(Diagnostic::error(
                "openspec.config_invalid",
                "OpenSpec project configuration is invalid.",
            ));
            return ProjectSchema {
                schema: None,
                usable: false,
                modified_at: timestamp,
            };
        }
    };
    ProjectSchema {
        schema: config.schema,
        usable: true,
        modified_at: timestamp,
    }
}

fn scan_capabilities(
    effective_root: &Path,
    root: &Path,
    provider_diagnostics: &mut Vec<Diagnostic>,
) -> Vec<CapabilitySummary> {
    let specs_root = root.join("specs");
    let entries = match direct_child_directories(
        effective_root,
        &specs_root,
        "openspec.specs",
        provider_diagnostics,
        false,
    ) {
        Some(entries) => entries,
        None => return Vec::new(),
    };

    entries
        .into_iter()
        .map(|(id, directory)| {
            let mut diagnostics = Vec::new();
            let spec_path = directory.join("spec.md");
            let inspection = inspect_markdown(
                effective_root,
                &spec_path,
                "openspec.capability_spec",
                &mut diagnostics,
            );
            let state = inspection.state;
            if state == ArtifactState::Missing {
                diagnostics.push(Diagnostic::error(
                    "openspec.capability_spec_missing",
                    "A current OpenSpec capability is missing its spec file.",
                ));
            }
            CapabilitySummary {
                id,
                spec: state,
                source_modified_at: inspection.modified_at,
                diagnostics,
            }
        })
        .collect()
}

fn scan_active_changes(
    effective_root: &Path,
    root: &Path,
    project_schema: &ProjectSchema,
    provider_diagnostics: &mut Vec<Diagnostic>,
) -> Vec<ChangeSummary> {
    let changes_root = root.join("changes");
    let entries = match direct_child_directories(
        effective_root,
        &changes_root,
        "openspec.changes",
        provider_diagnostics,
        true,
    ) {
        Some(entries) => entries,
        None => return Vec::new(),
    };

    entries
        .into_iter()
        .map(|(id, directory)| scan_change(effective_root, id, &directory, project_schema))
        .collect()
}

fn scan_archived_changes(
    effective_root: &Path,
    root: &Path,
    provider_diagnostics: &mut Vec<Diagnostic>,
) -> Vec<ArchivedChangeSummary> {
    let archive_root = root.join("changes").join("archive");
    let entries = match direct_child_directories(
        effective_root,
        &archive_root,
        "openspec.archive",
        provider_diagnostics,
        false,
    ) {
        Some(entries) => entries,
        None => return Vec::new(),
    };

    entries
        .into_iter()
        .map(|(id, directory)| ArchivedChangeSummary {
            id,
            source_modified_at: recognized_change_modified_at(effective_root, &directory),
        })
        .collect()
}

/// Return sorted direct, real child directories. Symlinked children are
/// reported and refused even when their targets remain inside the project.
fn direct_child_directories(
    effective_root: &Path,
    parent: &Path,
    diagnostic_prefix: &str,
    diagnostics: &mut Vec<Diagnostic>,
    exclude_archive: bool,
) -> Option<Vec<(String, PathBuf)>> {
    let resolved_parent =
        match resolve_existing_path(effective_root, parent, ExpectedPathKind::Directory) {
            Ok(parent) => parent,
            Err(DescendantError::Missing) => return None,
            Err(DescendantError::EscapesRoot) => {
                diagnostics_for_prefix(
                    diagnostic_prefix,
                    "path_escape",
                    "A recognized OpenSpec directory resolves outside the project.",
                    diagnostics,
                );
                return None;
            }
            Err(DescendantError::NotDirectory | DescendantError::NotFile) => {
                diagnostics_for_prefix(
                    diagnostic_prefix,
                    "not_directory",
                    "A recognized OpenSpec path is not a directory.",
                    diagnostics,
                );
                return None;
            }
            Err(DescendantError::Unreadable) => {
                diagnostics_for_prefix(
                    diagnostic_prefix,
                    "unreadable",
                    "A recognized OpenSpec directory cannot be inspected.",
                    diagnostics,
                );
                return None;
            }
        };

    let read_dir = match fs::read_dir(&resolved_parent) {
        Ok(entries) => entries,
        Err(_) => {
            diagnostics.push(Diagnostic::error(
                format!("{diagnostic_prefix}_unreadable"),
                "A recognized OpenSpec directory cannot be listed.",
            ));
            return None;
        }
    };
    let mut directories = Vec::new();
    for (index, item) in read_dir.enumerate() {
        if index >= DIRECTORY_ENTRY_LIMIT {
            diagnostics.push(Diagnostic::error(
                format!("{diagnostic_prefix}_entry_limit"),
                "An OpenSpec directory contains too many entries to scan safely.",
            ));
            break;
        }
        let entry = match item {
            Ok(entry) => entry,
            Err(_) => {
                diagnostics.push(Diagnostic::warning(
                    format!("{diagnostic_prefix}_entry_unreadable"),
                    "An OpenSpec directory entry could not be inspected.",
                ));
                continue;
            }
        };
        let Some(id) = entry.file_name().to_str().map(str::to_string) else {
            diagnostics.push(Diagnostic::warning(
                format!("{diagnostic_prefix}_invalid_identifier"),
                "An OpenSpec entry with a non-UTF-8 identifier was omitted.",
            ));
            continue;
        };
        if id.starts_with('.') || (exclude_archive && id == "archive") {
            continue;
        }
        let metadata = match fs::symlink_metadata(entry.path()) {
            Ok(metadata) => metadata,
            Err(_) => {
                diagnostics.push(Diagnostic::warning(
                    format!("{diagnostic_prefix}_entry_unreadable"),
                    "An OpenSpec directory entry could not be inspected.",
                ));
                continue;
            }
        };
        if metadata.file_type().is_symlink() {
            diagnostics.push(Diagnostic::error(
                format!("{diagnostic_prefix}_symlink"),
                "A symlinked OpenSpec directory was not scanned.",
            ));
            continue;
        }
        if metadata.is_dir() {
            directories.push((id, entry.path()));
        }
    }
    directories.sort_by(|left, right| left.0.cmp(&right.0));
    Some(directories)
}

// Keeps the call sites above concise without exposing OS/parser details.
fn diagnostics_for_prefix(
    prefix: &str,
    suffix: &str,
    message: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    diagnostics.push(Diagnostic::error(format!("{prefix}_{suffix}"), message));
}

#[derive(Debug, Default, Deserialize)]
struct ChangeMetadata {
    #[serde(default)]
    schema: Option<String>,
    #[serde(default)]
    skip_specs: bool,
}

#[derive(Debug)]
enum MetadataState {
    Missing,
    Valid(ChangeMetadata),
    Invalid,
}

fn scan_change(
    effective_root: &Path,
    id: String,
    directory: &Path,
    project_schema: &ProjectSchema,
) -> ChangeSummary {
    let mut diagnostics = Vec::new();
    let metadata_path = directory.join(".openspec.yaml");
    let (metadata, metadata_modified_at) =
        read_change_metadata(effective_root, &metadata_path, &mut diagnostics);

    let proposal_path = directory.join("proposal.md");
    let design_path = directory.join("design.md");
    let tasks_path = directory.join("tasks.md");
    let proposal_inspection = inspect_markdown(
        effective_root,
        &proposal_path,
        "openspec.proposal",
        &mut diagnostics,
    );
    let design_inspection = inspect_markdown(
        effective_root,
        &design_path,
        "openspec.design",
        &mut diagnostics,
    );
    let tasks_inspection = inspect_markdown(
        effective_root,
        &tasks_path,
        "openspec.tasks",
        &mut diagnostics,
    );
    let proposal = proposal_inspection.state;
    let design = design_inspection.state;
    let mut tasks_state = tasks_inspection.state;
    let tasks = if tasks_state == ArtifactState::Present {
        match read_tasks(
            tasks_inspection
                .bytes
                .as_deref()
                .expect("present Markdown retains its bounded content"),
        ) {
            Ok(progress) => Some(progress),
            Err(TaskReadError::LimitExceeded) => {
                tasks_state = ArtifactState::TooLarge;
                diagnostics.push(Diagnostic::error(
                    "openspec.tasks_item_limit",
                    "The task list exceeds the supported task-item limit.",
                ));
                None
            }
            Err(TaskReadError::InvalidUtf8) => {
                tasks_state = ArtifactState::Invalid;
                diagnostics.push(Diagnostic::error(
                    "openspec.tasks_invalid",
                    "The task list is not valid UTF-8 Markdown.",
                ));
                None
            }
        }
    } else {
        None
    };

    let (schema, skip_specs, schema_usable) = match metadata {
        MetadataState::Valid(metadata) if metadata.schema.is_some() => {
            (metadata.schema.unwrap(), metadata.skip_specs, true)
        }
        MetadataState::Valid(metadata) if project_schema.usable => (
            project_schema
                .schema
                .clone()
                .unwrap_or_else(|| SUPPORTED_SCHEMA.to_string()),
            metadata.skip_specs,
            true,
        ),
        MetadataState::Valid(metadata) => (String::new(), metadata.skip_specs, false),
        MetadataState::Missing if project_schema.usable => (
            project_schema
                .schema
                .clone()
                .unwrap_or_else(|| SUPPORTED_SCHEMA.to_string()),
            false,
            true,
        ),
        MetadataState::Missing | MetadataState::Invalid => (String::new(), false, false),
    };

    let (specs, delta_spec_modified_at) = if skip_specs {
        (ArtifactState::Skipped, None)
    } else {
        inspect_delta_specs(effective_root, directory, &mut diagnostics)
    };
    let schema_supported = schema_usable && schema == SUPPORTED_SCHEMA;
    if schema_usable && !schema_supported {
        diagnostics.push(Diagnostic::warning(
            "openspec.unsupported_schema",
            "A change uses an unsupported OpenSpec schema.",
        ));
    } else if !schema_usable {
        diagnostics.push(Diagnostic::warning(
            "openspec.schema_unavailable",
            "A change has no usable OpenSpec schema metadata.",
        ));
    }

    let readiness = schema_supported.then(|| {
        let ready = proposal == ArtifactState::Present
            && design == ArtifactState::Present
            && tasks_state == ArtifactState::Present
            && matches!(specs, ArtifactState::Present | ArtifactState::Skipped);
        ArtifactReadiness {
            proposal,
            design,
            tasks: tasks_state,
            specs,
            ready,
        }
    });
    let delivery = tasks.as_ref().map(TaskProgress::delivery_state);
    let archive_candidate = schema_supported.then_some(false);
    let source_modified_at = latest_time([
        metadata_modified_at,
        proposal_inspection.modified_at,
        design_inspection.modified_at,
        tasks_inspection.modified_at,
        delta_spec_modified_at,
    ]);

    ChangeSummary {
        id,
        schema: schema_usable.then_some(schema),
        readiness,
        tasks,
        delivery,
        validation: ValidationState::Unavailable,
        archive_candidate,
        source_modified_at,
        diagnostics,
    }
}

fn read_change_metadata(
    effective_root: &Path,
    path: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) -> (MetadataState, Option<chrono::DateTime<chrono::Utc>>) {
    let read = match read_bounded_descendant(effective_root, path, CHANGE_METADATA_LIMIT) {
        Ok(read) => read,
        Err(DescendantReadError::Missing) => return (MetadataState::Missing, None),
        Err(DescendantReadError::EscapesRoot) => {
            diagnostics.push(Diagnostic::error(
                "openspec.change_metadata_path_escape",
                "Change metadata resolves outside the project.",
            ));
            return (MetadataState::Invalid, None);
        }
        Err(DescendantReadError::NotFile) => {
            diagnostics.push(Diagnostic::error(
                "openspec.change_metadata_not_file",
                "Change metadata is not a regular file.",
            ));
            return (MetadataState::Invalid, None);
        }
        Err(DescendantReadError::TooLarge { .. }) => {
            diagnostics.push(Diagnostic::error(
                "openspec.change_metadata_too_large",
                "Change metadata exceeds the supported size limit.",
            ));
            return (MetadataState::Invalid, None);
        }
        Err(DescendantReadError::Unreadable) => {
            diagnostics.push(Diagnostic::error(
                "openspec.change_metadata_unreadable",
                "Change metadata cannot be inspected.",
            ));
            return (MetadataState::Invalid, None);
        }
    };
    let timestamp = read.modified_at;
    match serde_yaml::from_slice::<ChangeMetadata>(&read.bytes) {
        Ok(metadata) => (MetadataState::Valid(metadata), timestamp),
        Err(_) => {
            diagnostics.push(Diagnostic::error(
                "openspec.change_metadata_invalid",
                "Change metadata is invalid.",
            ));
            (MetadataState::Invalid, timestamp)
        }
    }
}

#[derive(Debug)]
struct MarkdownInspection {
    state: ArtifactState,
    modified_at: Option<chrono::DateTime<chrono::Utc>>,
    bytes: Option<Vec<u8>>,
}

impl MarkdownInspection {
    fn without_content(state: ArtifactState) -> Self {
        Self {
            state,
            modified_at: None,
            bytes: None,
        }
    }
}

fn inspect_markdown(
    effective_root: &Path,
    path: &Path,
    code_prefix: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> MarkdownInspection {
    let read = match read_bounded_descendant(effective_root, path, MARKDOWN_LIMIT) {
        Ok(read) => read,
        Err(DescendantReadError::Missing) => {
            return MarkdownInspection::without_content(ArtifactState::Missing);
        }
        Err(DescendantReadError::EscapesRoot) => {
            diagnostics.push(Diagnostic::error(
                format!("{code_prefix}_path_escape"),
                "A recognized OpenSpec artifact resolves outside the project.",
            ));
            return MarkdownInspection::without_content(ArtifactState::Invalid);
        }
        Err(DescendantReadError::NotFile) => {
            diagnostics.push(Diagnostic::error(
                format!("{code_prefix}_not_file"),
                "A recognized OpenSpec artifact is not a regular file.",
            ));
            return MarkdownInspection::without_content(ArtifactState::Invalid);
        }
        Err(DescendantReadError::TooLarge { .. }) => {
            diagnostics.push(Diagnostic::error(
                format!("{code_prefix}_too_large"),
                "A recognized OpenSpec artifact exceeds the supported size limit.",
            ));
            return MarkdownInspection::without_content(ArtifactState::TooLarge);
        }
        Err(DescendantReadError::Unreadable) => {
            diagnostics.push(Diagnostic::error(
                format!("{code_prefix}_unreadable"),
                "A recognized OpenSpec artifact cannot be inspected.",
            ));
            return MarkdownInspection::without_content(ArtifactState::Unreadable);
        }
    };

    if std::str::from_utf8(&read.bytes).is_err() {
        diagnostics.push(Diagnostic::error(
            format!("{code_prefix}_invalid"),
            "A recognized OpenSpec artifact is not valid UTF-8 Markdown.",
        ));
        MarkdownInspection {
            state: ArtifactState::Invalid,
            modified_at: read.modified_at,
            bytes: None,
        }
    } else {
        MarkdownInspection {
            state: ArtifactState::Present,
            modified_at: read.modified_at,
            bytes: Some(read.bytes),
        }
    }
}

fn inspect_delta_specs(
    effective_root: &Path,
    change_root: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) -> (ArtifactState, Option<chrono::DateTime<chrono::Utc>>) {
    let specs_root = change_root.join("specs");
    let capabilities = match direct_child_directories(
        effective_root,
        &specs_root,
        "openspec.delta_specs",
        diagnostics,
        false,
    ) {
        Some(capabilities) if !capabilities.is_empty() => capabilities,
        _ => return (ArtifactState::Missing, None),
    };
    let mut states = Vec::with_capacity(capabilities.len());
    let mut modified = Vec::with_capacity(capabilities.len());
    for (_, capability_root) in capabilities {
        let inspection = inspect_markdown(
            effective_root,
            &capability_root.join("spec.md"),
            "openspec.delta_spec",
            diagnostics,
        );
        states.push(inspection.state);
        modified.push(inspection.modified_at);
    }
    let state = if states.contains(&ArtifactState::Present) {
        ArtifactState::Present
    } else if states.contains(&ArtifactState::TooLarge) {
        ArtifactState::TooLarge
    } else if states.contains(&ArtifactState::Invalid) {
        ArtifactState::Invalid
    } else if states.contains(&ArtifactState::Unreadable) {
        ArtifactState::Unreadable
    } else {
        ArtifactState::Missing
    };
    (state, latest_time(modified))
}

fn latest_delta_spec_modified_at(
    effective_root: &Path,
    change_root: &Path,
) -> Option<chrono::DateTime<chrono::Utc>> {
    let mut ignored = Vec::new();
    let capabilities = direct_child_directories(
        effective_root,
        &change_root.join("specs"),
        "openspec.delta_specs",
        &mut ignored,
        false,
    )?;
    capabilities
        .into_iter()
        .filter_map(|(_, directory)| {
            let path = directory.join("spec.md");
            descendant_file_modified_at(effective_root, &path)
                .ok()
                .flatten()
        })
        .max()
}

fn recognized_change_modified_at(
    effective_root: &Path,
    change_root: &Path,
) -> Option<chrono::DateTime<chrono::Utc>> {
    let root_files = [".openspec.yaml", "proposal.md", "design.md", "tasks.md"]
        .into_iter()
        .filter_map(|name| {
            let path = change_root.join(name);
            descendant_file_modified_at(effective_root, &path)
                .ok()
                .flatten()
        });
    root_files
        .chain(latest_delta_spec_modified_at(effective_root, change_root))
        .max()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskParseError {
    LimitExceeded,
}

/// Count CommonMark task-list markers. No task text is retained, and parsing
/// stops as soon as the bounded item count is exceeded.
pub fn parse_task_progress(
    markdown: &str,
    item_limit: usize,
) -> Result<TaskProgress, TaskParseError> {
    let mut total = 0usize;
    let mut completed = 0usize;

    for event in Parser::new_ext(markdown, Options::ENABLE_TASKLISTS) {
        if let Event::TaskListMarker(done) = event {
            total = total.saturating_add(1);
            if total > item_limit {
                return Err(TaskParseError::LimitExceeded);
            }
            completed += usize::from(done);
        }
    }

    Ok(TaskProgress { completed, total })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TaskReadError {
    LimitExceeded,
    InvalidUtf8,
}

fn read_tasks(bytes: &[u8]) -> Result<TaskProgress, TaskReadError> {
    let source = std::str::from_utf8(bytes).map_err(|_| TaskReadError::InvalidUtf8)?;
    parse_task_progress(source, TASK_LIMIT).map_err(|_| TaskReadError::LimitExceeded)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Config, Project};
    use crate::planning::root::resolve_effective_root;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::fs;
    use tempfile::tempdir;

    #[derive(Debug, Default)]
    struct MissingValidationRunner;

    impl OpenSpecValidationRunner for MissingValidationRunner {
        fn validate(
            &self,
            _project_root: &Path,
            _change_id: &str,
        ) -> Result<ValidationProcessOutput, ValidationRunError> {
            Err(ValidationRunError::Missing)
        }
    }

    #[derive(Debug)]
    struct FixtureValidationRunner {
        results: RefCell<VecDeque<Result<ValidationProcessOutput, ValidationRunError>>>,
        calls: RefCell<Vec<(PathBuf, String)>>,
    }

    impl FixtureValidationRunner {
        fn new(
            results: impl IntoIterator<Item = Result<ValidationProcessOutput, ValidationRunError>>,
        ) -> Self {
            Self {
                results: RefCell::new(results.into_iter().collect()),
                calls: RefCell::new(Vec::new()),
            }
        }
    }

    impl OpenSpecValidationRunner for FixtureValidationRunner {
        fn validate(
            &self,
            project_root: &Path,
            change_id: &str,
        ) -> Result<ValidationProcessOutput, ValidationRunError> {
            self.calls
                .borrow_mut()
                .push((project_root.to_path_buf(), change_id.to_string()));
            self.results
                .borrow_mut()
                .pop_front()
                .expect("fixture validation result")
        }
    }

    fn fixture() -> (tempfile::TempDir, EffectiveRoot, PathBuf) {
        let temp = tempdir().unwrap();
        let project_root = temp.path().join("work").join("api");
        let openspec = project_root.join("openspec");
        fs::create_dir_all(&openspec).unwrap();
        let config = Config {
            base_root: temp.path().to_string_lossy().into_owned(),
            ..Config::default()
        };
        let project = Project::new("api".into(), "work".into(), "org/api".into(), "api".into());
        let effective = resolve_effective_root(&config, &project).root.unwrap();
        let openspec = effective.path().join("openspec");
        (temp, effective, openspec)
    }

    fn write_complete_change(root: &Path, id: &str, metadata: &str) {
        let change = root.join("changes").join(id);
        fs::create_dir_all(change.join("specs/capability")).unwrap();
        fs::write(change.join(".openspec.yaml"), metadata).unwrap();
        fs::write(change.join("proposal.md"), "# Proposal").unwrap();
        fs::write(change.join("design.md"), "# Design").unwrap();
        fs::write(change.join("tasks.md"), "- [x] first\n- [ ] second").unwrap();
        fs::write(change.join("specs/capability/spec.md"), "# Delta").unwrap();
    }

    fn scan_without_cli(
        effective: &EffectiveRoot,
        openspec: &Path,
        source: PlanningSource,
    ) -> PlanningSummary {
        scan_openspec_with_runner(effective, openspec, source, &MissingValidationRunner)
    }

    fn validation_output(change_id: &str, valid: bool, success: bool) -> ValidationProcessOutput {
        ValidationProcessOutput {
            success,
            stdout: format!(
                r#"{{"version":"1.0.0","results":{{"changes":[{{"name":"{change_id}","valid":{valid}}}]}},"summary":{{"total":1,"valid":1,"invalid":0}}}}"#
            )
            .into_bytes(),
            stdout_truncated: false,
            stderr_truncated: false,
        }
    }

    fn raw_validation_output(success: bool, stdout: impl Into<Vec<u8>>) -> ValidationProcessOutput {
        ValidationProcessOutput {
            success,
            stdout: stdout.into(),
            stdout_truncated: false,
            stderr_truncated: false,
        }
    }

    #[cfg(unix)]
    fn write_executable_script(directory: &Path, name: &str, source: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;

        let path = directory.join(name);
        fs::write(&path, source).unwrap();
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_mode(0o700);
        fs::set_permissions(&path, permissions).unwrap();
        path
    }

    #[test]
    fn task_parser_ignores_fences_and_accepts_uppercase_x() {
        let source = r#"
- [ ] pending
  - [x] nested complete
```md
- [x] example only
```
~~~text
1. [ ] example only
~~~
1. [X] ordered complete
- nested example
    ```
    - [x] ignored nested fence task
    ```
- ```
  - [ ] ignored list fence task
  ```
- [?] ignored
"#;
        assert_eq!(
            parse_task_progress(source, TASK_LIMIT).unwrap(),
            TaskProgress {
                completed: 2,
                total: 3
            }
        );
    }

    #[test]
    fn task_parser_enforces_item_limit() {
        assert_eq!(
            parse_task_progress("- [ ] one\n- [x] two", 1),
            Err(TaskParseError::LimitExceeded)
        );

        let oversized = "- [ ] item\n".repeat(TASK_LIMIT + 1);
        assert_eq!(
            parse_task_progress(&oversized, TASK_LIMIT),
            Err(TaskParseError::LimitExceeded)
        );
    }

    #[test]
    fn task_parser_ignores_ordered_list_fences_and_indented_code() {
        let source = r#"
    - [x] indented code, not a task

1. ```md
   - [x] fenced example, not a task
   ```
2. [ ] real ordered task

> - [X] real quoted task
"#;
        assert_eq!(
            parse_task_progress(source, TASK_LIMIT).unwrap(),
            TaskProgress {
                completed: 1,
                total: 2
            }
        );
    }

    #[test]
    fn validation_parser_accepts_official_and_legacy_v1_documents() {
        let official = br#"{
            "version": "1.4.2",
            "results": {
                "changes": [{"name": "add-search", "valid": true, "warnings": []}]
            },
            "summary": {"total": 1, "valid": 1, "invalid": 0}
        }"#;
        assert_eq!(
            parse_validation_document(official, "add-search"),
            Ok(ParsedValidation::Valid)
        );

        let legacy = br#"{
            "version": "1.0",
            "items": [{
                "id": "add-search",
                "type": "change",
                "valid": false,
                "issues": []
            }]
        }"#;
        assert_eq!(
            parse_validation_document(legacy, "add-search"),
            Ok(ParsedValidation::Invalid)
        );
    }

    #[test]
    fn validation_parser_rejects_malformed_ambiguous_and_incompatible_documents() {
        assert_eq!(
            parse_validation_document(b"{", "change"),
            Err(ValidationParseError::Malformed)
        );
        assert_eq!(
            parse_validation_document(
                br#"{"version":"2.0.0","results":{"changes":[{"name":"change","valid":true}]}}"#,
                "change"
            ),
            Err(ValidationParseError::Incompatible)
        );
        assert_eq!(
            parse_validation_document(
                br#"{"version":"1.0.0","results":{"changes":[
                    {"name":"change","valid":true},
                    {"name":"other","valid":true}
                ]}}"#,
                "change"
            ),
            Err(ValidationParseError::Incompatible)
        );
        assert_eq!(
            parse_validation_document(
                br#"{"version":"1.0.0","results":{"changes":[{"name":"other","valid":true}]}}"#,
                "change"
            ),
            Err(ValidationParseError::Incompatible)
        );
    }

    #[test]
    fn cli_enrichment_updates_validation_and_archive_candidates() {
        let (_temp, effective, openspec) = fixture();
        write_complete_change(&openspec, "a-valid", "schema: spec-driven");
        write_complete_change(&openspec, "b-invalid", "schema: spec-driven");
        fs::write(
            openspec.join("changes/a-valid/tasks.md"),
            "- [x] first\n- [X] second",
        )
        .unwrap();
        fs::write(
            openspec.join("changes/b-invalid/tasks.md"),
            "- [x] first\n- [x] second",
        )
        .unwrap();
        let runner = FixtureValidationRunner::new([
            Ok(validation_output("a-valid", true, true)),
            Ok(validation_output("b-invalid", false, false)),
        ]);

        let summary =
            scan_openspec_with_runner(&effective, &openspec, PlanningSource::Configured, &runner);
        let valid = &summary.active_changes[0];
        let invalid = &summary.active_changes[1];
        assert_eq!(valid.validation, ValidationState::Valid);
        assert_eq!(valid.archive_candidate, Some(true));
        assert_eq!(invalid.validation, ValidationState::Invalid);
        assert_eq!(invalid.archive_candidate, Some(false));
        assert!(
            invalid
                .diagnostics
                .iter()
                .any(|item| item.code == "openspec.cli_nonzero")
        );
        assert_eq!(
            runner.calls.borrow().as_slice(),
            &[
                (effective.path().to_path_buf(), "a-valid".to_string()),
                (effective.path().to_path_buf(), "b-invalid".to_string()),
            ]
        );
    }

    #[test]
    fn cli_failures_keep_filesystem_data_and_sanitize_diagnostics() {
        let (_temp, effective, openspec) = fixture();
        for id in [
            "a-malformed",
            "b-incompatible",
            "c-timeout",
            "d-nonzero",
            "e-output-limit",
        ] {
            write_complete_change(&openspec, id, "schema: spec-driven");
        }
        let mut output_limit = validation_output("e-output-limit", true, true);
        output_limit.stderr_truncated = true;
        let runner = FixtureValidationRunner::new([
            Ok(raw_validation_output(true, b"{raw-secret".to_vec())),
            Ok(raw_validation_output(
                true,
                br#"{"version":"2.0.0","results":{"changes":[{"name":"b-incompatible","valid":true}]}}"#
                    .to_vec(),
            )),
            Err(ValidationRunError::Timeout),
            Ok(raw_validation_output(
                false,
                b"raw-secret process failure".to_vec(),
            )),
            Ok(output_limit),
        ]);

        let summary =
            scan_openspec_with_runner(&effective, &openspec, PlanningSource::Configured, &runner);
        assert_eq!(summary.active_changes.len(), 5);
        assert!(summary.active_changes.iter().all(|change| {
            change.tasks
                == Some(TaskProgress {
                    completed: 1,
                    total: 2,
                })
                && change.validation == ValidationState::Unavailable
        }));
        let expected_codes = [
            "openspec.cli_malformed_output",
            "openspec.cli_incompatible",
            "openspec.cli_timeout",
            "openspec.cli_nonzero",
            "openspec.cli_output_limit",
        ];
        for (change, expected_code) in summary.active_changes.iter().zip(expected_codes) {
            assert!(
                change
                    .diagnostics
                    .iter()
                    .any(|item| item.code == expected_code)
            );
            assert!(change.diagnostics.iter().all(|item| {
                !item.message.contains("raw-secret")
                    && !item
                        .message
                        .contains(effective.path().to_string_lossy().as_ref())
                    && !item.message.contains(&change.id)
            }));
        }
    }

    #[test]
    fn unsafe_cli_identifier_is_rejected_without_running_a_process() {
        let (_temp, effective, openspec) = fixture();
        write_complete_change(&openspec, "-change;touch-owned", "schema: spec-driven");
        let runner = FixtureValidationRunner::new([]);

        let summary =
            scan_openspec_with_runner(&effective, &openspec, PlanningSource::Configured, &runner);
        let change = &summary.active_changes[0];
        assert_eq!(change.validation, ValidationState::Unavailable);
        assert!(
            change
                .diagnostics
                .iter()
                .any(|item| item.code == "openspec.cli_unsafe_identifier")
        );
        assert!(runner.calls.borrow().is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn system_runner_uses_fixed_argv_cwd_environment_and_null_stdin() {
        let (temp, effective, _openspec) = fixture();
        fs::write(effective.path().join(".runner-cwd-marker"), "").unwrap();
        let script = write_executable_script(
            temp.path(),
            "openspec-fixture",
            r#"#!/bin/sh
set -eu
[ "$#" -eq 7 ]
[ "$1" = "validate" ]
[ "$2" = "safe-change" ]
[ "$3" = "--type" ]
[ "$4" = "change" ]
[ "$5" = "--strict" ]
[ "$6" = "--json" ]
[ "$7" = "--no-interactive" ]
[ "$OPENSPEC_TELEMETRY" = "0" ]
[ "$DO_NOT_TRACK" = "1" ]
[ "$OPENSPEC_CONCURRENCY" = "1" ]
[ -f ".runner-cwd-marker" ]
if IFS= read -r _line; then
    exit 90
fi
printf '%s' '{"version":"1.0.0","results":{"changes":[{"name":"safe-change","valid":true}]}}'
"#,
        );
        let runner = SystemOpenSpecValidationRunner {
            executable: script.into_os_string(),
            timeout: Duration::from_secs(3),
            output_limit: 1024,
        };

        let output = runner.validate(effective.path(), "safe-change").unwrap();
        assert!(output.success);
        assert_eq!(
            parse_validation_document(&output.stdout, "safe-change"),
            Ok(ParsedValidation::Valid)
        );
    }

    #[cfg(unix)]
    #[test]
    fn system_runner_enforces_timeout_and_separate_output_bounds() {
        let (temp, effective, _openspec) = fixture();
        let timeout_script =
            write_executable_script(temp.path(), "openspec-timeout", "#!/bin/sh\nsleep 5\n");
        let timeout_runner = SystemOpenSpecValidationRunner {
            executable: timeout_script.into_os_string(),
            timeout: Duration::from_millis(50),
            output_limit: 32,
        };
        let started = Instant::now();
        assert_eq!(
            timeout_runner.validate(effective.path(), "safe-change"),
            Err(ValidationRunError::Timeout)
        );
        assert!(started.elapsed() < Duration::from_secs(1));

        let output_script = write_executable_script(
            temp.path(),
            "openspec-output",
            "#!/bin/sh\nprintf '0123456789abcdef'\nprintf 'fedcba9876543210' >&2\n",
        );
        let output_runner = SystemOpenSpecValidationRunner {
            executable: output_script.into_os_string(),
            timeout: Duration::from_secs(3),
            output_limit: 8,
        };
        let output = output_runner
            .validate(effective.path(), "safe-change")
            .unwrap();
        assert!(output.success);
        assert_eq!(output.stdout.len(), 8);
        assert!(output.stdout_truncated);
        assert!(output.stderr_truncated);
    }

    #[test]
    fn system_runner_classifies_a_missing_executable() {
        let (temp, effective, _openspec) = fixture();
        let runner = SystemOpenSpecValidationRunner {
            executable: temp.path().join("missing-openspec").into_os_string(),
            timeout: Duration::from_millis(50),
            output_limit: 32,
        };
        assert_eq!(
            runner.validate(effective.path(), "safe-change"),
            Err(ValidationRunError::Missing)
        );
    }

    #[test]
    fn scans_standard_tree_and_separates_archive() {
        let (_temp, effective, openspec) = fixture();
        fs::create_dir_all(openspec.join("specs/current")).unwrap();
        fs::write(openspec.join("specs/current/spec.md"), "# Current").unwrap();
        write_complete_change(&openspec, "active", "schema: spec-driven");
        fs::create_dir_all(openspec.join("changes/archive/old")).unwrap();
        fs::write(
            openspec.join("changes/archive/old/proposal.md"),
            "# Archived",
        )
        .unwrap();

        let summary = scan_without_cli(&effective, &openspec, PlanningSource::Configured);
        assert_eq!(summary.state, PlanningState::Degraded);
        assert_eq!(summary.capabilities[0].id, "current");
        assert_eq!(summary.active_changes.len(), 1);
        assert_eq!(summary.archived_count, 1);
        assert_eq!(
            summary.active_changes[0].tasks,
            Some(TaskProgress {
                completed: 1,
                total: 2
            })
        );
        assert_eq!(
            summary.active_changes[0].validation,
            ValidationState::Unavailable
        );
        assert_eq!(summary.active_changes[0].archive_candidate, Some(false));
        assert!(
            summary
                .diagnostics
                .iter()
                .any(|item| item.code == "openspec.cli_unavailable")
        );
    }

    #[test]
    fn archived_only_tree_has_no_active_delivery_progress() {
        let (_temp, effective, openspec) = fixture();
        fs::create_dir_all(openspec.join("changes/archive/completed")).unwrap();
        fs::write(
            openspec.join("changes/archive/completed/tasks.md"),
            "- [x] historical task",
        )
        .unwrap();

        let summary = scan_without_cli(&effective, &openspec, PlanningSource::Inferred);
        assert!(summary.active_changes.is_empty());
        assert_eq!(summary.archived_count, 1);
        assert_eq!(summary.archived_changes[0].id, "completed");
    }

    #[test]
    fn skip_specs_is_ready_without_delta_specs() {
        let (_temp, effective, openspec) = fixture();
        let change = openspec.join("changes/no-delta");
        fs::create_dir_all(&change).unwrap();
        fs::write(
            change.join(".openspec.yaml"),
            "schema: spec-driven\nskip_specs: true",
        )
        .unwrap();
        fs::write(change.join("proposal.md"), "# Proposal").unwrap();
        fs::write(change.join("design.md"), "# Design").unwrap();
        fs::write(change.join("tasks.md"), "- [x] done").unwrap();

        let summary = scan_without_cli(&effective, &openspec, PlanningSource::Configured);
        let change = &summary.active_changes[0];
        assert_eq!(
            change.readiness.as_ref().unwrap().specs,
            ArtifactState::Skipped
        );
        assert!(change.readiness.as_ref().unwrap().ready);
    }

    #[test]
    fn unsupported_schema_stays_visible_without_readiness_claim() {
        let (_temp, effective, openspec) = fixture();
        write_complete_change(&openspec, "custom", "schema: custom-flow");

        let summary = scan_without_cli(&effective, &openspec, PlanningSource::Configured);
        let change = &summary.active_changes[0];
        assert_eq!(change.schema.as_deref(), Some("custom-flow"));
        assert!(change.readiness.is_none());
        assert!(change.archive_candidate.is_none());
        assert!(
            change
                .diagnostics
                .iter()
                .any(|item| item.code == "openspec.unsupported_schema")
        );
    }

    #[test]
    fn malformed_change_is_isolated_from_healthy_change() {
        let (_temp, effective, openspec) = fixture();
        write_complete_change(&openspec, "healthy", "schema: spec-driven");
        write_complete_change(&openspec, "malformed", "schema: [");

        let summary = scan_without_cli(&effective, &openspec, PlanningSource::Configured);
        assert_eq!(summary.active_changes.len(), 2);
        let healthy = summary
            .active_changes
            .iter()
            .find(|change| change.id == "healthy")
            .unwrap();
        let malformed = summary
            .active_changes
            .iter()
            .find(|change| change.id == "malformed")
            .unwrap();
        assert!(healthy.readiness.as_ref().unwrap().ready);
        assert!(malformed.readiness.is_none());
    }

    #[test]
    fn malformed_project_schema_only_blocks_changes_that_need_its_fallback() {
        let (_temp, effective, openspec) = fixture();
        fs::write(openspec.join("config.yaml"), "schema: [").unwrap();
        write_complete_change(&openspec, "explicit", "schema: spec-driven");
        let fallback = openspec.join("changes/fallback");
        fs::create_dir_all(fallback.join("specs/capability")).unwrap();
        fs::write(fallback.join("proposal.md"), "# Proposal").unwrap();
        fs::write(fallback.join("design.md"), "# Design").unwrap();
        fs::write(fallback.join("tasks.md"), "- [ ] task").unwrap();
        fs::write(fallback.join("specs/capability/spec.md"), "# Delta").unwrap();

        let summary = scan_without_cli(&effective, &openspec, PlanningSource::Configured);
        let explicit = summary
            .active_changes
            .iter()
            .find(|change| change.id == "explicit")
            .unwrap();
        let fallback = summary
            .active_changes
            .iter()
            .find(|change| change.id == "fallback")
            .unwrap();
        assert!(explicit.readiness.as_ref().unwrap().ready);
        assert!(fallback.readiness.is_none());
    }

    #[test]
    fn project_and_change_metadata_limits_are_isolated() {
        let (_temp, effective, openspec) = fixture();
        fs::write(
            openspec.join("config.yaml"),
            vec![b'a'; OPENSPEC_CONFIG_LIMIT + 1],
        )
        .unwrap();
        let change = openspec.join("changes/oversized");
        fs::create_dir_all(&change).unwrap();
        fs::write(
            change.join(".openspec.yaml"),
            vec![b'a'; CHANGE_METADATA_LIMIT + 1],
        )
        .unwrap();

        let summary = scan_without_cli(&effective, &openspec, PlanningSource::Configured);
        assert_eq!(summary.state, PlanningState::Degraded);
        assert!(
            summary
                .diagnostics
                .iter()
                .any(|item| item.code == "openspec.config_too_large")
        );
        assert!(
            summary.active_changes[0]
                .diagnostics
                .iter()
                .any(|item| item.code == "openspec.change_metadata_too_large")
        );
    }

    #[test]
    fn aggregate_scan_budget_stops_before_artifact_reads_or_cli_validation() {
        let (_temp, effective, openspec) = fixture();
        write_complete_change(&openspec, "too-large", "schema: spec-driven");
        let runner = FixtureValidationRunner::new([]);

        let summary = scan_openspec_with_runner_and_budget(
            &effective,
            &openspec,
            PlanningSource::Configured,
            &runner,
            ScanBudget {
                entries: 100,
                recognized_bytes: 8,
            },
        );

        assert_eq!(summary.state, PlanningState::Degraded);
        assert!(summary.active_changes.is_empty());
        assert!(runner.calls.borrow().is_empty());
        assert_eq!(summary.diagnostics[0].code, "openspec.scan_budget_exceeded");
        assert!(summary.diagnostics[0].message.len() < 128);
    }

    #[test]
    fn aggregate_entry_budget_is_enforced_independently_of_file_sizes() {
        let (_temp, effective, openspec) = fixture();
        fs::create_dir_all(openspec.join("changes/one")).unwrap();
        fs::create_dir_all(openspec.join("changes/two")).unwrap();

        let summary = scan_openspec_with_runner_and_budget(
            &effective,
            &openspec,
            PlanningSource::Configured,
            &MissingValidationRunner,
            ScanBudget {
                entries: 2,
                recognized_bytes: u64::MAX,
            },
        );

        assert_eq!(summary.state, PlanningState::Degraded);
        assert_eq!(summary.diagnostics[0].code, "openspec.scan_budget_exceeded");
    }

    #[test]
    fn oversized_markdown_is_scoped_to_its_change() {
        let (_temp, effective, openspec) = fixture();
        write_complete_change(&openspec, "large", "schema: spec-driven");
        let proposal = openspec.join("changes/large/proposal.md");
        fs::File::create(&proposal)
            .unwrap()
            .set_len(MARKDOWN_LIMIT as u64 + 1)
            .unwrap();

        let summary = scan_without_cli(&effective, &openspec, PlanningSource::Configured);
        let change = &summary.active_changes[0];
        assert_eq!(
            change.readiness.as_ref().unwrap().proposal,
            ArtifactState::TooLarge
        );
        assert!(!change.readiness.as_ref().unwrap().ready);
        assert!(
            change
                .diagnostics
                .iter()
                .any(|item| item.code == "openspec.proposal_too_large")
        );
    }

    #[cfg(unix)]
    #[test]
    fn artifact_symlink_escape_is_rejected() {
        use std::os::unix::fs::symlink;
        let (temp, effective, openspec) = fixture();
        write_complete_change(&openspec, "escape", "schema: spec-driven");
        let proposal = openspec.join("changes/escape/proposal.md");
        fs::remove_file(&proposal).unwrap();
        let external = temp.path().join("external.md");
        fs::write(&external, "# External").unwrap();
        symlink(&external, &proposal).unwrap();

        let summary = scan_without_cli(&effective, &openspec, PlanningSource::Configured);
        let change = &summary.active_changes[0];
        assert_eq!(
            change.readiness.as_ref().unwrap().proposal,
            ArtifactState::Invalid
        );
        assert!(
            change
                .diagnostics
                .iter()
                .any(|item| item.code == "openspec.proposal_path_escape")
        );
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_change_directory_is_refused() {
        use std::os::unix::fs::symlink;
        let (temp, effective, openspec) = fixture();
        let external = temp.path().join("external-change");
        fs::create_dir_all(&external).unwrap();
        fs::create_dir_all(openspec.join("changes")).unwrap();
        symlink(&external, openspec.join("changes/link")).unwrap();

        let summary = scan_without_cli(&effective, &openspec, PlanningSource::Configured);
        assert!(summary.active_changes.is_empty());
        assert!(
            summary
                .diagnostics
                .iter()
                .any(|item| item.code == "openspec.changes_symlink")
        );
    }

    #[test]
    fn configured_empty_root_is_degraded_with_a_layout_diagnostic() {
        let (_temp, effective, openspec) = fixture();
        let summary = scan_without_cli(&effective, &openspec, PlanningSource::Configured);

        assert_eq!(summary.state, PlanningState::Degraded);
        assert!(
            summary
                .diagnostics
                .iter()
                .any(|item| item.code == "openspec.layout_missing")
        );
    }

    #[test]
    fn missing_current_capability_spec_is_a_scoped_error() {
        let (_temp, effective, openspec) = fixture();
        fs::create_dir_all(openspec.join("specs/current")).unwrap();

        let summary = scan_without_cli(&effective, &openspec, PlanningSource::Configured);
        assert_eq!(summary.state, PlanningState::Degraded);
        assert_eq!(summary.capabilities[0].spec, ArtifactState::Missing);
        assert!(summary.capabilities[0].diagnostics.iter().any(|item| {
            item.code == "openspec.capability_spec_missing"
                && item.severity == crate::planning::model::DiagnosticSeverity::Error
        }));
    }

    #[test]
    fn inference_requires_recognizable_layout() {
        let (_temp, effective, openspec) = fixture();
        assert_eq!(discover_inferred_root(&effective).unwrap(), None);
        fs::write(openspec.join("changes"), "not a directory").unwrap();
        assert_eq!(discover_inferred_root(&effective).unwrap(), None);
        fs::remove_file(openspec.join("changes")).unwrap();
        fs::create_dir_all(openspec.join("changes")).unwrap();
        assert!(discover_inferred_root(&effective).unwrap().is_some());
    }

    #[cfg(unix)]
    #[test]
    fn inference_rejects_symlink_only_markers() {
        use std::os::unix::fs::symlink;

        let (temp, effective, openspec) = fixture();
        let external = temp.path().join("external-changes");
        fs::create_dir(&external).unwrap();
        symlink(&external, openspec.join("changes")).unwrap();

        assert_eq!(discover_inferred_root(&effective).unwrap(), None);
    }
}
