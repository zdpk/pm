use crate::models::{Config, Project};
use crate::planning::config::SafeRelativePath;
use crate::planning::model::{Diagnostic, RootState};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

#[cfg(unix)]
use nix::errno::Errno;
#[cfg(unix)]
use nix::fcntl::{OFlag, open, openat};
#[cfg(unix)]
use nix::sys::stat::Mode;
#[cfg(unix)]
use std::os::fd::AsFd;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectiveRootKind {
    Managed,
    Linked,
}

/// An internal filesystem capability. Its path is deliberately not serializable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectiveRoot {
    path: PathBuf,
    pub kind: EffectiveRootKind,
}

impl EffectiveRoot {
    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[derive(Debug, Clone)]
pub struct RootResolution {
    pub state: RootState,
    pub root: Option<EffectiveRoot>,
    pub diagnostic: Option<Diagnostic>,
}

impl RootResolution {
    fn available(path: PathBuf, kind: EffectiveRootKind) -> Self {
        Self {
            state: RootState::Available,
            root: Some(EffectiveRoot { path, kind }),
            diagnostic: None,
        }
    }

    fn unavailable(state: RootState, diagnostic: Diagnostic) -> Self {
        Self {
            state,
            root: None,
            diagnostic: Some(diagnostic),
        }
    }
}

/// Resolve a manifest project to the only directory the planning scanner may
/// inspect. Normal projects reject convention-path symlinks. Linked projects
/// require the link node and its canonical target to match manifest authority.
pub fn resolve_effective_root(config: &Config, project: &Project) -> RootResolution {
    if !is_safe_manifest_component(&project.workspace) || !is_safe_manifest_component(&project.dir)
    {
        return RootResolution::unavailable(
            RootState::Unreadable,
            Diagnostic::error(
                "project.invalid_identity",
                "The manifest project has an unsafe workspace or directory component.",
            ),
        );
    }

    let base_root = PathBuf::from(shellexpand::tilde(&config.base_root).into_owned());
    let convention = base_root.join(&project.workspace).join(&project.dir);
    let metadata = match fs::symlink_metadata(&convention) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if project.link.is_some() {
                return RootResolution::unavailable(
                    RootState::InvalidLink,
                    Diagnostic::error(
                        "link.broken",
                        "The registered project link or its target is missing.",
                    ),
                );
            }
            return RootResolution::unavailable(
                RootState::Missing,
                Diagnostic::warning(
                    "project.missing",
                    "The managed project directory is missing.",
                ),
            );
        }
        Err(_) => {
            return RootResolution::unavailable(
                RootState::Unreadable,
                Diagnostic::error(
                    "project.unreadable",
                    "The managed project directory cannot be inspected.",
                ),
            );
        }
    };

    match project.link.as_deref() {
        None => resolve_managed(convention, metadata),
        Some(recorded_target) => resolve_linked(convention, metadata, recorded_target),
    }
}

fn resolve_managed(convention: PathBuf, metadata: fs::Metadata) -> RootResolution {
    if metadata.file_type().is_symlink() {
        return RootResolution::unavailable(
            RootState::InvalidLink,
            Diagnostic::error(
                "link.unexpected",
                "A managed project path is an unexpected symbolic link.",
            ),
        );
    }
    if !metadata.is_dir() {
        return RootResolution::unavailable(
            RootState::Unreadable,
            Diagnostic::error(
                "project.not_directory",
                "The managed project path is not a directory.",
            ),
        );
    }
    match fs::canonicalize(&convention) {
        Ok(root) if root.is_dir() => RootResolution::available(root, EffectiveRootKind::Managed),
        Ok(_) => RootResolution::unavailable(
            RootState::Unreadable,
            Diagnostic::error(
                "project.not_directory",
                "The managed project path is not a directory.",
            ),
        ),
        Err(_) => RootResolution::unavailable(
            RootState::Unreadable,
            Diagnostic::error(
                "project.unreadable",
                "The managed project directory cannot be resolved.",
            ),
        ),
    }
}

