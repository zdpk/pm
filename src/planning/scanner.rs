use crate::models::{Config, Manifest, Project};
use crate::planning::config::{
    PRODUCT_DESCRIPTOR_LIMIT, ProductConfigError, ProductConfigV1, parse_product_config,
};
use crate::planning::model::{
    Diagnostic, PlanningProviderKind, PlanningSource, PlanningState, PlanningSummary, PrdState,
    PrdSummary, ProductSource, ProductState, ProductSummary, ProjectPortfolioEntry,
    TechnicalProfileState, TechnicalProfileSummary, latest_time,
};
use crate::planning::openspec::{OpenSpecProvider, PlanningProvider, discover_inferred_root};
use crate::planning::root::{
    DescendantReadError, EffectiveRoot, descendant_file_modified_at, read_bounded_descendant,
    resolve_effective_root,
};
use crate::planning::technical::inspect_technical_profile;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub struct ScanOptions {
    /// Read-only root of either the bundled or already-cloned project config
    /// tree. The scanner never fetches or creates it.
    pub config_repo_root: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct ProjectScanner {
    options: ScanOptions,
}

impl ProjectScanner {
    pub fn new(options: ScanOptions) -> Self {
        Self { options }
    }

    /// Scan only manifest authority. Untracked filesystem directories are
    /// never discovered or adopted.
    pub fn scan_manifest(
        &self,
        config: &Config,
        manifest: &Manifest,
    ) -> Vec<ProjectPortfolioEntry> {
        let system_workspaces: BTreeSet<&str> = manifest
            .workspaces
            .iter()
            .filter(|workspace| workspace.is_system())
            .map(|workspace| workspace.name.as_str())
            .collect();
        let mut projects: BTreeMap<String, &Project> = BTreeMap::new();
        let mut duplicates = BTreeSet::new();

        for project in &manifest.projects {
            if project.workspace.starts_with('.')
                || system_workspaces.contains(project.workspace.as_str())
            {
                continue;
            }
            let id = stable_project_id(project);
            match projects.entry(id.clone()) {
                std::collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert(project);
                }
                std::collections::btree_map::Entry::Occupied(_) => {
                    duplicates.insert(id);
                }
            }
        }

        projects
            .into_iter()
            .map(|(id, project)| {
                let mut entry = self.scan_project(config, project);
                if duplicates.contains(&id) {
                    entry.diagnostics.push(Diagnostic::error(
                        "manifest.duplicate_project",
                        "The manifest contains duplicate entries for this project identity.",
                    ));
                }
                entry
            })
            .collect()
    }

    pub fn scan_project(&self, config: &Config, project: &Project) -> ProjectPortfolioEntry {
        let id = stable_project_id(project);
        let resolution = resolve_effective_root(config, project);
        let mut diagnostics = resolution.diagnostic.into_iter().collect::<Vec<_>>();
        let Some(root) = resolution.root else {
            return ProjectPortfolioEntry {
                id,
                workspace: project.workspace.clone(),
                project: project.name.clone(),
                root_state: resolution.state,
                product: ProductSummary::fallback(project.name.clone(), ProductState::Unavailable),
                prd: PrdSummary::with_state(PrdState::Unavailable),
                technical_profile: TechnicalProfileSummary::with_state(
                    TechnicalProfileState::Unavailable,
                ),
                planning: PlanningSummary::with_state(PlanningState::Unavailable),
                freshness: None,
                diagnostics,
            };
        };

        let descriptor = inspect_descriptor(&root, &mut diagnostics);
        let product = descriptor.product_summary(project);
        let prd = inspect_prd(&root, &descriptor);
        if let Some(diagnostic) = prd.1 {
            diagnostics.push(diagnostic);
        }
        let prd = prd.0;
        let (technical_profile, technical_diagnostics) = inspect_technical_profile(
            &root,
            project.proj.as_ref(),
            project.repo_spec.as_ref(),
            self.resolved_config_repo_root(config).as_deref(),
        );
        diagnostics.extend(technical_diagnostics);
        let planning = inspect_planning(&root, &descriptor);
        let freshness = latest_time([
            product.source_modified_at,
            prd.source_modified_at,
            technical_profile.source_modified_at,
            planning.source_modified_at,
        ]);

        ProjectPortfolioEntry {
            id,
            workspace: project.workspace.clone(),
            project: project.name.clone(),
            root_state: resolution.state,
            product,
            prd,
            technical_profile,
            planning,
            freshness,
            diagnostics,
        }
    }

    pub(crate) fn resolved_config_repo_root(&self, config: &Config) -> Option<PathBuf> {
        if let Some(root) = &self.options.config_repo_root {
            return Some(root.clone());
        }
        if let Some(settings) = &config.config_repo {
            return Some(PathBuf::from(
                shellexpand::tilde(&settings.cache_dir).into_owned(),
            ));
        }
        bundled_configs_path()
    }
}

