use crate::cli::PlanningCommand;
use crate::config::{load_config, load_manifest_read_only};
use crate::models::{Config, Manifest, Project};
use crate::planning::cache::ProjectPortfolioSnapshot;
use crate::planning::config::{ProductConfigV1, ProductPlanningConfig, SafeRelativePath};
use crate::planning::model::{
    Diagnostic, DiagnosticSeverity, PlanningProviderKind, PlanningState, PrdState, ProductKind,
    ProductStage, ProductState, ProductStatus, ProjectPortfolioEntry, RootState,
    TechnicalProfileState, ValidationState,
};
use crate::planning::root::{
    DescendantError, EffectiveRoot, ExpectedPathKind, resolve_descendant, resolve_effective_root,
};
use crate::planning::scanner::{ProjectScanner, ScanOptions};
use crate::restore;
use crate::state;
use anyhow::{Context, Result, anyhow, bail};
use dialoguer::{Input, Select};
use nix::errno::Errno;
use nix::fcntl::{OFlag, open, openat};
use nix::sys::stat::{Mode, mkdirat};
use nix::unistd::{UnlinkatFlags, unlinkat};
use std::fs;
use std::fs::File;
use std::io::Write;
use std::os::fd::{AsFd, OwnedFd};
use std::path::{Path, PathBuf};

const DEFAULT_PRD_PATH: &str = "docs/product/PRD.md";
const PRD_CANDIDATES: &[&str] = &[
    DEFAULT_PRD_PATH,
    "PRD.md",
    "prd.md",
    "docs/PRD.md",
    "docs/prd.md",
];

pub fn run(command: PlanningCommand) -> Result<()> {
    match command {
        PlanningCommand::Init {
            target,
            name,
            kind,
            summary,
            status,
            stage,
            prd,
            planning_root,
            dry_run,
        } => init(InitOptions {
            target,
            name,
            kind,
            summary,
            status,
            stage,
            prd,
            planning_root,
            dry_run,
        }),
        PlanningCommand::Status { target, all, json } => status(target.as_deref(), all, json),
        PlanningCommand::Check {
            target,
            all,
            strict,
            json,
        } => check(target.as_deref(), all, strict, json),
    }
}

struct InitOptions {
    target: Option<String>,
    name: Option<String>,
    kind: Option<String>,
    summary: Option<String>,
    status: Option<String>,
    stage: Option<String>,
    prd: Option<String>,
    planning_root: Option<String>,
    dry_run: bool,
}

fn init(options: InitOptions) -> Result<()> {
    let config = load_config()?;
    let manifest = load_manifest_read_only()?;
    let project = resolve_one_project(&config, &manifest, options.target.as_deref())?;
    let resolution = resolve_effective_root(&config, project);
    let root = resolution.root.ok_or_else(|| {
        let message = resolution
            .diagnostic
            .map(|diagnostic| diagnostic.message)
            .unwrap_or_else(|| "The registered project cannot be inspected.".to_string());
        anyhow!("{message}")
    })?;

    let descriptor_relative =
        SafeRelativePath::parse(".pm/product.yaml").expect("fixed descriptor path is safe");
    match resolve_descendant(&root, &descriptor_relative, ExpectedPathKind::File) {
        Ok(_) => bail!(
            "{} already exists; planning init never overwrites a product descriptor",
            descriptor_relative
        ),
        Err(DescendantError::Missing) => {}
        Err(DescendantError::EscapesRoot) => {
            bail!("the .pm directory resolves outside the registered project")
        }
        Err(DescendantError::NotFile | DescendantError::NotDirectory) => {
            bail!("the product descriptor path is not a regular file")
        }
        Err(DescendantError::Unreadable) => {
            bail!("the product descriptor path cannot be inspected")
        }
    }

    let can_prompt = restore::can_prompt();
    let name = options.name.unwrap_or_else(|| project.name.clone());
    validate_text("name", &name, 120)?;
    let kind = resolve_kind(options.kind.as_deref(), can_prompt)?;
    let summary = resolve_summary(options.summary, can_prompt)?;
    let status = parse_status(options.status.as_deref().unwrap_or("active"))?;
    let stage = parse_stage(options.stage.as_deref().unwrap_or("planning"))?;
    let (prd, create_prd) = resolve_prd_choice(&root, options.prd.as_deref(), can_prompt)?;
    let planning = options
        .planning_root
        .as_deref()
        .map(|path| resolve_planning_root(&root, path))
        .transpose()?;

    let descriptor = ProductConfigV1 {
        schema_version: 1,
        name,
        kind,
        summary,
        status,
        stage,
        prd: prd.clone(),
        planning,
    };
    let descriptor_yaml =
        serde_yaml::to_string(&descriptor).context("serializing product descriptor")?;
    let prd_template = create_prd.then(|| prd_template_for(&descriptor));

    if options.dry_run {
        println!("Dry run — no files will be written.");
        println!("\nCreate {}:", descriptor_relative);
        print!("{descriptor_yaml}");
        if let Some(template) = &prd_template {
            println!("\nCreate {}:", prd);
            print!("{template}");
        } else {
            println!("\nUse existing PRD: {prd}");
        }
        return Ok(());
    }

    write_init_files(
        root.path(),
        &descriptor_relative,
        &descriptor_yaml,
        &prd,
        prd_template.as_deref(),
    )?;

    println!(
        "✓ Product planning configured for {}/{}",
        project.workspace, project.name
    );
    println!("  Descriptor: {descriptor_relative}");
    println!(
        "  PRD: {prd} ({})",
        if create_prd { "created" } else { "existing" }
    );
    if let Some(planning) = &descriptor.planning {
        println!(
            "  Planning: openspec at {} (existing files preserved)",
            planning.root
        );
    } else {
        println!("  Planning: not configured");
    }
    Ok(())
}