fn resolve_linked(
    convention: PathBuf,
    metadata: fs::Metadata,
    recorded_target: &str,
) -> RootResolution {
    if !metadata.file_type().is_symlink() {
        return RootResolution::unavailable(
            RootState::InvalidLink,
            Diagnostic::error(
                "link.replaced",
                "The registered project link has been replaced by another filesystem entry.",
            ),
        );
    }

    let recorded = PathBuf::from(recorded_target);
    if !recorded.is_absolute() {
        return RootResolution::unavailable(
            RootState::InvalidLink,
            Diagnostic::error(
                "link.invalid_target",
                "The registered project link target is not canonical.",
            ),
        );
    }

    let actual = match fs::canonicalize(&convention) {
        Ok(actual) => actual,
        Err(_) => {
            return RootResolution::unavailable(
                RootState::InvalidLink,
                Diagnostic::error(
                    "link.broken",
                    "The registered project link or its target is missing.",
                ),
            );
        }
    };
    let recorded_canonical = match fs::canonicalize(&recorded) {
        Ok(target) if target.is_dir() => target,
        _ => {
            return RootResolution::unavailable(
                RootState::InvalidLink,
                Diagnostic::error(
                    "link.broken",
                    "The registered project link or its target is missing.",
                ),
            );
        }
    };

    if recorded_canonical != recorded || actual != recorded {
        return RootResolution::unavailable(
            RootState::InvalidLink,
            Diagnostic::error(
                "link.drift",
                "The registered project link resolves to a different target.",
            ),
        );
    }

    RootResolution::available(actual, EffectiveRootKind::Linked)
}

