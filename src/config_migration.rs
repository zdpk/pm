//! One-time relocation of the configuration directory to its XDG location.
//!
//! PM used to take whatever `dirs::config_dir()` returned, which on macOS is
//! `~/Library/Application Support/pm`. Every spec and document in this
//! repository names `~/.config/pm`, so on macOS the normative text was simply
//! false and documented procedures — installing a command plugin, for one —
//! pointed at a directory PM never read.
//!
//! Moving the path without moving the files would be worse than the drift it
//! fixes: `manifest.json` is the authority for which projects PM manages, so a
//! fresh empty directory reads as "PM manages nothing". This module therefore
//! relocates the directory itself, exactly once, and repairs the absolute paths
//! recorded inside it.
//!
//! It is deliberately silent in every case except an actual move.

use crate::config::{config_dir, legacy_config_dir};
use crate::services;
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Left behind so the question "where did my PM config go" has an answer at
/// the place someone would look for it, long after the message scrolled away.
const BREADCRUMB: &str = "moved-to-xdg.txt";

/// How long to wait for the daemon to release the directory it is reading.
const DAEMON_SHUTDOWN_WAIT: Duration = Duration::from_millis(2000);

pub struct Migration {
    pub from: PathBuf,
    pub to: PathBuf,
    pub stopped_daemon: Option<u32>,
    pub repaired_log_paths: usize,
}

/// Relocates the legacy configuration directory when, and only when, there is
/// exactly one unambiguous thing to do: the new location does not exist and the
/// legacy one does. Anything else — both present, neither present, or an
/// explicit `PM_CONFIG_DIR` — is left alone, because guessing which copy is
/// authoritative is not a decision this code should make silently.
pub fn migrate_legacy_config_dir() -> Result<Option<Migration>> {
    // An explicit override is the user telling PM where its state lives. It
    // would be surprising for PM to then move something else on top of it.
    if std::env::var_os("PM_CONFIG_DIR").is_some() {
        return Ok(None);
    }

    let Some(legacy) = legacy_config_dir() else {
        return Ok(None);
    };
    migrate_between(&legacy, &config_dir())
}

/// The move itself, with both endpoints given rather than resolved from the
/// environment. On Linux the two arguments are already the same path, so a test
/// that drove this through the environment could only ever observe the no-op
/// there; passing them in is what lets one test cover both platforms.
fn migrate_between(legacy: &Path, target: &Path) -> Result<Option<Migration>> {
    if legacy == target || target.exists() || !legacy.is_dir() {
        return Ok(None);
    }

    // The daemon holds the legacy directory open and resolves its own paths
    // from it. Renaming underneath a running daemon leaves it writing routes
    // nobody reads and a PID file nobody can find.
    let stopped_daemon = stop_daemon(&legacy.join("daemon.pid"))?;

    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    }
    if let Err(error) = fs::rename(legacy, target) {
        bail!(
            "could not move the PM configuration directory\n  from: {}\n    to: {}\n  cause: {error}\n\
             \nMove it by hand and re-run:\n  mv {:?} {:?}",
            legacy.display(),
            target.display(),
            legacy,
            target,
        );
    }

    // The daemon removes its own PID file on shutdown, resolving the path from
    // the location it was started with. If it lost that race with the rename,
    // the stale file travels along and would make the next run believe a dead
    // daemon is alive.
    let _ = fs::remove_file(target.join("daemon.pid"));

    let repaired_log_paths = repair_log_paths(legacy, target)?;
    repair_cache_dir(legacy, target)?;
    leave_breadcrumb(legacy, target);

    Ok(Some(Migration {
        from: legacy.to_path_buf(),
        to: target.to_path_buf(),
        stopped_daemon,
        repaired_log_paths,
    }))
}