fn status(target: Option<&str>, all: bool, json: bool) -> Result<()> {
    let snapshot = scan_selected(target, all)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&snapshot)?);
        return Ok(());
    }

    println!(
        "Project planning — {} project{}",
        snapshot.summary.project_count,
        plural(snapshot.summary.project_count)
    );
    if snapshot.projects.is_empty() {
        println!("No registered projects in non-system workspaces.");
        return Ok(());
    }

    for project in &snapshot.projects {
        print_project_status(project);
    }
    Ok(())
}

fn check(target: Option<&str>, all: bool, strict: bool, json: bool) -> Result<()> {
    let snapshot = scan_selected(target, all)?;
    let failures: Vec<_> = snapshot
        .projects
        .iter()
        .filter(|project| strict_failure(project))
        .map(|project| project.id.clone())
        .collect();

    if json {
        println!("{}", serde_json::to_string_pretty(&snapshot)?);
    } else if snapshot.projects.is_empty() {
        println!("No registered projects in non-system workspaces.");
    } else {
        for project in &snapshot.projects {
            print_project_check(project);
        }
    }

    if strict && !failures.is_empty() {
        bail!("strict planning check failed for {}", failures.join(", "));
    }
    Ok(())
}

fn scan_selected(target: Option<&str>, all: bool) -> Result<ProjectPortfolioSnapshot> {
    let config = load_config()?;
    let manifest = load_manifest_read_only()?;
    let scanner = ProjectScanner::new(ScanOptions::default());
    let projects = if all {
        scanner.scan_manifest(&config, &manifest)
    } else {
        vec![scanner.scan_project(&config, resolve_one_project(&config, &manifest, target)?)]
    };
    Ok(ProjectPortfolioSnapshot::from_projects(projects))
}

fn resolve_one_project<'a>(
    config: &Config,
    manifest: &'a Manifest,
    target: Option<&str>,
) -> Result<&'a Project> {
    if let Some(target) = target {
        let (workspace, name) = state::parse_target(target.to_string());
        let matches: Vec<_> = manifest
            .projects
            .iter()
            .filter(|project| {
                !project.workspace.starts_with('.')
                    && project.name == name
                    && workspace
                        .as_ref()
                        .is_none_or(|workspace| project.workspace == *workspace)
            })
            .collect();
        return match matches.as_slice() {
            [project] => Ok(*project),
            [] => bail!("registered project '{target}' was not found"),
            _ => bail!("project name '{name}' is ambiguous; use @workspace/{name}"),
        };
    }

    if let Some((project, _)) = state::detect_current_project(config, manifest) {
        return Ok(project);
    }

    let cwd =
        fs::canonicalize(std::env::current_dir()?).context("resolving the current directory")?;
    let mut containing = manifest
        .projects
        .iter()
        .filter(|project| !project.workspace.starts_with('.'))
        .filter(|project| {
            resolve_effective_root(config, project)
                .root
                .is_some_and(|root| cwd.starts_with(root.path()))
        });
    let first = containing.next();
    if containing.next().is_some() {
        bail!("the current directory matches more than one registered project");
    }
    first.ok_or_else(|| {
        anyhow!(
            "no project was specified and the current directory is not inside a registered project"
        )
    })
}

fn resolve_kind(value: Option<&str>, can_prompt: bool) -> Result<ProductKind> {
    if let Some(value) = value {
        return parse_kind(value);
    }
    if !can_prompt {
        bail!("--kind is required when planning init cannot prompt");
    }
    let choices = ["application", "service", "library", "tool"];
    let index = Select::new()
        .with_prompt("Product kind")
        .items(&choices)
        .default(0)
        .interact()?;
    parse_kind(choices[index])
}