fn bundled_configs_path() -> Option<PathBuf> {
    let mut directory = std::env::current_exe()
        .ok()
        .and_then(|executable| executable.parent().map(Path::to_path_buf));
    for _ in 0..5 {
        let Some(current) = directory else {
            break;
        };
        let candidate = current.join("configs");
        if candidate.join("manifest.yaml").is_file() {
            return Some(candidate);
        }
        directory = current.parent().map(Path::to_path_buf);
    }

    let candidate = PathBuf::from("configs");
    candidate
        .join("manifest.yaml")
        .is_file()
        .then_some(candidate)
}

fn stable_project_id(project: &Project) -> String {
    format!("{}/{}", project.workspace, project.name)
}

#[derive(Debug)]
enum DescriptorInspection {
    Configured {
        config: ProductConfigV1,
        modified_at: Option<chrono::DateTime<chrono::Utc>>,
    },
    Missing,
    InvalidPrdPath,
    Invalid(ProductState),
}

impl DescriptorInspection {
    fn product_summary(&self, project: &Project) -> ProductSummary {
        match self {
            Self::Configured {
                config,
                modified_at,
            } => ProductSummary {
                state: ProductState::Configured,
                source: ProductSource::ProductDescriptor,
                name: config.name.clone(),
                kind: Some(config.kind),
                summary: Some(config.summary.clone()),
                status: Some(config.status),
                stage: Some(config.stage),
                source_modified_at: *modified_at,
            },
            Self::Missing => ProductSummary::fallback(project.name.clone(), ProductState::Missing),
            Self::InvalidPrdPath => {
                ProductSummary::fallback(project.name.clone(), ProductState::Invalid)
            }
            Self::Invalid(state) => ProductSummary::fallback(project.name.clone(), *state),
        }
    }
}

fn inspect_descriptor(
    root: &EffectiveRoot,
    diagnostics: &mut Vec<Diagnostic>,
) -> DescriptorInspection {
    let candidate = root.path().join(".pm").join("product.yaml");
    let read = match read_bounded_descendant(root.path(), &candidate, PRODUCT_DESCRIPTOR_LIMIT) {
        Ok(read) => read,
        Err(DescendantReadError::Missing) => return DescriptorInspection::Missing,
        Err(DescendantReadError::EscapesRoot) => {
            diagnostics.push(Diagnostic::error(
                "product.path_escape",
                "The product descriptor resolves outside the project.",
            ));
            return DescriptorInspection::Invalid(ProductState::Invalid);
        }
        Err(DescendantReadError::NotFile) => {
            diagnostics.push(Diagnostic::error(
                "product.not_file",
                "The product descriptor is not a regular file.",
            ));
            return DescriptorInspection::Invalid(ProductState::Invalid);
        }
        Err(DescendantReadError::TooLarge { .. }) => {
            diagnostics.push(Diagnostic::error(
                "product.too_large",
                "The product descriptor exceeds the supported size limit.",
            ));
            return DescriptorInspection::Invalid(ProductState::TooLarge);
        }
        Err(DescendantReadError::Unreadable) => {
            diagnostics.push(Diagnostic::error(
                "product.unreadable",
                "The product descriptor cannot be inspected.",
            ));
            return DescriptorInspection::Invalid(ProductState::Unavailable);
        }
    };

    match parse_product_config(&read.bytes) {
        Ok(config) => DescriptorInspection::Configured {
            config,
            modified_at: read.modified_at,
        },
        Err(ProductConfigError::UnsupportedVersion { .. }) => {
            diagnostics.push(Diagnostic::error(
                "product.unsupported_version",
                "The product descriptor uses an unsupported schema version.",
            ));
            DescriptorInspection::Invalid(ProductState::UnsupportedVersion)
        }
        Err(ProductConfigError::InvalidPrdPath) => {
            diagnostics.push(Diagnostic::error(
                "product.invalid",
                "The product descriptor is invalid.",
            ));
            DescriptorInspection::InvalidPrdPath
        }
        Err(ProductConfigError::Invalid { .. }) => {
            diagnostics.push(Diagnostic::error(
                "product.invalid",
                "The product descriptor is invalid.",
            ));
            DescriptorInspection::Invalid(ProductState::Invalid)
        }
    }
}