/// Prints what moved. Migration is rare and irreversible-looking, so it says so
/// plainly rather than succeeding in silence.
pub fn report(migration: &Migration) {
    use colored::Colorize;

    eprintln!(
        "{} moved the PM configuration directory to its XDG location",
        "✓".green()
    );
    eprintln!(
        "    from  {}",
        migration.from.display().to_string().dimmed()
    );
    eprintln!("    to    {}", migration.to.display());
    if migration.repaired_log_paths > 0 {
        eprintln!(
            "    {} service log path(s) rewritten",
            migration.repaired_log_paths
        );
    }
    if let Some(pid) = migration.stopped_daemon {
        eprintln!(
            "    stopped the daemon (pid {pid}); it restarts on the next {}",
            "pm run".dimmed()
        );
    }
}

/// `services.json` records each service's log file as an absolute path, so a
/// running service would otherwise keep a handle on the moved directory while
/// `pm logs` looked for a file that is no longer there.
fn repair_log_paths(legacy: &Path, target: &Path) -> Result<usize> {
    let mut data = services::load().context("reading the service registry after the move")?;
    let mut repaired = 0;

    for project in data.projects.values_mut() {
        for state in project.values_mut() {
            if let Some(moved) = rebase(&state.log_path, legacy, target) {
                state.log_path = moved;
                repaired += 1;
            }
        }
    }

    if repaired > 0 {
        services::save(&data).context("writing the service registry after the move")?;
    }
    Ok(repaired)
}

/// `config_repo.cache_dir` is user-editable and defaults to a path inside the
/// configuration directory, so it can point at the old location too.
fn repair_cache_dir(legacy: &Path, target: &Path) -> Result<()> {
    let mut config = match crate::config::load_config() {
        Ok(config) => config,
        // A config that cannot be read is a separate problem, and failing the
        // migration over it would strand the directory half-moved.
        Err(_) => return Ok(()),
    };
    let Some(settings) = config.config_repo.as_mut() else {
        return Ok(());
    };
    let expanded = crate::path::expand_path(&settings.cache_dir);
    let Some(moved) = rebase(&expanded, legacy, target) else {
        return Ok(());
    };
    settings.cache_dir = moved.to_string_lossy().into_owned();
    crate::config::save_config(&config)
}

/// Repoints a path that lived inside `legacy` at the same place under
/// `target`. Returns `None` for anything outside the moved directory, which
/// must be left exactly as the user wrote it.
fn rebase(path: &Path, legacy: &Path, target: &Path) -> Option<PathBuf> {
    path.strip_prefix(legacy).ok().map(|rest| target.join(rest))
}