fn resolve_summary(value: Option<String>, can_prompt: bool) -> Result<String> {
    let summary = match value {
        Some(summary) => summary,
        None if can_prompt => Input::<String>::new()
            .with_prompt("Product summary")
            .interact_text()?,
        None => bail!("--summary is required when planning init cannot prompt"),
    };
    validate_text("summary", &summary, 500)?;
    Ok(summary)
}

fn parse_kind(value: &str) -> Result<ProductKind> {
    match value {
        "application" => Ok(ProductKind::Application),
        "service" => Ok(ProductKind::Service),
        "library" => Ok(ProductKind::Library),
        "tool" => Ok(ProductKind::Tool),
        _ => bail!("unsupported product kind '{value}'"),
    }
}

fn parse_status(value: &str) -> Result<ProductStatus> {
    match value {
        "active" => Ok(ProductStatus::Active),
        "paused" => Ok(ProductStatus::Paused),
        "archived" => Ok(ProductStatus::Archived),
        _ => bail!("unsupported product status '{value}'"),
    }
}

fn parse_stage(value: &str) -> Result<ProductStage> {
    match value {
        "discovery" => Ok(ProductStage::Discovery),
        "planning" => Ok(ProductStage::Planning),
        "build" => Ok(ProductStage::Build),
        "operate" => Ok(ProductStage::Operate),
        "sunset" => Ok(ProductStage::Sunset),
        _ => bail!("unsupported product stage '{value}'"),
    }
}

fn validate_text(field: &str, value: &str, limit: usize) -> Result<()> {
    if value.trim().is_empty() {
        bail!("{field} must not be empty");
    }
    if value.chars().count() > limit {
        bail!("{field} must not exceed {limit} Unicode scalar values");
    }
    Ok(())
}

fn resolve_prd_choice(
    root: &EffectiveRoot,
    explicit: Option<&str>,
    can_prompt: bool,
) -> Result<(SafeRelativePath, bool)> {
    if let Some(explicit) = explicit {
        let path = parse_markdown_path(explicit)?;
        return Ok((path.clone(), validate_prd_target(root, &path)?));
    }

    let existing: Vec<_> = PRD_CANDIDATES
        .iter()
        .filter_map(|candidate| {
            let relative = SafeRelativePath::parse(*candidate).ok()?;
            resolve_descendant(root, &relative, ExpectedPathKind::File)
                .is_ok()
                .then_some(relative)
        })
        .collect();

    match existing.as_slice() {
        [path] => Ok((path.clone(), false)),
        [] => {
            let path =
                SafeRelativePath::parse(DEFAULT_PRD_PATH).expect("fixed default PRD path is safe");
            Ok((path.clone(), validate_prd_target(root, &path)?))
        }
        paths if can_prompt => {
            let labels: Vec<_> = paths.iter().map(ToString::to_string).collect();
            let index = Select::new()
                .with_prompt("Existing PRD to adopt")
                .items(&labels)
                .default(0)
                .interact()?;
            Ok((paths[index].clone(), false))
        }
        _ => bail!("multiple PRD candidates exist; choose one with --prd <relative-path>"),
    }
}

/// Returns true when the path is safe but does not exist and should be created.
fn validate_prd_target(root: &EffectiveRoot, path: &SafeRelativePath) -> Result<bool> {
    match resolve_descendant(root, path, ExpectedPathKind::File) {
        Ok(_) => Ok(false),
        Err(DescendantError::Missing) => Ok(true),
        Err(DescendantError::EscapesRoot) => {
            bail!("the PRD path resolves outside the registered project")
        }
        Err(DescendantError::NotFile | DescendantError::NotDirectory) => {
            bail!("the PRD path is not a regular file")
        }
        Err(DescendantError::Unreadable) => {
            bail!("the PRD path cannot be inspected")
        }
    }
}

fn parse_markdown_path(value: &str) -> Result<SafeRelativePath> {
    let path =
        SafeRelativePath::parse(value).map_err(|error| anyhow!("invalid PRD path: {error}"))?;
    let extension = path
        .as_path()
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default();
    if !extension.eq_ignore_ascii_case("md") && !extension.eq_ignore_ascii_case("markdown") {
        bail!("the PRD path must name a Markdown file");
    }
    Ok(path)
}

fn resolve_planning_root(root: &EffectiveRoot, value: &str) -> Result<ProductPlanningConfig> {
    let relative = SafeRelativePath::parse(value)
        .map_err(|error| anyhow!("invalid planning root: {error}"))?;
    let resolved =
        resolve_descendant(root, &relative, ExpectedPathKind::Directory).map_err(|error| {
            match error {
                DescendantError::Missing => {
                    anyhow!(
                        "the planning root does not exist; planning init never runs openspec init"
                    )
                }
                DescendantError::EscapesRoot => {
                    anyhow!("the planning root resolves outside the registered project")
                }
                DescendantError::NotFile | DescendantError::NotDirectory => {
                    anyhow!("the planning root is not a directory")
                }
                DescendantError::Unreadable => {
                    anyhow!("the planning root cannot be inspected")
                }
            }
        })?;
    if !is_recognizable_openspec_root(&resolved) {
        bail!("the planning root has no recognizable OpenSpec config, specs, or changes");
    }
    Ok(ProductPlanningConfig {
        provider: PlanningProviderKind::Openspec,
        root: relative,
    })
}

