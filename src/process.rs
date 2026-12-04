//! Process-group helpers shared by `pm run` and `pm stop`.
//!
//! Orchestrated services are spawned with `setsid()`, so the recorded PID is
//! the session and process-group leader. Signalling that group is what stops
//! Next.js / Vite / cargo-run children instead of orphaning them on the
//! allocated port — the usual way a second copy appears and hops to another
//! port.

use anyhow::Result;
use std::process::Command;
use std::time::{Duration, Instant};

/// Process group id of `pid`, if the process still exists.
pub fn process_group(pid: u32) -> Option<u32> {
    use nix::unistd::{Pid, getpgid};
    getpgid(Some(Pid::from_raw(pid as i32)))
        .ok()
        .map(|pgid| pgid.as_raw() as u32)
}

/// PIDs currently listening on `127.0.0.1:port` / `*:port`.
///
/// Empty when `lsof` is missing or the port is free. Callers treat that as
/// "no occupants we can name", not as an error.
pub fn listeners_on_port(port: u16) -> Vec<u32> {
    let output = Command::new("lsof")
        .args(["-nP", &format!("-iTCP:{port}"), "-sTCP:LISTEN", "-t"])
        .output();
    let Ok(output) = output else {
        return Vec::new();
    };
    if !output.status.success() && output.stdout.is_empty() {
        return Vec::new();
    }
    parse_lsof_pids(&String::from_utf8_lossy(&output.stdout))
}

fn parse_lsof_pids(stdout: &str) -> Vec<u32> {
    let mut pids: Vec<u32> = stdout
        .lines()
        .filter_map(|line| line.trim().parse().ok())
        .filter(|pid| *pid > 0)
        .collect();
    pids.sort_unstable();
    pids.dedup();
    pids
}

/// Whether `leader` (or a member of its process group) holds `port`.
pub fn group_holds_port(leader: u32, port: u16) -> bool {
    group_holds_port_with(leader, port, listeners_on_port, process_group)
}

pub fn group_holds_port_with(
    leader: u32,
    port: u16,
    listeners_on: impl Fn(u16) -> Vec<u32>,
    group_of: impl Fn(u32) -> Option<u32>,
) -> bool {
    listeners_on(port)
        .into_iter()
        .any(|pid| pid == leader || group_of(pid) == Some(leader))
}

/// Live (non-zombie) members; a dead leader does not imply an empty group.
pub fn group_members(group: u32) -> Result<Vec<u32>> {
    let output = Command::new("ps")
        .args(["-axo", "pid=,pgid=,stat="])
        .output()?;
    anyhow::ensure!(output.status.success(), "cannot inspect process groups");
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let mut cols = line.split_whitespace();
            let pid = cols.next()?.parse().ok()?;
            let pgid: u32 = cols.next()?.parse().ok()?;
            let state = cols.next()?;
            (pgid == group && !state.starts_with('Z')).then_some(pid)
        })
        .collect())
}

pub fn member_tokens(group: u32) -> Result<std::collections::HashMap<u32, String>> {
    Ok(group_members(group)?
        .into_iter()
        .filter_map(|pid| {
            crate::foreground_processes::process_start_token(pid).map(|token| (pid, token))
        })
        .collect())
}

/// Validate ownership before sending any signal, including for migrated records.
pub fn owns_group(state: &crate::services::ServiceState) -> Result<bool> {
    let members = group_members(state.pid)?;
    if members.is_empty() {
        return Ok(true);
    }
    if let Some(actual) = crate::foreground_processes::process_start_token(state.pid) {
        return Ok(
            matches_leader_start(state, &actual) && process_group(state.pid) == Some(state.pid)
        );
    }
    Ok(members.iter().any(|pid| {
        state.group_members.get(pid).is_some_and(|expected| {
            crate::foreground_processes::process_start_token(*pid).as_ref() == Some(expected)
        })
    }))
}

/// A point-in-time process list for read-only service discovery. The dashboard
/// and Meshnet each take one snapshot, even when the registry has stale PIDs.
#[derive(Default)]
pub struct LiveProcesses(std::collections::HashMap<u32, (u32, String)>);

impl LiveProcesses {
    pub fn read() -> Result<Self> {
        let output = Command::new("ps")
            .env("LC_ALL", "C")
            .args(["-axo", "pid=,pgid=,stat=,lstart="])
            .output()?;
        anyhow::ensure!(
            output.status.success(),
            "could not inspect service processes"
        );
        Ok(Self::parse(&String::from_utf8_lossy(&output.stdout)))
    }

    fn parse(output: &str) -> Self {
        Self(
            output
                .lines()
                .filter_map(|line| {
                    let mut fields = line.split_whitespace();
                    let pid: u32 = fields.next()?.parse().ok()?;
                    let group: u32 = fields.next()?.parse().ok()?;
                    let stat = fields.next()?;
                    (!stat.starts_with('Z'))
                        .then(|| (pid, (group, fields.collect::<Vec<_>>().join(" "))))
                })
                .collect(),
        )
    }

    pub fn contains(&self, pid: u32) -> bool {
        self.0.contains_key(&pid)
    }