fn inspect_prd(
    root: &EffectiveRoot,
    descriptor: &DescriptorInspection,
) -> (PrdSummary, Option<Diagnostic>) {
    if matches!(descriptor, DescriptorInspection::InvalidPrdPath) {
        return (
            PrdSummary::with_state(PrdState::InvalidPath),
            Some(Diagnostic::error(
                "prd.invalid_path",
                "The configured PRD path is not a safe project-relative path.",
            )),
        );
    }
    let DescriptorInspection::Configured { config, .. } = descriptor else {
        let state = if matches!(descriptor, DescriptorInspection::Missing) {
            PrdState::NotConfigured
        } else {
            PrdState::Unavailable
        };
        return (PrdSummary::with_state(state), None);
    };

    let path = root.path().join(config.prd.as_path());
    match descendant_file_modified_at(root.path(), &path) {
        Ok(modified_at) => (
            PrdSummary {
                state: PrdState::Present,
                path: Some(config.prd.to_string()),
                source_modified_at: modified_at,
            },
            None,
        ),
        Err(DescendantReadError::Missing) => (
            PrdSummary {
                state: PrdState::Missing,
                path: Some(config.prd.to_string()),
                source_modified_at: None,
            },
            None,
        ),
        Err(DescendantReadError::EscapesRoot) => (
            PrdSummary {
                state: PrdState::InvalidPath,
                path: Some(config.prd.to_string()),
                source_modified_at: None,
            },
            Some(Diagnostic::error(
                "prd.path_escape",
                "The configured PRD resolves outside the project.",
            )),
        ),
        Err(DescendantReadError::NotFile | DescendantReadError::TooLarge { .. }) => (
            PrdSummary {
                state: PrdState::NotFile,
                path: Some(config.prd.to_string()),
                source_modified_at: None,
            },
            Some(Diagnostic::error(
                "prd.not_file",
                "The configured PRD is not a regular file.",
            )),
        ),
        Err(DescendantReadError::Unreadable) => (
            PrdSummary {
                state: PrdState::Unreadable,
                path: Some(config.prd.to_string()),
                source_modified_at: None,
            },
            Some(Diagnostic::error(
                "prd.unreadable",
                "The configured PRD cannot be inspected.",
            )),
        ),
    }
}