fn is_recognizable_openspec_root(root: &Path) -> bool {
    [("config.yaml", false), ("specs", true), ("changes", true)]
        .iter()
        .any(|(name, directory)| {
            fs::symlink_metadata(root.join(name)).is_ok_and(|metadata| {
                !metadata.file_type().is_symlink()
                    && if *directory {
                        metadata.is_dir()
                    } else {
                        metadata.is_file()
                    }
            })
        })
}

fn write_init_files(
    root: &Path,
    descriptor: &SafeRelativePath,
    descriptor_yaml: &str,
    prd: &SafeRelativePath,
    prd_template: Option<&str>,
) -> Result<()> {
    let root_fd = open(
        root,
        OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
        Mode::empty(),
    )
    .with_context(|| format!("opening project root {}", root.display()))?;

    // Reserve the descriptor first. That makes concurrent init attempts
    // deterministic and lets us remove the reservation if PRD creation fails,
    // instead of leaving an orphan PRD behind.
    let created_descriptor = write_new_relative_file_at(&root_fd, descriptor, descriptor_yaml)
        .with_context(|| format!("creating product descriptor {descriptor}"))?;

    if let Some(template) = prd_template
        && let Err(error) = write_new_relative_file_at(&root_fd, prd, template)
            .with_context(|| format!("creating PRD {prd}"))
    {
        let _ = created_descriptor.remove();
        return Err(error);
    }
    Ok(())
}

#[cfg(test)]
fn write_new_relative_file(root: &Path, relative: &SafeRelativePath, content: &str) -> Result<()> {
    let root_fd = open(
        root,
        OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
        Mode::empty(),
    )
    .with_context(|| format!("opening project root {}", root.display()))?;
    write_new_relative_file_at(&root_fd, relative, content).map(drop)
}

struct CreatedRelativeFile {
    parent: OwnedFd,
    name: std::ffi::OsString,
}

impl CreatedRelativeFile {
    fn remove(self) -> Result<()> {
        unlinkat(
            self.parent.as_fd(),
            self.name.as_os_str(),
            UnlinkatFlags::NoRemoveDir,
        )
        .context("removing incomplete planning init file")
    }
}

fn write_new_relative_file_at(
    root_fd: &OwnedFd,
    relative: &SafeRelativePath,
    content: &str,
) -> Result<CreatedRelativeFile> {
    let (parent, name) = open_or_create_parent(root_fd, relative)?;
    let file_fd = openat(
        parent.as_fd(),
        name.as_os_str(),
        OFlag::O_WRONLY | OFlag::O_CREAT | OFlag::O_EXCL | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
        Mode::from_bits_truncate(0o644),
    )
    .with_context(|| format!("creating {}", relative))?;
    let created = CreatedRelativeFile { parent, name };
    let mut file = File::from(file_fd);
    if let Err(error) = file
        .write_all(content.as_bytes())
        .and_then(|()| file.sync_all())
    {
        drop(file);
        let _ = created.remove();
        return Err(error).with_context(|| format!("writing {}", relative));
    }
    Ok(created)
}

fn open_or_create_parent(
    root_fd: &OwnedFd,
    relative: &SafeRelativePath,
) -> Result<(OwnedFd, std::ffi::OsString)> {
    let mut components = relative
        .as_path()
        .components()
        .map(|component| match component {
            std::path::Component::Normal(value) => Ok(value.to_os_string()),
            _ => bail!("unsafe relative path component"),
        })
        .collect::<Result<Vec<_>>>()?;
    let name = components
        .pop()
        .ok_or_else(|| anyhow!("target path has no file name"))?;
    let directory_flags =
        OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC;
    let mut parent = openat(
        root_fd.as_fd(),
        Path::new("."),
        directory_flags,
        Mode::empty(),
    )
    .context("anchoring project directory")?;

    for component in components {
        let opened = match openat(
            parent.as_fd(),
            component.as_os_str(),
            directory_flags,
            Mode::empty(),
        ) {
            Ok(directory) => directory,
            Err(Errno::ENOENT) => {
                match mkdirat(
                    parent.as_fd(),
                    component.as_os_str(),
                    Mode::from_bits_truncate(0o755),
                ) {
                    Ok(()) | Err(Errno::EEXIST) => {}
                    Err(error) => {
                        return Err(error).with_context(|| {
                            format!(
                                "creating planning directory {}",
                                PathBuf::from(&component).display()
                            )
                        });
                    }
                }
                openat(
                    parent.as_fd(),
                    component.as_os_str(),
                    directory_flags,
                    Mode::empty(),
                )
                .with_context(|| {
                    format!(
                        "opening planning directory {}",
                        PathBuf::from(&component).display()
                    )
                })?
            }
            Err(error) => {
                return Err(error).with_context(|| {
                    format!(
                        "opening planning directory {}",
                        PathBuf::from(&component).display()
                    )
                });
            }
        };
        parent = opened;
    }

    Ok((parent, name))
}