    pub fn owns_group(&self, state: &crate::services::ServiceState) -> bool {
        if let Some((group, start)) = self.0.get(&state.pid) {
            return *group == state.pid && matches_leader_start(state, start);
        }
        state.group_members.iter().any(|(pid, expected)| {
            self.0.get(pid).is_some_and(|(group, actual)| {
                *group == state.pid && actual.split_whitespace().eq(expected.split_whitespace())
            })
        })
    }

    pub fn foreground_alive(
        &self,
        state: &crate::foreground_processes::ForegroundProcessState,
    ) -> bool {
        self.0.get(&state.pid).is_some_and(|(_, actual)| {
            state
                .start_token
                .as_deref()
                .is_none_or(|expected| actual.split_whitespace().eq(expected.split_whitespace()))
        })
    }
}

/// Match an OS start time to a journal entry, including records from before
/// PM stored the OS token. ps pads single-digit days differently by platform.
pub fn matches_leader_start(state: &crate::services::ServiceState, actual: &str) -> bool {
    if let Some(expected) = &state.start_token {
        return expected.split_whitespace().eq(actual.split_whitespace());
    }
    use chrono::TimeZone;
    chrono::NaiveDateTime::parse_from_str(actual, "%a %b %e %H:%M:%S %Y")
        .ok()
        .and_then(|date| chrono::Local.from_local_datetime(&date).single())
        .is_some_and(|date| (date.timestamp() - state.started_at.timestamp()).abs() <= 2)
}

pub fn terminate_owned(state: &crate::services::ServiceState) -> Result<()> {
    if state.pid == 0 {
        return Ok(());
    }
    anyhow::ensure!(
        owns_group(state)?,
        "cannot establish ownership of process group {}; refusing to signal it",
        state.pid
    );
    terminate_group(state.pid)
}

/// Caller must establish ownership. Wait for the entire group, not its leader.
pub fn terminate_group(group: u32) -> Result<()> {
    use nix::sys::signal::{Signal, kill};
    use nix::unistd::Pid;
    anyhow::ensure!(
        group > 1 && process_group(std::process::id()) != Some(group),
        "invalid service process group"
    );
    for signal in [Signal::SIGTERM, Signal::SIGKILL] {
        if group_members(group)?.is_empty() {
            return Ok(());
        }
        match kill(Pid::from_raw(-(group as i32)), signal) {
            Ok(()) | Err(nix::errno::Errno::ESRCH) => {}
            Err(error) => return Err(error.into()),
        }
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(2) {
            if group_members(group)?.is_empty() {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(40));
        }
    }
    anyhow::ensure!(
        group_members(group)?.is_empty(),
        "process group {group} is still alive"
    );
    Ok(())
}

/// Wait until nothing is listening on `port`, or `timeout` elapses.
pub fn wait_port_free(port: u16, timeout: Duration) -> bool {
    wait_port_free_with(port, timeout, port_is_free)
}

pub fn port_is_free(port: u16) -> bool {
    std::net::TcpListener::bind(("127.0.0.1", port)).is_ok()
}

fn wait_port_free_with(_port: u16, timeout: Duration, is_free: impl Fn(u16) -> bool) -> bool {
    let start = Instant::now();
    loop {
        if is_free(_port) {
            return true;
        }
        if start.elapsed() >= timeout {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_snapshot_matches_leaders_and_surviving_group_members() {
        let live = LiveProcesses::parse(
            "10 10 S Tue Dec  1 12:30:00 2026\n21 20 S Tue Dec  1 12:31:00 2026\n22 22 Z Tue Dec  1 12:32:00 2026",
        );
        let mut record = crate::services::ServiceState {
            pid: 10,
            start_token: Some("Tue Dec  1 12:30:00 2026".into()),
            ..Default::default()
        };
        assert!(live.owns_group(&record));
        record.start_token = Some("different incarnation".into());
        assert!(!live.owns_group(&record));
        record.pid = 20;
        record
            .group_members
            .insert(21, "Tue Dec  1 12:31:00 2026".into());
        assert!(live.owns_group(&record));
        assert!(!live.contains(22));
    }

    #[test]
    fn parse_lsof_pids_dedups_and_skips_junk() {
        let pids = parse_lsof_pids("3116\n3116\n0\nbogus\n  3055 \n");
        assert_eq!(pids, vec![3055, 3116]);
    }

    #[test]
    fn group_holds_port_when_leader_listens() {
        let holds = group_holds_port_with(42, 14919, |_| vec![42], |_| Some(42));
        assert!(holds);
    }

    #[test]
    fn group_holds_port_when_child_shares_pgid() {
        let holds = group_holds_port_with(
            42,
            14919,
            |_| vec![3116],
            |pid| match pid {
                42 | 3116 => Some(42),
                _ => None,
            },
        );
        assert!(holds);
    }

    #[test]
    fn group_does_not_hold_port_when_listener_is_a_stranger() {
        let holds = group_holds_port_with(
            42,
            14919,
            |_| vec![99],
            |pid| match pid {
                42 => Some(42),
                99 => Some(99),
                _ => None,
            },
        );
        assert!(!holds);
    }

    #[test]
    fn wait_port_free_returns_false_when_still_bound() {
        assert!(!wait_port_free_with(1, Duration::from_millis(0), |_| false));
    }
}