/// Sends the running daemon a graceful shutdown and waits for it to go. Any
/// failure to read or parse the PID file means there is nothing to stop.
fn stop_daemon(pid_path: &Path) -> Result<Option<u32>> {
    let Some(pid) = fs::read_to_string(pid_path)
        .ok()
        .and_then(|content| content.trim().parse::<u32>().ok())
        .filter(|pid| services::pid_alive(*pid))
    else {
        return Ok(None);
    };

    terminate(pid);
    let started_at = Instant::now();
    while started_at.elapsed() < DAEMON_SHUTDOWN_WAIT {
        if !services::pid_alive(pid) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(Some(pid))
}

fn terminate(pid: u32) {
    use nix::sys::signal::{Signal, kill};
    use nix::unistd::Pid;

    let _ = kill(Pid::from_raw(pid as i32), Signal::SIGTERM);
}

fn leave_breadcrumb(legacy: &Path, target: &Path) {
    if fs::create_dir_all(legacy).is_err() {
        return;
    }
    let note = format!(
        "PM moved its configuration directory to:\n\n    {}\n\n\
         PM is a developer CLI and now stores its configuration where the rest of\n\
         them do, honouring XDG_CONFIG_HOME. Nothing here is read any more; this\n\
         directory can be deleted.\n",
        target.display()
    );
    let _ = fs::write(legacy.join(BREADCRUMB), note);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::MutexGuard;
    use tempfile::TempDir;

    /// A legacy directory populated the way a real one is, with the config
    /// directory pointed at the not-yet-existing target so the repair steps —
    /// which resolve their own paths — read the moved files.
    ///
    /// `PM_CONFIG_DIR` is safe to set here because the guard that consults it
    /// lives in the public entry point, not in [`migrate_between`].
    struct Fixture {
        _tempdir: TempDir,
        _guard: MutexGuard<'static, ()>,
        legacy: PathBuf,
        target: PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            let guard = crate::test_support::lock_env();
            let tempdir = tempfile::tempdir().expect("create tempdir");
            let legacy = tempdir.path().join("legacy/pm");
            let target = tempdir.path().join("xdg/pm");
            fs::create_dir_all(legacy.join("logs")).expect("create legacy dir");

            fs::write(
                legacy.join("config.json"),
                serde_json::json!({
                    "base_root": "~/ws",
                    "config_repo": {
                        "url": "git@example.com:x/cfg.git",
                        "cache_dir": legacy.join("config-repo"),
                    },
                })
                .to_string(),
            )
            .expect("write config.json");
            fs::write(
                legacy.join("services.json"),
                serde_json::json!({
                    "projects": {
                        "personal/blog": {
                            "front": {
                                "pid": 424_242,
                                "port": 17_790,
                                "started_at": "2026-08-07T00:00:00Z",
                                "log_path": legacy.join("logs/personal_blog_front.log"),
                                "dev_cmd": "pnpm dev",
                            },
                            "back": {
                                "pid": 424_243,
                                "port": 29_202,
                                "started_at": "2026-08-07T00:00:00Z",
                                "log_path": "/var/log/pm/back.log",
                                "dev_cmd": "cargo run",
                            },
                        }
                    }
                })
                .to_string(),
            )
            .expect("write services.json");
            // A PID that cannot be alive, so the daemon stop is a no-op.
            fs::write(legacy.join("daemon.pid"), "4294967294").expect("write daemon.pid");

            // SAFETY: lock_env serializes every test that touches the env.
            unsafe {
                std::env::set_var("PM_CONFIG_DIR", &target);
            }

            Self {
                _tempdir: tempdir,
                _guard: guard,
                legacy,
                target,
            }
        }

        fn migrate(&self) -> Result<Option<Migration>> {
            migrate_between(&self.legacy, &self.target)
        }

        fn services(&self) -> serde_json::Value {
            let raw = fs::read_to_string(self.target.join("services.json"))
                .expect("read migrated services.json");
            serde_json::from_str(&raw).expect("parse migrated services.json")
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            // SAFETY: see Fixture::new — the env lock is held until this drop.
            unsafe {
                std::env::remove_var("PM_CONFIG_DIR");
            }
        }
    }

    #[test]
    fn migration_moves_the_directory_with_its_contents() {
        let fixture = Fixture::new();

        let migration = fixture
            .migrate()
            .expect("migration succeeds")
            .expect("a legacy directory is present, so it migrates");

        assert_eq!(migration.from, fixture.legacy);
        assert_eq!(migration.to, fixture.target);
        assert!(fixture.target.join("config.json").is_file());
        assert!(fixture.target.join("services.json").is_file());
        assert!(fixture.target.join("logs").is_dir());
    }

    #[test]
    fn migration_repairs_a_recorded_log_path_and_leaves_outside_paths_alone() {
        let fixture = Fixture::new();

        let migration = fixture.migrate().unwrap().unwrap();

        assert_eq!(migration.repaired_log_paths, 1);
        let services = fixture.services();
        let blog = &services["projects"]["personal/blog"];
        assert_eq!(
            blog["front"]["log_path"],
            serde_json::json!(fixture.target.join("logs/personal_blog_front.log"))
        );
        assert_eq!(
            blog["back"]["log_path"],
            serde_json::json!("/var/log/pm/back.log")
        );
    }

    #[test]
    fn migration_repairs_the_config_repo_cache_dir() {
        let fixture = Fixture::new();

        fixture.migrate().unwrap().unwrap();

        let config = crate::config::load_config().expect("load migrated config");
        let settings = config.config_repo.expect("config_repo survives the move");
        assert_eq!(
            PathBuf::from(settings.cache_dir),
            fixture.target.join("config-repo")
        );
    }

    /// The daemon deletes its own PID file on shutdown using the path it was
    /// started with. If it loses that race the file rides along, and a stale
    /// PID reads as a live daemon.
    #[test]
    fn migration_discards_a_pid_file_that_travelled_with_the_move() {
        let fixture = Fixture::new();

        fixture.migrate().unwrap().unwrap();

        assert!(!fixture.target.join("daemon.pid").exists());
    }

    #[test]
    fn migration_leaves_a_breadcrumb_naming_the_new_location() {
        let fixture = Fixture::new();

        fixture.migrate().unwrap().unwrap();

        let note = fs::read_to_string(fixture.legacy.join(BREADCRUMB)).expect("breadcrumb written");
        assert!(note.contains(&fixture.target.display().to_string()));
    }

    #[test]
    fn migration_runs_at_most_once() {
        let fixture = Fixture::new();
        fixture.migrate().unwrap().unwrap();

        let second = fixture.migrate().expect("second run succeeds");

        assert!(second.is_none(), "a completed migration must not repeat");
    }

    /// Which of two populated directories is authoritative is not something
    /// this code can know, so it declines rather than guessing.
    #[test]
    fn migration_declines_when_both_directories_exist() {
        let fixture = Fixture::new();
        fs::create_dir_all(&fixture.target).expect("create a competing target");
        fs::write(fixture.target.join("manifest.json"), "{}").expect("write competing manifest");

        let result = fixture.migrate().expect("the check succeeds");

        assert!(result.is_none());
        assert!(
            fixture.legacy.join("config.json").is_file(),
            "the legacy directory must be left untouched"
        );
        assert!(!fixture.target.join("config.json").exists());
    }

    #[test]
    fn migration_is_a_no_op_when_there_is_nothing_to_move() {
        let fixture = Fixture::new();
        let absent = fixture.legacy.parent().unwrap().join("absent");

        assert!(migrate_between(&absent, &fixture.target).unwrap().is_none());
    }

    /// Which is what already holds on Linux, where the legacy resolution and
    /// the current one are the same path.
    #[test]
    fn migration_is_a_no_op_when_both_paths_are_the_same() {
        let fixture = Fixture::new();

        let result = migrate_between(&fixture.legacy, &fixture.legacy).unwrap();

        assert!(result.is_none());
        assert!(fixture.legacy.join("config.json").is_file());
    }

    /// An explicit override is the user stating where state lives; relocating
    /// something else on top of it would be surprising.
    #[test]
    fn an_explicit_config_dir_suppresses_the_migration_entirely() {
        let fixture = Fixture::new();

        let result = migrate_legacy_config_dir().expect("the guard short-circuits");

        assert!(result.is_none());
        assert!(fixture.legacy.join("config.json").is_file());
    }

    #[test]
    fn rebase_moves_a_path_from_inside_the_old_directory() {
        assert_eq!(
            rebase(
                Path::new("/home/x/Library/Application Support/pm/logs/a.log"),
                Path::new("/home/x/Library/Application Support/pm"),
                Path::new("/home/x/.config/pm"),
            ),
            Some(PathBuf::from("/home/x/.config/pm/logs/a.log"))
        );
    }

    /// A log or cache path the user pointed somewhere else entirely is theirs,
    /// and the migration has no business rewriting it.
    #[test]
    fn rebase_leaves_paths_outside_the_old_directory_alone() {
        assert_eq!(
            rebase(
                Path::new("/var/log/pm/a.log"),
                Path::new("/home/x/Library/Application Support/pm"),
                Path::new("/home/x/.config/pm"),
            ),
            None
        );
    }

    /// A sibling directory shares a textual prefix with the legacy path but is
    /// not inside it. `strip_prefix` compares components, so `pm-dev` must not
    /// be dragged along by a migration of `pm`.
    #[test]
    fn rebase_does_not_match_a_sibling_with_a_shared_prefix() {
        assert_eq!(
            rebase(
                Path::new("/home/x/Library/Application Support/pm-dev/logs/a.log"),
                Path::new("/home/x/Library/Application Support/pm"),
                Path::new("/home/x/.config/pm"),
            ),
            None
        );
    }

    #[test]
    fn rebase_maps_the_directory_itself() {
        assert_eq!(
            rebase(
                Path::new("/legacy/pm"),
                Path::new("/legacy/pm"),
                Path::new("/new/pm"),
            ),
            Some(PathBuf::from("/new/pm"))
        );
    }
}