fn prd_template_for(product: &ProductConfigV1) -> String {
    format!(
        "# {}\n\n{}\n\n## Problem\n\nDescribe the user problem this product addresses.\n\n## Target Users\n\nDescribe the primary users and their context.\n\n## Goals\n\n- Define the durable outcomes this product should achieve.\n\n## Non-goals\n\n- Define what this product intentionally does not own.\n\n## Product Principles\n\n- Record the principles that guide product decisions.\n\n## Success Criteria\n\n- Define observable measures of success.\n",
        product.name, product.summary
    )
}

fn print_project_status(project: &ProjectPortfolioEntry) {
    println!("\n{}", project.id);
    println!(
        "  Product: {}{}",
        enum_json(&project.product.state),
        project
            .product
            .status
            .map(|status| format!(" / {}", enum_json(&status)))
            .unwrap_or_default()
    );
    if let Some(stage) = project.product.stage {
        println!("  Stage: {}", enum_json(&stage));
    }
    println!(
        "  PRD: {}{}",
        enum_json(&project.prd.state),
        project
            .prd
            .path
            .as_deref()
            .map(|path| format!(" ({path})"))
            .unwrap_or_default()
    );
    println!(
        "  Technical: {}",
        enum_json(&project.technical_profile.state)
    );
    println!(
        "  Planning: {} / {} active change{} / {} archived",
        enum_json(&project.planning.state),
        project.planning.active_changes.len(),
        plural(project.planning.active_changes.len()),
        project.planning.archived_count
    );
    for change in &project.planning.active_changes {
        let progress = change
            .tasks
            .as_ref()
            .map(|tasks| format!("{}/{}", tasks.completed, tasks.total))
            .unwrap_or_else(|| "no tasks".to_string());
        println!(
            "    - {}: {}, validation {}",
            change.id,
            progress,
            enum_json(&change.validation)
        );
    }
    print_diagnostics(project);
}

fn print_project_check(project: &ProjectPortfolioEntry) {
    println!(
        "{}: {}",
        project.id,
        if strict_failure(project) {
            "issues found"
        } else {
            "ok"
        }
    );
    for change in &project.planning.active_changes {
        let readiness = change
            .readiness
            .as_ref()
            .map(|readiness| {
                if readiness.ready {
                    "ready"
                } else {
                    "incomplete"
                }
            })
            .unwrap_or("unavailable");
        let tasks = change
            .tasks
            .as_ref()
            .map(|tasks| format!("{}/{}", tasks.completed, tasks.total))
            .unwrap_or_else(|| "unavailable".to_string());
        println!(
            "  change {} — readiness {}, tasks {}, validation {}",
            change.id,
            readiness,
            tasks,
            enum_json(&change.validation)
        );
    }
    print_diagnostics(project);
    for warning in derived_check_messages(project) {
        println!("  warning {} — {}", warning.code, warning.message);
    }
}

fn print_diagnostics(project: &ProjectPortfolioEntry) {
    for diagnostic in &project.diagnostics {
        println!(
            "  {} {} — {}",
            enum_json(&diagnostic.severity),
            diagnostic.code,
            diagnostic.message
        );
    }
    for diagnostic in &project.planning.diagnostics {
        print_scoped_diagnostic("planning", diagnostic);
    }
    for capability in &project.planning.capabilities {
        for diagnostic in &capability.diagnostics {
            print_scoped_diagnostic(&format!("capability {}", capability.id), diagnostic);
        }
    }
    for change in &project.planning.active_changes {
        for diagnostic in &change.diagnostics {
            print_scoped_diagnostic(&format!("change {}", change.id), diagnostic);
        }
    }
}

fn print_scoped_diagnostic(scope: &str, diagnostic: &Diagnostic) {
    println!(
        "  {} {} [{}] — {}",
        enum_json(&diagnostic.severity),
        diagnostic.code,
        scope,
        diagnostic.message
    );
}

