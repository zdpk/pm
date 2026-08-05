use crate::models::PortKind;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const DIAGNOSTIC_CODE_LIMIT: usize = 96;
pub const DIAGNOSTIC_MESSAGE_LIMIT: usize = 512;

/// A stable, sanitized diagnostic suitable for the public planning read model.
///
/// Detailed parser and filesystem errors stay local to the scanner. Public
/// callers receive a bounded code/message pair and never a source path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub code: String,
    pub severity: DiagnosticSeverity,
    pub message: String,
}

impl Diagnostic {
    pub fn new(
        code: impl Into<String>,
        severity: DiagnosticSeverity,
        message: impl Into<String>,
    ) -> Self {
        let code = code.into();
        let message = message.into();
        Self {
            code: if is_stable_diagnostic_code(&code) {
                code
            } else {
                "diagnostic.invalid_code".to_string()
            },
            severity,
            message: bounded_utf8(message, DIAGNOSTIC_MESSAGE_LIMIT),
        }
    }

    pub fn warning(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(code, DiagnosticSeverity::Warning, message)
    }

    pub fn error(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(code, DiagnosticSeverity::Error, message)
    }
}

fn is_stable_diagnostic_code(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= DIAGNOSTIC_CODE_LIMIT
        && code.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-')
        })
}

