use crate::models::{ProjMeta, RepoSpecMetadata};
use crate::planning::config::SafeRelativePath;
use crate::planning::model::{
    AppliedRepoSpecSummary, Diagnostic, GuideSummary, ServiceTechnicalSummary,
    TechnicalProfileSource, TechnicalProfileState, TechnicalProfileSummary,
};
use crate::planning::root::{
    BoundedDescendantRead, DescendantReadError, EffectiveRoot, read_bounded_descendant,
};
use crate::project::{ProjConfig, ServiceDef};
use std::path::Path;

pub const PROJECT_CONFIG_LIMIT: usize = 256 * 1024;

/// Project `.project.yaml` into the deliberately small public technical model.
///
/// The bounded read is deserialized through the runtime's typed schema, while
/// command and routing fields are consumed without crossing the public boundary.
pub fn inspect_technical_profile(
    root: &EffectiveRoot,
    manifest_cache: Option<&ProjMeta>,
    repo_spec: Option<&RepoSpecMetadata>,
    config_repo_root: Option<&Path>,
) -> (TechnicalProfileSummary, Vec<Diagnostic>) {
    let candidate = root.path().join(".project.yaml");
    match read_bounded_descendant(root.path(), &candidate, PROJECT_CONFIG_LIMIT) {
        Ok(read) => inspect_project_yaml(read, repo_spec, config_repo_root),
        Err(DescendantReadError::Missing) => (
            fallback_profile(manifest_cache, repo_spec, config_repo_root),
            Vec::new(),
        ),
        Err(DescendantReadError::EscapesRoot) => (
            profile_with_metadata(TechnicalProfileState::Invalid, repo_spec),
            vec![Diagnostic::error(
                "technical.path_escape",
                "The technical configuration resolves outside the project root.",
            )],
        ),
        Err(DescendantReadError::NotFile) => (
            profile_with_metadata(TechnicalProfileState::Invalid, repo_spec),
            vec![Diagnostic::error(
                "technical.not_file",
                "The technical configuration is not a regular file.",
            )],
        ),
        Err(DescendantReadError::TooLarge { .. }) => (
            profile_with_metadata(TechnicalProfileState::TooLarge, repo_spec),
            vec![Diagnostic::error(
                "technical.too_large",
                "The technical configuration exceeds the supported size limit.",
            )],
        ),
        Err(DescendantReadError::Unreadable) => (
            profile_with_metadata(TechnicalProfileState::Unavailable, repo_spec),
            vec![Diagnostic::error(
                "technical.unreadable",
                "The technical configuration cannot be inspected.",
            )],
        ),
    }
}

fn inspect_project_yaml(
    read: BoundedDescendantRead,
    repo_spec: Option<&RepoSpecMetadata>,
    config_repo_root: Option<&Path>,
) -> (TechnicalProfileSummary, Vec<Diagnostic>) {
    let source = match std::str::from_utf8(&read.bytes) {
        Ok(source) => source,
        Err(_) => {
            return (
                profile_with_metadata(TechnicalProfileState::Invalid, repo_spec),
                vec![Diagnostic::error(
                    "technical.invalid",
                    "The technical configuration is not valid UTF-8 YAML.",
                )],
            );
        }
    };
    let config: ProjConfig = match serde_yaml::from_str(source) {
        Ok(config) => config,
        Err(_) => {
            return (
                profile_with_metadata(TechnicalProfileState::Invalid, repo_spec),
                vec![Diagnostic::error(
                    "technical.invalid",
                    "The technical configuration is invalid.",
                )],
            );
        }
    };

    let language = config.language.trim();
    let config_version = config.config_version.trim();
    if language.is_empty() || config_version.is_empty() {
        return (
            profile_with_metadata(TechnicalProfileState::Invalid, repo_spec),
            vec![Diagnostic::error(
                "technical.invalid",
                "The technical configuration requires language and config_version.",
            )],
        );
    }

    let mut diagnostics = Vec::new();
    let mut services: Vec<_> = config
        .services
        .into_iter()
        .filter_map(|(id, service)| {
            project_service(
                id,
                service,
                language,
                config.framework.as_deref(),
                &mut diagnostics,
            )
        })
        .collect();
    services.sort_by(|left, right| left.id.cmp(&right.id));
    // These input-only fields are intentionally consumed but never projected.
    let _ = config.includes;

    let guide = guide_summary(config_repo_root, language, config.framework.as_deref());
    let summary = TechnicalProfileSummary {
        state: TechnicalProfileState::Configured,
        source: Some(TechnicalProfileSource::ProjectYaml),
        language: Some(language.to_string()),
        framework: config.framework,
        config_version: Some(config_version.to_string()),
        services,
        guide,
        repo_spec: project_repo_spec(repo_spec),
        source_modified_at: read.modified_at,
    };
    (summary, diagnostics)
}