fn inspect_planning(root: &EffectiveRoot, descriptor: &DescriptorInspection) -> PlanningSummary {
    match descriptor {
        DescriptorInspection::Configured { config, .. } => {
            let Some(planning) = &config.planning else {
                return PlanningSummary::with_state(PlanningState::NotConfigured);
            };
            match planning.provider {
                PlanningProviderKind::Openspec => OpenSpecProvider.scan(
                    root,
                    &root.path().join(planning.root.as_path()),
                    PlanningSource::Configured,
                ),
            }
        }
        DescriptorInspection::Missing => match discover_inferred_root(root) {
            Ok(Some(provider_root)) => {
                OpenSpecProvider.scan(root, &provider_root, PlanningSource::Inferred)
            }
            Ok(None) => PlanningSummary::with_state(PlanningState::NotConfigured),
            Err(diagnostic) => {
                let mut summary = PlanningSummary::with_state(PlanningState::Invalid);
                summary.provider = Some(PlanningProviderKind::Openspec);
                summary.source = Some(PlanningSource::Inferred);
                summary.diagnostics.push(diagnostic);
                summary
            }
        },
        DescriptorInspection::InvalidPrdPath | DescriptorInspection::Invalid(_) => {
            PlanningSummary::with_state(PlanningState::NotConfigured)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Workspace;
    use chrono::Utc;
    use std::fs;
    use tempfile::tempdir;

    fn project(name: &str, workspace: &str) -> Project {
        Project {
            name: name.into(),
            workspace: workspace.into(),
            repo_slug: format!("org/{name}"),
            dir: name.into(),
            remote: Some("https://example.invalid/private.git".into()),
            tags: vec!["secret-tag".into()],
            note: Some("secret-note".into()),
            added_at: Utc::now(),
            last_accessed: Utc::now(),
            access_count: 0,
            proj: None,
            repo_spec: None,
            link: None,
        }
    }

    fn config(root: &Path) -> Config {
        Config {
            base_root: root.to_string_lossy().into_owned(),
            ..Config::default()
        }
    }

    fn valid_descriptor(planning: bool) -> String {
        format!(
            r#"
schema_version: 1
name: API
kind: service
summary: API service
status: active
stage: build
prd: docs/PRD.md
{}
"#,
            if planning {
                "planning:\n  provider: openspec"
            } else {
                ""
            }
        )
    }

    #[test]
    fn manifest_scan_is_deterministic_and_keeps_missing_roots() {
        let temp = tempdir().unwrap();
        let mut manifest = Manifest::default();
        manifest.workspaces.push(Workspace::new("work".into()));
        manifest.projects = vec![
            project("zeta", "work"),
            project("trash", ".trash"),
            project("alpha", "work"),
        ];
        fs::create_dir_all(temp.path().join("work/alpha")).unwrap();

        let entries = ProjectScanner::new(ScanOptions::default())
            .scan_manifest(&config(temp.path()), &manifest);
        assert_eq!(
            entries
                .iter()
                .map(|entry| entry.id.as_str())
                .collect::<Vec<_>>(),
            vec!["work/alpha", "work/zeta"]
        );
        assert_eq!(
            entries[1].root_state,
            crate::planning::model::RootState::Missing
        );
    }

    #[test]
    fn duplicate_manifest_identity_is_emitted_once_with_a_diagnostic() {
        let temp = tempdir().unwrap();
        let mut manifest = Manifest::default();
        manifest.workspaces.push(Workspace::new("work".into()));
        manifest.projects = vec![project("api", "work"), project("api", "work")];
        fs::create_dir_all(temp.path().join("work/api")).unwrap();

        let entries = ProjectScanner::new(ScanOptions::default())
            .scan_manifest(&config(temp.path()), &manifest);
        assert_eq!(entries.len(), 1);
        assert!(
            entries[0]
                .diagnostics
                .iter()
                .any(|item| item.code == "manifest.duplicate_project")
        );
    }

    #[test]
    fn invalid_descriptor_never_falls_through_to_inference() {
        let temp = tempdir().unwrap();
        let project = project("api", "work");
        let root = temp.path().join("work/api");
        fs::create_dir_all(root.join(".pm")).unwrap();
        fs::create_dir_all(root.join("openspec/changes")).unwrap();
        fs::write(root.join(".pm/product.yaml"), "schema_version: nope").unwrap();

        let entry = ProjectScanner::new(ScanOptions::default())
            .scan_project(&config(temp.path()), &project);
        assert_eq!(entry.product.state, ProductState::Invalid);
        assert_eq!(entry.planning.state, PlanningState::NotConfigured);
        assert!(entry.planning.provider.is_none());
    }

    #[test]
    fn oversized_descriptor_is_rejected_before_yaml_parsing() {
        let temp = tempdir().unwrap();
        let project = project("api", "work");
        let root = temp.path().join("work/api");
        fs::create_dir_all(root.join(".pm")).unwrap();
        fs::write(
            root.join(".pm/product.yaml"),
            vec![b'a'; PRODUCT_DESCRIPTOR_LIMIT + 1],
        )
        .unwrap();

        let entry = ProjectScanner::new(ScanOptions::default())
            .scan_project(&config(temp.path()), &project);
        assert_eq!(entry.product.state, ProductState::TooLarge);
        assert!(
            entry
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "product.too_large")
        );
    }

    #[test]
    fn unsafe_descriptor_prd_is_reported_as_invalid_path() {
        let temp = tempdir().unwrap();
        let project = project("api", "work");
        let root = temp.path().join("work/api");
        fs::create_dir_all(root.join(".pm")).unwrap();
        fs::write(
            root.join(".pm/product.yaml"),
            valid_descriptor(false).replace("docs/PRD.md", "../private.md"),
        )
        .unwrap();

        let entry = ProjectScanner::new(ScanOptions::default())
            .scan_project(&config(temp.path()), &project);
        assert_eq!(entry.product.state, ProductState::Invalid);
        assert_eq!(entry.prd.state, PrdState::InvalidPath);
        assert!(entry.prd.path.is_none());
        assert!(
            entry
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "prd.invalid_path")
        );
    }

    #[test]
    fn missing_descriptor_allows_recognizable_legacy_inference() {
        let temp = tempdir().unwrap();
        let project = project("api", "work");
        let root = temp.path().join("work/api");
        fs::create_dir_all(root.join("openspec/changes")).unwrap();

        let entry = ProjectScanner::new(ScanOptions::default())
            .scan_project(&config(temp.path()), &project);
        assert_eq!(entry.product.state, ProductState::Missing);
        assert_eq!(entry.planning.source, Some(PlanningSource::Inferred));
        assert_eq!(
            entry.planning.provider,
            Some(PlanningProviderKind::Openspec)
        );
    }

    #[test]
    fn valid_descriptor_without_planning_is_intentionally_not_configured() {
        let temp = tempdir().unwrap();
        let project = project("api", "work");
        let root = temp.path().join("work/api");
        fs::create_dir_all(root.join(".pm")).unwrap();
        fs::create_dir_all(root.join("openspec/changes")).unwrap();
        fs::write(root.join(".pm/product.yaml"), valid_descriptor(false)).unwrap();

        let entry = ProjectScanner::new(ScanOptions::default())
            .scan_project(&config(temp.path()), &project);
        assert_eq!(entry.product.state, ProductState::Configured);
        assert_eq!(entry.planning.state, PlanningState::NotConfigured);
        assert!(entry.planning.provider.is_none());
    }

    #[test]
    fn malformed_technical_config_does_not_suppress_planning() {
        let temp = tempdir().unwrap();
        let project = project("api", "work");
        let root = temp.path().join("work/api");
        fs::create_dir_all(root.join(".pm")).unwrap();
        fs::create_dir_all(root.join("openspec/changes")).unwrap();
        fs::write(root.join(".pm/product.yaml"), valid_descriptor(true)).unwrap();
        fs::write(root.join(".project.yaml"), "language: [").unwrap();

        let entry = ProjectScanner::new(ScanOptions::default())
            .scan_project(&config(temp.path()), &project);
        assert_eq!(
            entry.technical_profile.state,
            TechnicalProfileState::Invalid
        );
        assert_eq!(entry.planning.state, PlanningState::Available);
    }

    #[test]
    fn public_entry_does_not_serialize_manifest_secrets() {
        let temp = tempdir().unwrap();
        let project = project("api", "work");
        fs::create_dir_all(temp.path().join("work/api")).unwrap();

        let entry = ProjectScanner::new(ScanOptions::default())
            .scan_project(&config(temp.path()), &project);
        let json = serde_json::to_string(&entry).unwrap();
        assert!(!json.contains("secret-note"));
        assert!(!json.contains("secret-tag"));
        assert!(!json.contains("private.git"));
        assert!(!json.contains(temp.path().to_string_lossy().as_ref()));
    }
}