fn is_safe_manifest_component(value: &str) -> bool {
    !value.is_empty()
        && Path::new(value)
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
        && !value.contains('/')
        && !value.contains('\\')
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpectedPathKind {
    File,
    Directory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DescendantError {
    Missing,
    EscapesRoot,
    NotFile,
    NotDirectory,
    Unreadable,
}

#[derive(Debug)]
pub(crate) struct BoundedDescendantRead {
    pub bytes: Vec<u8>,
    pub modified_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DescendantReadError {
    Missing,
    EscapesRoot,
    NotFile,
    TooLarge { limit: usize },
    Unreadable,
}

/// Resolve a configured path and recheck containment after following any
/// descendant symlinks. Missing paths are distinct from unsafe paths.
pub fn resolve_descendant(
    root: &EffectiveRoot,
    relative: &SafeRelativePath,
    expected: ExpectedPathKind,
) -> Result<PathBuf, DescendantError> {
    resolve_existing_path(root.path(), &root.path().join(relative.as_path()), expected)
}

/// Resolve a known scanner path against an effective root.
///
/// Callers construct `candidate` only from fixed names or direct directory
/// entries. User-configured paths must first pass `SafeRelativePath`.
pub(crate) fn resolve_existing_path(
    root: &Path,
    candidate: &Path,
    expected: ExpectedPathKind,
) -> Result<PathBuf, DescendantError> {
    let canonical_root = fs::canonicalize(root).map_err(|_| DescendantError::Unreadable)?;
    if !candidate.starts_with(root) {
        return Err(DescendantError::EscapesRoot);
    }

    let canonical = match fs::canonicalize(candidate) {
        Ok(canonical) => canonical,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            check_nearest_existing_ancestor(&canonical_root, candidate)?;
            return Err(DescendantError::Missing);
        }
        Err(_) => return Err(DescendantError::Unreadable),
    };

    if !canonical.starts_with(&canonical_root) {
        return Err(DescendantError::EscapesRoot);
    }
    match expected {
        ExpectedPathKind::File if !canonical.is_file() => Err(DescendantError::NotFile),
        ExpectedPathKind::Directory if !canonical.is_dir() => Err(DescendantError::NotDirectory),
        _ => Ok(canonical),
    }
}

/// Read a known descendant through a root-anchored file descriptor.
///
/// Resolution first permits safe in-root symlinks. On Unix, the resulting
/// canonical path is then reopened component-by-component with `O_NOFOLLOW`
/// beneath an already-open root directory. This closes the check/open escape
/// window without changing the accepted path model.
pub(crate) fn read_bounded_descendant(
    root: &Path,
    candidate: &Path,
    limit: usize,
) -> Result<BoundedDescendantRead, DescendantReadError> {
    let resolved = resolve_existing_path(root, candidate, ExpectedPathKind::File)
        .map_err(map_descendant_read_error)?;
    let file = open_resolved_descendant(root, &resolved)?;
    let metadata = file
        .metadata()
        .map_err(|_| DescendantReadError::Unreadable)?;
    if !metadata.is_file() {
        return Err(DescendantReadError::NotFile);
    }

    let mut bytes = Vec::with_capacity(limit.min(8192));
    file.take(limit.saturating_add(1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| DescendantReadError::Unreadable)?;
    if bytes.len() > limit {
        return Err(DescendantReadError::TooLarge { limit });
    }

    Ok(BoundedDescendantRead {
        bytes,
        modified_at: metadata
            .modified()
            .ok()
            .map(chrono::DateTime::<chrono::Utc>::from),
    })
}

pub(crate) fn descendant_file_modified_at(
    root: &Path,
    candidate: &Path,
) -> Result<Option<chrono::DateTime<chrono::Utc>>, DescendantReadError> {
    let resolved = resolve_existing_path(root, candidate, ExpectedPathKind::File)
        .map_err(map_descendant_read_error)?;
    let file = open_resolved_descendant(root, &resolved)?;
    let metadata = file
        .metadata()
        .map_err(|_| DescendantReadError::Unreadable)?;
    if !metadata.is_file() {
        return Err(DescendantReadError::NotFile);
    }
    Ok(metadata
        .modified()
        .ok()
        .map(chrono::DateTime::<chrono::Utc>::from))
}

fn map_descendant_read_error(error: DescendantError) -> DescendantReadError {
    match error {
        DescendantError::Missing => DescendantReadError::Missing,
        DescendantError::EscapesRoot => DescendantReadError::EscapesRoot,
        DescendantError::NotFile | DescendantError::NotDirectory => DescendantReadError::NotFile,
        DescendantError::Unreadable => DescendantReadError::Unreadable,
    }
}

#[cfg(unix)]
fn open_resolved_descendant(root: &Path, resolved: &Path) -> Result<File, DescendantReadError> {
    let canonical_root = fs::canonicalize(root).map_err(|_| DescendantReadError::Unreadable)?;
    let relative = resolved
        .strip_prefix(&canonical_root)
        .map_err(|_| DescendantReadError::EscapesRoot)?;
    let components = relative
        .components()
        .map(|component| match component {
            Component::Normal(value) => Ok(value.to_os_string()),
            _ => Err(DescendantReadError::EscapesRoot),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let (name, directories) = components
        .split_last()
        .ok_or(DescendantReadError::NotFile)?;

    let mut parent = open(
        &canonical_root,
        OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
        Mode::empty(),
    )
    .map_err(map_open_error)?;
    let directory_flags =
        OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC;

    for component in directories {
        parent = openat(
            parent.as_fd(),
            component.as_os_str(),
            directory_flags,
            Mode::empty(),
        )
        .map_err(map_open_error)?;
    }

    let file = openat(
        parent.as_fd(),
        name.as_os_str(),
        OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
        Mode::empty(),
    )
    .map_err(map_open_error)?;
    Ok(File::from(file))
}

#[cfg(unix)]
fn map_open_error(error: Errno) -> DescendantReadError {
    match error {
        Errno::ENOENT => DescendantReadError::Missing,
        Errno::ELOOP => DescendantReadError::EscapesRoot,
        Errno::EISDIR | Errno::ENOTDIR => DescendantReadError::NotFile,
        _ => DescendantReadError::Unreadable,
    }
}

#[cfg(not(unix))]
fn open_resolved_descendant(root: &Path, resolved: &Path) -> Result<File, DescendantReadError> {
    let file = File::open(resolved).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            DescendantReadError::Missing
        } else {
            DescendantReadError::Unreadable
        }
    })?;
    let rechecked = resolve_existing_path(root, resolved, ExpectedPathKind::File)
        .map_err(map_descendant_read_error)?;
    if rechecked != resolved {
        return Err(DescendantReadError::EscapesRoot);
    }
    Ok(file)
}

fn check_nearest_existing_ancestor(
    canonical_root: &Path,
    candidate: &Path,
) -> Result<(), DescendantError> {
    let mut cursor = candidate.parent();
    while let Some(path) = cursor {
        match fs::canonicalize(path) {
            Ok(existing) => {
                return if existing.starts_with(canonical_root) {
                    Ok(())
                } else {
                    Err(DescendantError::EscapesRoot)
                };
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                cursor = path.parent();
            }
            Err(_) => return Err(DescendantError::Unreadable),
        }
    }
    Err(DescendantError::Unreadable)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Project;
    use chrono::Utc;
    use tempfile::tempdir;

    fn config(base: &Path) -> Config {
        Config {
            base_root: base.to_string_lossy().into_owned(),
            ..Config::default()
        }
    }

    fn project(name: &str) -> Project {
        Project {
            name: name.into(),
            workspace: "work".into(),
            repo_slug: name.into(),
            dir: name.into(),
            remote: None,
            tags: Vec::new(),
            note: None,
            added_at: Utc::now(),
            last_accessed: Utc::now(),
            access_count: 0,
            proj: None,
            repo_spec: None,
            link: None,
        }
    }

    #[test]
    fn managed_directory_resolves_and_missing_project_remains_distinct() {
        let temp = tempdir().unwrap();
        let root = temp.path().join("work").join("api");
        fs::create_dir_all(&root).unwrap();
        let resolution = resolve_effective_root(&config(temp.path()), &project("api"));
        assert_eq!(resolution.state, RootState::Available);
        assert_eq!(
            resolution.root.unwrap().path(),
            fs::canonicalize(root).unwrap()
        );

        let missing = resolve_effective_root(&config(temp.path()), &project("missing"));
        assert_eq!(missing.state, RootState::Missing);
        assert_eq!(missing.diagnostic.unwrap().code, "project.missing");
    }

    #[cfg(unix)]
    #[test]
    fn managed_project_rejects_unexpected_symlink() {
        use std::os::unix::fs::symlink;
        let temp = tempdir().unwrap();
        let external = temp.path().join("external");
        let convention = temp.path().join("work").join("api");
        fs::create_dir_all(&external).unwrap();
        fs::create_dir_all(convention.parent().unwrap()).unwrap();
        symlink(&external, &convention).unwrap();

        let resolution = resolve_effective_root(&config(temp.path()), &project("api"));
        assert_eq!(resolution.state, RootState::InvalidLink);
        assert_eq!(resolution.diagnostic.unwrap().code, "link.unexpected");
    }

    #[cfg(unix)]
    #[test]
    fn linked_project_requires_exact_recorded_canonical_target() {
        use std::os::unix::fs::symlink;
        let temp = tempdir().unwrap();
        let target = temp.path().join("external");
        let other = temp.path().join("other");
        let convention = temp.path().join("work").join("api");
        fs::create_dir_all(&target).unwrap();
        fs::create_dir_all(&other).unwrap();
        fs::create_dir_all(convention.parent().unwrap()).unwrap();
        symlink(&target, &convention).unwrap();

        let mut linked = project("api");
        linked.link = Some(
            fs::canonicalize(&target)
                .unwrap()
                .to_string_lossy()
                .into_owned(),
        );
        let healthy = resolve_effective_root(&config(temp.path()), &linked);
        assert_eq!(healthy.state, RootState::Available);
        assert_eq!(healthy.root.unwrap().kind, EffectiveRootKind::Linked);

        linked.link = Some(
            fs::canonicalize(&other)
                .unwrap()
                .to_string_lossy()
                .into_owned(),
        );
        let drifted = resolve_effective_root(&config(temp.path()), &linked);
        assert_eq!(drifted.state, RootState::InvalidLink);
        assert_eq!(drifted.diagnostic.unwrap().code, "link.drift");
    }

    #[cfg(unix)]
    #[test]
    fn linked_project_rejects_broken_and_replaced_links() {
        use std::os::unix::fs::symlink;
        let temp = tempdir().unwrap();
        let convention = temp.path().join("work").join("api");
        fs::create_dir_all(convention.parent().unwrap()).unwrap();
        symlink(temp.path().join("missing-target"), &convention).unwrap();

        let mut linked = project("api");
        linked.link = Some(
            temp.path()
                .join("missing-target")
                .to_string_lossy()
                .into_owned(),
        );
        let broken = resolve_effective_root(&config(temp.path()), &linked);
        assert_eq!(broken.state, RootState::InvalidLink);
        assert_eq!(broken.diagnostic.unwrap().code, "link.broken");

        fs::remove_file(&convention).unwrap();
        fs::create_dir(&convention).unwrap();
        let replaced = resolve_effective_root(&config(temp.path()), &linked);
        assert_eq!(replaced.state, RootState::InvalidLink);
        assert_eq!(replaced.diagnostic.unwrap().code, "link.replaced");
    }

    #[cfg(unix)]
    #[test]
    fn descendant_symlink_escape_is_rejected_even_when_leaf_is_missing() {
        use std::os::unix::fs::symlink;
        let temp = tempdir().unwrap();
        let managed = temp.path().join("work").join("api");
        let external = temp.path().join("private");
        fs::create_dir_all(&managed).unwrap();
        fs::create_dir_all(&external).unwrap();
        symlink(&external, managed.join("docs")).unwrap();
        let resolution = resolve_effective_root(&config(temp.path()), &project("api"));
        let root = resolution.root.unwrap();

        let existing = SafeRelativePath::parse("docs/secret.md").unwrap();
        assert_eq!(
            resolve_descendant(&root, &existing, ExpectedPathKind::File),
            Err(DescendantError::EscapesRoot)
        );
    }

    #[test]
    fn safe_descendant_checks_expected_file_kind() {
        let temp = tempdir().unwrap();
        let managed = temp.path().join("work").join("api");
        fs::create_dir_all(managed.join("docs")).unwrap();
        fs::write(managed.join("docs/PRD.md"), "# PRD").unwrap();
        let root = resolve_effective_root(&config(temp.path()), &project("api"))
            .root
            .unwrap();

        let prd = SafeRelativePath::parse("docs/PRD.md").unwrap();
        assert!(resolve_descendant(&root, &prd, ExpectedPathKind::File).is_ok());
        assert_eq!(
            resolve_descendant(&root, &prd, ExpectedPathKind::Directory),
            Err(DescendantError::NotDirectory)
        );
    }

    #[test]
    fn bounded_descendant_read_returns_opened_file_metadata_and_enforces_limit() {
        let temp = tempdir().unwrap();
        let managed = temp.path().join("work").join("api");
        fs::create_dir_all(managed.join("docs")).unwrap();
        let path = managed.join("docs/PRD.md");
        fs::write(&path, "# PRD").unwrap();
        let root = resolve_effective_root(&config(temp.path()), &project("api"))
            .root
            .unwrap();

        let candidate = root.path().join("docs/PRD.md");
        let read = read_bounded_descendant(root.path(), &candidate, 32).unwrap();
        assert_eq!(read.bytes, b"# PRD");
        assert!(read.modified_at.is_some());
        assert_eq!(
            read_bounded_descendant(root.path(), &candidate, 4).unwrap_err(),
            DescendantReadError::TooLarge { limit: 4 }
        );
    }

    #[cfg(unix)]
    #[test]
    fn bounded_descendant_read_allows_safe_symlinks_and_rejects_escapes() {
        use std::os::unix::fs::symlink;

        let temp = tempdir().unwrap();
        let managed = temp.path().join("work").join("api");
        let outside = temp.path().join("outside");
        fs::create_dir_all(managed.join("actual")).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(managed.join("actual/spec.md"), "safe").unwrap();
        fs::write(outside.join("secret.md"), "secret").unwrap();
        symlink(managed.join("actual"), managed.join("safe-link")).unwrap();
        symlink(&outside, managed.join("escape-link")).unwrap();
        let root = resolve_effective_root(&config(temp.path()), &project("api"))
            .root
            .unwrap();

        let safe = read_bounded_descendant(root.path(), &root.path().join("safe-link/spec.md"), 32)
            .unwrap();
        assert_eq!(safe.bytes, b"safe");
        assert_eq!(
            read_bounded_descendant(root.path(), &root.path().join("escape-link/secret.md"), 32)
                .unwrap_err(),
            DescendantReadError::EscapesRoot
        );
    }
}