fn project_service(
    id: String,
    service: ServiceDef,
    project_language: &str,
    project_framework: Option<&str>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<ServiceTechnicalSummary> {
    if id.trim().is_empty() {
        diagnostics.push(Diagnostic::warning(
            "technical.invalid_service_id",
            "A service with an empty identifier was omitted.",
        ));
        return None;
    }

    let directory = service.dir.unwrap_or_else(|| ".".to_string());
    if directory != "." && SafeRelativePath::parse(directory.clone()).is_err() {
        diagnostics.push(Diagnostic::warning(
            "technical.invalid_service_directory",
            "A service with an unsafe directory was omitted.",
        ));
        return None;
    }

    let language = service
        .language
        .as_deref()
        .unwrap_or(project_language)
        .trim();
    if language.is_empty() {
        diagnostics.push(Diagnostic::warning(
            "technical.invalid_service_language",
            "A service with an empty language was omitted.",
        ));
        return None;
    }

    // Parse compatibility fields, but never include them in the public DTO.
    let _ = service.dev_cmd;
    let _ = service.path;

    Some(ServiceTechnicalSummary {
        id,
        directory,
        language: language.to_string(),
        framework: service
            .framework
            .or_else(|| project_framework.map(str::to_string)),
        port_kind: service.port_kind,
        primary: service.primary,
    })
}

fn fallback_profile(
    manifest_cache: Option<&ProjMeta>,
    repo_spec: Option<&RepoSpecMetadata>,
    config_repo_root: Option<&Path>,
) -> TechnicalProfileSummary {
    let Some(cache) = manifest_cache else {
        return profile_with_metadata(TechnicalProfileState::Missing, repo_spec);
    };

    TechnicalProfileSummary {
        state: TechnicalProfileState::ManifestCache,
        source: Some(TechnicalProfileSource::ManifestCache),
        language: Some(cache.language.clone()),
        framework: cache.framework.clone(),
        config_version: Some(cache.config_version.clone()),
        services: Vec::new(),
        guide: guide_summary(
            config_repo_root,
            &cache.language,
            cache.framework.as_deref(),
        ),
        repo_spec: project_repo_spec(repo_spec),
        source_modified_at: None,
    }
}

fn profile_with_metadata(
    state: TechnicalProfileState,
    repo_spec: Option<&RepoSpecMetadata>,
) -> TechnicalProfileSummary {
    let mut profile = TechnicalProfileSummary::with_state(state);
    profile.repo_spec = project_repo_spec(repo_spec);
    profile
}

fn project_repo_spec(repo_spec: Option<&RepoSpecMetadata>) -> Option<AppliedRepoSpecSummary> {
    repo_spec.map(|spec| AppliedRepoSpecSummary {
        id: spec.id.clone(),
        version: spec.version.clone(),
    })
}

fn guide_summary(
    config_repo_root: Option<&Path>,
    language: &str,
    framework: Option<&str>,
) -> Option<GuideSummary> {
    let root = config_repo_root?;
    if !safe_identifier_component(language)
        || framework.is_some_and(|framework| !safe_identifier_component(framework))
    {
        return None;
    }
    let (id, path) = if let Some(framework) = framework {
        (
            format!("{language}/{framework}"),
            root.join(language).join(framework).join("manifest.yaml"),
        )
    } else {
        (
            format!("{language}/common"),
            root.join(language).join("common").join("manifest.yaml"),
        )
    };
    Some(GuideSummary {
        id,
        available: path.is_file(),
    })
}

fn safe_identifier_component(value: &str) -> bool {
    !value.is_empty()
        && !value.contains(['/', '\\'])
        && Path::new(value)
            .components()
            .all(|component| matches!(component, std::path::Component::Normal(_)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Config, Project};
    use crate::planning::root::resolve_effective_root;
    use chrono::Utc;
    use std::fs;
    use tempfile::tempdir;

    fn fixture() -> (tempfile::TempDir, EffectiveRoot) {
        let temp = tempdir().unwrap();
        let project_root = temp.path().join("work").join("api");
        fs::create_dir_all(&project_root).unwrap();
        let config = Config {
            base_root: temp.path().to_string_lossy().into_owned(),
            ..Config::default()
        };
        let project = Project::new("api".into(), "work".into(), "org/api".into(), "api".into());
        let root = resolve_effective_root(&config, &project).root.unwrap();
        (temp, root)
    }

    #[test]
    fn projects_allowlisted_service_fields_and_omits_commands() {
        let (temp, root) = fixture();
        fs::create_dir_all(temp.path().join("configs/rust/axum")).unwrap();
        fs::write(
            temp.path().join("configs/rust/axum/manifest.yaml"),
            "files: []",
        )
        .unwrap();
        fs::write(
            root.path().join(".project.yaml"),
            r#"
language: rust
framework: axum
config_version: local
services:
  web:
    dir: apps/web
    language: ts
    framework: nextjs
    dev_cmd: "print-secret && pnpm dev"
    path: /reserved
    port_kind: frontend
    primary: true
"#,
        )
        .unwrap();

        let (profile, diagnostics) =
            inspect_technical_profile(&root, None, None, Some(&temp.path().join("configs")));
        assert!(diagnostics.is_empty());
        assert_eq!(profile.state, TechnicalProfileState::Configured);
        assert_eq!(profile.services[0].language, "ts");
        assert_eq!(profile.services[0].primary, Some(true));
        assert!(profile.guide.as_ref().unwrap().available);

        let json = serde_json::to_string(&profile).unwrap();
        assert!(!json.contains("print-secret"));
        assert!(!json.contains("dev_cmd"));
        assert!(!json.contains("/reserved"));
    }

    #[test]
    fn absent_file_uses_labeled_manifest_cache() {
        let (_temp, root) = fixture();
        let cache = ProjMeta {
            language: "rust".into(),
            framework: Some("axum".into()),
            config_version: "abc123".into(),
        };

        let (profile, diagnostics) = inspect_technical_profile(&root, Some(&cache), None, None);
        assert!(diagnostics.is_empty());
        assert_eq!(profile.state, TechnicalProfileState::ManifestCache);
        assert_eq!(profile.source, Some(TechnicalProfileSource::ManifestCache));
    }

    #[test]
    fn malformed_file_does_not_fall_back_to_cache() {
        let (_temp, root) = fixture();
        fs::write(root.path().join(".project.yaml"), "language: [").unwrap();
        let cache = ProjMeta {
            language: "rust".into(),
            framework: None,
            config_version: "cached".into(),
        };

        let (profile, diagnostics) = inspect_technical_profile(&root, Some(&cache), None, None);
        assert_eq!(profile.state, TechnicalProfileState::Invalid);
        assert_eq!(diagnostics[0].code, "technical.invalid");
    }

    #[test]
    fn unsafe_service_directory_is_omitted() {
        let (_temp, root) = fixture();
        fs::write(
            root.path().join(".project.yaml"),
            r#"
language: rust
config_version: local
services:
  safe:
    dir: .
  unsafe:
    dir: ../private
"#,
        )
        .unwrap();

        let (profile, diagnostics) = inspect_technical_profile(&root, None, None, None);
        assert_eq!(profile.services.len(), 1);
        assert_eq!(profile.services[0].id, "safe");
        assert_eq!(diagnostics[0].code, "technical.invalid_service_directory");
    }

    #[test]
    fn repo_spec_is_a_record_only() {
        let (_temp, root) = fixture();
        let metadata = RepoSpecMetadata {
            id: "axum".into(),
            version: "1".into(),
            applied_at: Utc::now(),
        };
        let (profile, _) = inspect_technical_profile(&root, None, Some(&metadata), None);
        assert_eq!(profile.repo_spec.unwrap().id, "axum");
    }
}