fn bounded_utf8(mut value: String, limit: usize) -> String {
    if value.len() <= limit {
        return value;
    }
    let mut end = limit;
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    value.truncate(end);
    value
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticSeverity {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RootState {
    Available,
    Missing,
    Unreadable,
    InvalidLink,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductKind {
    Application,
    Service,
    Library,
    Tool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductStatus {
    Active,
    Paused,
    Archived,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductStage {
    Discovery,
    Planning,
    Build,
    Operate,
    Sunset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductState {
    Configured,
    Missing,
    Invalid,
    UnsupportedVersion,
    TooLarge,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductSource {
    ProductDescriptor,
    ManifestFallback,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductSummary {
    pub state: ProductState,
    pub source: ProductSource,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<ProductKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ProductStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage: Option<ProductStage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_modified_at: Option<DateTime<Utc>>,
}

impl ProductSummary {
    pub fn fallback(project_name: impl Into<String>, state: ProductState) -> Self {
        Self {
            state,
            source: ProductSource::ManifestFallback,
            name: project_name.into(),
            kind: None,
            summary: None,
            status: None,
            stage: None,
            source_modified_at: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrdState {
    Present,
    Missing,
    InvalidPath,
    NotFile,
    Unreadable,
    NotConfigured,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrdSummary {
    pub state: PrdState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_modified_at: Option<DateTime<Utc>>,
}

impl PrdSummary {
    pub fn with_state(state: PrdState) -> Self {
        Self {
            state,
            path: None,
            source_modified_at: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TechnicalProfileState {
    Configured,
    ManifestCache,
    Missing,
    Invalid,
    TooLarge,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TechnicalProfileSource {
    ProjectYaml,
    ManifestCache,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceTechnicalSummary {
    pub id: String,
    pub directory: String,
    pub language: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub framework: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port_kind: Option<PortKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuideSummary {
    pub id: String,
    pub available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppliedRepoSpecSummary {
    pub id: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TechnicalProfileSummary {
    pub state: TechnicalProfileState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<TechnicalProfileSource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub framework: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_version: Option<String>,
    pub services: Vec<ServiceTechnicalSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guide: Option<GuideSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repo_spec: Option<AppliedRepoSpecSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_modified_at: Option<DateTime<Utc>>,
}

impl TechnicalProfileSummary {
    pub fn with_state(state: TechnicalProfileState) -> Self {
        Self {
            state,
            source: None,
            language: None,
            framework: None,
            config_version: None,
            services: Vec::new(),
            guide: None,
            repo_spec: None,
            source_modified_at: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanningProviderKind {
    Openspec,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanningSource {
    Configured,
    Inferred,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanningState {
    Available,
    Degraded,
    Missing,
    Invalid,
    NotConfigured,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactState {
    Present,
    Missing,
    Skipped,
    TooLarge,
    Invalid,
    Unreadable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactReadiness {
    pub proposal: ArtifactState,
    pub design: ArtifactState,
    pub tasks: ArtifactState,
    pub specs: ArtifactState,
    pub ready: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryState {
    NoTasks,
    NotStarted,
    InProgress,
    TasksComplete,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskProgress {
    pub completed: usize,
    pub total: usize,
}

impl TaskProgress {
    pub fn delivery_state(&self) -> DeliveryState {
        if self.total == 0 {
            DeliveryState::NoTasks
        } else if self.completed == 0 {
            DeliveryState::NotStarted
        } else if self.completed == self.total {
            DeliveryState::TasksComplete
        } else {
            DeliveryState::InProgress
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationState {
    Valid,
    Invalid,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilitySummary {
    pub id: String,
    pub spec: ArtifactState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_modified_at: Option<DateTime<Utc>>,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchivedChangeSummary {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_modified_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeSummary {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub readiness: Option<ArtifactReadiness>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tasks: Option<TaskProgress>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery: Option<DeliveryState>,
    pub validation: ValidationState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archive_candidate: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_modified_at: Option<DateTime<Utc>>,
    pub diagnostics: Vec<Diagnostic>,
}

impl ChangeSummary {
    /// Apply optional validation enrichment without conflating it with task
    /// completion. Unsupported schemas retain `archive_candidate: None`.
    pub fn set_validation(&mut self, validation: ValidationState) {
        self.validation = validation;
        if let (Some(readiness), Some(tasks), Some(_)) =
            (&self.readiness, &self.tasks, self.archive_candidate)
        {
            self.archive_candidate = Some(
                readiness.ready
                    && tasks.total > 0
                    && tasks.completed == tasks.total
                    && validation == ValidationState::Valid,
            );
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanningSummary {
    pub state: PlanningState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<PlanningProviderKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<PlanningSource>,
    pub capabilities: Vec<CapabilitySummary>,
    pub active_changes: Vec<ChangeSummary>,
    pub archived_changes: Vec<ArchivedChangeSummary>,
    pub archived_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_modified_at: Option<DateTime<Utc>>,
    pub diagnostics: Vec<Diagnostic>,
}

impl PlanningSummary {
    pub fn with_state(state: PlanningState) -> Self {
        Self {
            state,
            provider: None,
            source: None,
            capabilities: Vec::new(),
            active_changes: Vec::new(),
            archived_changes: Vec::new(),
            archived_count: 0,
            source_modified_at: None,
            diagnostics: Vec::new(),
        }
    }
}

/// The provider-neutral, privacy-reviewed projection for one manifest project.
///
/// Manifest notes, tags, remotes, link targets, commands, and source bodies are
/// deliberately absent from this DTO.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectPortfolioEntry {
    pub id: String,
    pub workspace: String,
    pub project: String,
    pub root_state: RootState,
    pub product: ProductSummary,
    pub prd: PrdSummary,
    pub technical_profile: TechnicalProfileSummary,
    pub planning: PlanningSummary,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub freshness: Option<DateTime<Utc>>,
    pub diagnostics: Vec<Diagnostic>,
}

pub fn latest_time(
    values: impl IntoIterator<Item = Option<DateTime<Utc>>>,
) -> Option<DateTime<Utc>> {
    values.into_iter().flatten().max()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostics_enforce_stable_codes_severity_and_utf8_byte_bounds() {
        let info = Diagnostic::new("planning.ready", DiagnosticSeverity::Info, "ready");
        assert_eq!(info.severity, DiagnosticSeverity::Info);

        let invalid = Diagnostic::warning("Unsafe /tmp/private", "safe");
        assert_eq!(invalid.code, "diagnostic.invalid_code");

        let bounded = Diagnostic::error("planning.too_long", "한".repeat(400));
        assert!(bounded.message.len() <= DIAGNOSTIC_MESSAGE_LIMIT);
        assert!(std::str::from_utf8(bounded.message.as_bytes()).is_ok());
    }

    #[test]
    fn task_progress_keeps_zero_distinct_from_complete() {
        assert_eq!(
            TaskProgress {
                completed: 0,
                total: 0
            }
            .delivery_state(),
            DeliveryState::NoTasks
        );
        assert_eq!(
            TaskProgress {
                completed: 2,
                total: 2
            }
            .delivery_state(),
            DeliveryState::TasksComplete
        );
    }

    #[test]
    fn validation_enrichment_is_required_for_archive_candidate() {
        let mut change = ChangeSummary {
            id: "done".into(),
            schema: Some("spec-driven".into()),
            readiness: Some(ArtifactReadiness {
                proposal: ArtifactState::Present,
                design: ArtifactState::Present,
                tasks: ArtifactState::Present,
                specs: ArtifactState::Present,
                ready: true,
            }),
            tasks: Some(TaskProgress {
                completed: 3,
                total: 3,
            }),
            delivery: Some(DeliveryState::TasksComplete),
            validation: ValidationState::Unavailable,
            archive_candidate: Some(false),
            source_modified_at: None,
            diagnostics: Vec::new(),
        };

        change.set_validation(ValidationState::Valid);
        assert_eq!(change.archive_candidate, Some(true));
        change.set_validation(ValidationState::Invalid);
        assert_eq!(change.archive_candidate, Some(false));
    }

    #[test]
    fn portfolio_entry_serialization_has_no_manifest_sensitive_fields() {
        let entry = ProjectPortfolioEntry {
            id: "work/api".into(),
            workspace: "work".into(),
            project: "api".into(),
            root_state: RootState::Missing,
            product: ProductSummary::fallback("api", ProductState::Missing),
            prd: PrdSummary::with_state(PrdState::Unavailable),
            technical_profile: TechnicalProfileSummary::with_state(
                TechnicalProfileState::Unavailable,
            ),
            planning: PlanningSummary::with_state(PlanningState::Unavailable),
            freshness: None,
            diagnostics: Vec::new(),
        };

        let value = serde_json::to_value(entry).unwrap();
        let object = value.as_object().unwrap();
        assert!(!object.contains_key("remote"));
        assert!(!object.contains_key("note"));
        assert!(!object.contains_key("tags"));
        assert!(!object.contains_key("path"));
    }
}