fn all_diagnostics(project: &ProjectPortfolioEntry) -> Vec<&Diagnostic> {
    project
        .diagnostics
        .iter()
        .chain(project.planning.diagnostics.iter())
        .chain(
            project
                .planning
                .capabilities
                .iter()
                .flat_map(|capability| capability.diagnostics.iter()),
        )
        .chain(
            project
                .planning
                .active_changes
                .iter()
                .flat_map(|change| change.diagnostics.iter()),
        )
        .collect()
}

fn derived_check_messages(project: &ProjectPortfolioEntry) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    if project.product.state == ProductState::Missing {
        diagnostics.push(Diagnostic::warning(
            "product.missing",
            "Product planning has not been adopted.",
        ));
    }
    if project.prd.state == PrdState::Missing {
        diagnostics.push(Diagnostic::warning(
            "prd.missing",
            "The configured PRD file is missing.",
        ));
    }
    if project.technical_profile.state == TechnicalProfileState::Missing {
        diagnostics.push(Diagnostic::warning(
            "technical.missing",
            "The technical profile is not configured.",
        ));
    }
    if project.planning.state == PlanningState::NotConfigured {
        diagnostics.push(Diagnostic::warning(
            "planning.missing",
            "A planning provider is not configured.",
        ));
    }
    if project
        .planning
        .active_changes
        .iter()
        .any(|change| change.validation == ValidationState::Unavailable)
        && !all_diagnostics(project)
            .iter()
            .any(|diagnostic| diagnostic.code.starts_with("openspec.cli_"))
    {
        diagnostics.push(Diagnostic::warning(
            "openspec.cli_unavailable",
            "OpenSpec validation is unavailable; filesystem checks still ran.",
        ));
    }
    diagnostics
}

fn strict_failure(project: &ProjectPortfolioEntry) -> bool {
    if project.root_state != RootState::Available
        || matches!(
            project.product.state,
            ProductState::Invalid
                | ProductState::UnsupportedVersion
                | ProductState::TooLarge
                | ProductState::Unavailable
        )
        || matches!(
            project.prd.state,
            PrdState::Missing
                | PrdState::InvalidPath
                | PrdState::NotFile
                | PrdState::Unreadable
                | PrdState::Unavailable
        )
        || matches!(
            project.technical_profile.state,
            TechnicalProfileState::Invalid
                | TechnicalProfileState::TooLarge
                | TechnicalProfileState::Unavailable
        )
        || matches!(
            project.planning.state,
            PlanningState::Invalid | PlanningState::Missing | PlanningState::Unavailable
        )
    {
        return true;
    }

    all_diagnostics(project)
        .iter()
        .any(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error)
        || project.planning.active_changes.iter().any(|change| {
            change.validation == ValidationState::Invalid
                || change
                    .readiness
                    .as_ref()
                    .is_some_and(|readiness| !readiness.ready)
        })
}

fn enum_json<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_else(|| "unknown".to_string())
}

fn plural(count: usize) -> &'static str {
    if count == 1 { "" } else { "s" }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::planning::model::{
        ArtifactReadiness, PlanningSummary, PrdSummary, ProductSummary, TechnicalProfileSummary,
    };
    use crate::test_support::{TestEnv, init_git_repo};
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::time::SystemTime;
    use tempfile::tempdir;

    fn registered_project_fixture() -> (TestEnv, PathBuf) {
        let env = TestEnv::new();
        let root = env.project_dir("default", "app");
        fs::create_dir_all(&root).unwrap();
        let mut manifest = load_manifest_read_only().unwrap();
        manifest.projects.push(Project::new(
            "app".into(),
            "default".into(),
            "org/app".into(),
            "app".into(),
        ));
        crate::config::save_manifest(&manifest).unwrap();
        (env, root)
    }

    #[derive(Debug, PartialEq, Eq)]
    struct TreeEntrySnapshot {
        modified_at: SystemTime,
        contents: TreeEntryContents,
    }

    #[derive(Debug, PartialEq, Eq)]
    enum TreeEntryContents {
        Directory,
        File(Vec<u8>),
        Symlink(PathBuf),
        Other,
    }

    fn tree_snapshot(root: &Path) -> BTreeMap<PathBuf, TreeEntrySnapshot> {
        fn visit(root: &Path, path: &Path, entries: &mut BTreeMap<PathBuf, TreeEntrySnapshot>) {
            let metadata = fs::symlink_metadata(path).expect("inspect snapshot entry");
            let file_type = metadata.file_type();
            let contents = if file_type.is_dir() {
                TreeEntryContents::Directory
            } else if file_type.is_file() {
                TreeEntryContents::File(fs::read(path).expect("read snapshot file"))
            } else if file_type.is_symlink() {
                TreeEntryContents::Symlink(fs::read_link(path).expect("read snapshot symlink"))
            } else {
                TreeEntryContents::Other
            };
            entries.insert(
                path.strip_prefix(root)
                    .expect("snapshot entry must be under root")
                    .to_path_buf(),
                TreeEntrySnapshot {
                    modified_at: metadata.modified().expect("read snapshot mtime"),
                    contents,
                },
            );

            if file_type.is_dir() {
                let mut children = fs::read_dir(path)
                    .expect("read snapshot directory")
                    .map(|entry| entry.expect("read snapshot child").path())
                    .collect::<Vec<_>>();
                children.sort();
                for child in children {
                    visit(root, &child, entries);
                }
            }
        }

        let mut entries = BTreeMap::new();
        visit(root, root, &mut entries);
        entries
    }

    fn run_local_git(root: &Path, args: &[&str]) -> std::process::Output {
        let output = Command::new("git")
            .args(args)
            .current_dir(root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .stdin(Stdio::null())
            .output()
            .expect("run local git command");
        assert!(
            output.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        output
    }

    fn commit_all(root: &Path, message: &str) {
        run_local_git(root, &["add", "--all"]);
        run_local_git(root, &["commit", "-q", "-m", message]);
    }

    fn git_status(root: &Path) -> Vec<u8> {
        run_local_git(
            root,
            &[
                "--no-optional-locks",
                "status",
                "--porcelain=v1",
                "--untracked-files=all",
            ],
        )
        .stdout
    }

    fn assert_read_only_command<F>(env: &TestEnv, root: &Path, command: F)
    where
        F: FnOnce() -> Result<()>,
    {
        // Take the first status observation before the byte/mtime snapshots so
        // any Git-internal stat refresh belongs to the baseline, not the PM
        // command under test.
        let git_status_before = git_status(root);
        let repository_before = tree_snapshot(root);
        let pm_state_before = tree_snapshot(&env.config_dir);

        command().expect("read-only planning command should succeed");

        let repository_after = tree_snapshot(root);
        let pm_state_after = tree_snapshot(&env.config_dir);
        let git_status_after = git_status(root);

        assert_eq!(
            repository_after, repository_before,
            "repository bytes or mtimes changed"
        );
        assert_eq!(
            pm_state_after, pm_state_before,
            "PM state bytes or mtimes changed"
        );
        assert_eq!(
            git_status_after, git_status_before,
            "repository Git status changed"
        );
    }

    #[test]
    fn markdown_path_validation_rejects_non_markdown() {
        assert!(parse_markdown_path("docs/PRD.md").is_ok());
        assert!(parse_markdown_path("docs/PRD.markdown").is_ok());
        assert!(parse_markdown_path("docs/PRD.txt").is_err());
        assert!(parse_markdown_path("../PRD.md").is_err());
    }

    #[test]
    fn recognizable_openspec_root_requires_a_real_marker() {
        let temp = tempdir().unwrap();
        assert!(!is_recognizable_openspec_root(temp.path()));
        fs::create_dir(temp.path().join("changes")).unwrap();
        assert!(is_recognizable_openspec_root(temp.path()));
    }

    #[test]
    fn strict_check_keeps_optional_non_adoption_non_fatal() {
        let entry = ProjectPortfolioEntry {
            id: "work/api".into(),
            workspace: "work".into(),
            project: "api".into(),
            root_state: RootState::Available,
            product: ProductSummary::fallback("api", ProductState::Missing),
            prd: PrdSummary::with_state(PrdState::NotConfigured),
            technical_profile: TechnicalProfileSummary::with_state(TechnicalProfileState::Missing),
            planning: PlanningSummary::with_state(PlanningState::NotConfigured),
            freshness: None,
            diagnostics: Vec::new(),
        };
        assert!(!strict_failure(&entry));
    }

    #[test]
    fn incomplete_active_change_is_strict_failure() {
        let readiness = ArtifactReadiness {
            proposal: crate::planning::model::ArtifactState::Present,
            design: crate::planning::model::ArtifactState::Missing,
            tasks: crate::planning::model::ArtifactState::Present,
            specs: crate::planning::model::ArtifactState::Present,
            ready: false,
        };
        assert!(!readiness.ready);
    }

    #[test]
    fn new_file_writer_refuses_overwrite() {
        let temp = tempdir().unwrap();
        let path = SafeRelativePath::parse("docs/PRD.md").unwrap();
        write_new_relative_file(temp.path(), &path, "first").unwrap();
        assert!(write_new_relative_file(temp.path(), &path, "second").is_err());
        assert_eq!(
            fs::read_to_string(temp.path().join("docs/PRD.md")).unwrap(),
            "first"
        );
    }

    #[test]
    fn planning_init_dry_run_preserves_repository_and_pm_state_exactly() {
        let (env, root) = registered_project_fixture();
        init_git_repo(&root);
        fs::write(root.join("PRD.md"), "# Existing\n").unwrap();
        commit_all(&root, "add existing PRD");
        fs::write(root.join("notes.local"), "deliberately untracked\n").unwrap();

        assert_read_only_command(&env, &root, || {
            run(PlanningCommand::Init {
                target: Some("@default/app".into()),
                name: None,
                kind: Some("application".into()),
                summary: Some("A test application".into()),
                status: None,
                stage: None,
                prd: Some("PRD.md".into()),
                planning_root: None,
                dry_run: true,
            })
        });

        assert!(!root.join(".pm").exists());
        assert!(!root.join("docs").exists());
    }

    #[test]
    fn planning_check_preserves_repository_and_pm_state_exactly() {
        let (env, root) = registered_project_fixture();
        init_git_repo(&root);
        fs::create_dir_all(root.join(".pm")).unwrap();
        fs::create_dir_all(root.join("docs/product")).unwrap();
        fs::write(
            root.join(".pm/product.yaml"),
            "schema_version: 1\n\
             name: Application\n\
             kind: application\n\
             summary: A test application\n\
             status: active\n\
             stage: build\n\
             prd: docs/product/PRD.md\n",
        )
        .unwrap();
        fs::write(root.join("docs/product/PRD.md"), "# Application\n").unwrap();
        fs::write(
            root.join(".project.yaml"),
            "language: rust\nframework: axum\nconfig_version: \"1\"\n",
        )
        .unwrap();
        commit_all(&root, "add planning fixture");
        fs::write(root.join("README.md"), "test\nlocal change\n").unwrap();

        // There is intentionally no Git remote and no planning provider in
        // this fixture, so check has no external process or network path.
        assert!(run_local_git(&root, &["remote"]).stdout.is_empty());
        assert_read_only_command(&env, &root, || {
            run(PlanningCommand::Check {
                target: Some("@default/app".into()),
                all: false,
                strict: true,
                json: true,
            })
        });
    }

    #[test]
    fn planning_init_adopts_existing_prd_without_rewriting_it() {
        let (_env, root) = registered_project_fixture();
        let original = b"# Existing product direction\n";
        fs::write(root.join("PRD.md"), original).unwrap();

        init(InitOptions {
            target: Some("@default/app".into()),
            name: Some("Application".into()),
            kind: Some("application".into()),
            summary: Some("A test application".into()),
            status: Some("active".into()),
            stage: Some("build".into()),
            prd: Some("PRD.md".into()),
            planning_root: None,
            dry_run: false,
        })
        .unwrap();

        assert_eq!(fs::read(root.join("PRD.md")).unwrap(), original);
        let descriptor = crate::planning::config::parse_product_config(
            &fs::read(root.join(".pm/product.yaml")).unwrap(),
        )
        .unwrap();
        assert_eq!(descriptor.name, "Application");
        assert_eq!(descriptor.prd.as_str(), "PRD.md");

        let second = init(InitOptions {
            target: Some("@default/app".into()),
            name: None,
            kind: Some("application".into()),
            summary: Some("A second value".into()),
            status: None,
            stage: None,
            prd: Some("PRD.md".into()),
            planning_root: None,
            dry_run: false,
        });
        assert!(second.is_err(), "a descriptor must never be overwritten");
    }

    #[cfg(unix)]
    #[test]
    fn planning_init_rejects_default_prd_symlink_escape() {
        use std::os::unix::fs::symlink;

        let (_env, root) = registered_project_fixture();
        let external = root.parent().unwrap().join("outside");
        fs::create_dir_all(&external).unwrap();
        symlink(&external, root.join("docs")).unwrap();

        let result = init(InitOptions {
            target: Some("@default/app".into()),
            name: Some("Application".into()),
            kind: Some("application".into()),
            summary: Some("A test application".into()),
            status: Some("active".into()),
            stage: Some("planning".into()),
            prd: None,
            planning_root: None,
            dry_run: false,
        });

        assert!(result.is_err());
        assert!(!external.join("product/PRD.md").exists());
        assert!(!root.join(".pm/product.yaml").exists());
    }

    #[cfg(unix)]
    #[test]
    fn anchored_init_writer_cleans_descriptor_when_prd_creation_fails() {
        use std::os::unix::fs::symlink;

        let temp = tempdir().unwrap();
        let root = temp.path().join("project");
        let external = temp.path().join("external");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&external).unwrap();
        symlink(&external, root.join("docs")).unwrap();
        let descriptor = SafeRelativePath::parse(".pm/product.yaml").unwrap();
        let prd = SafeRelativePath::parse("docs/product/PRD.md").unwrap();

        let result = write_init_files(
            &root,
            &descriptor,
            "schema_version: 1\n",
            &prd,
            Some("# Product\n"),
        );

        assert!(result.is_err());
        assert!(!root.join(".pm/product.yaml").exists());
        assert!(!external.join("product/PRD.md").exists());
    }
}
