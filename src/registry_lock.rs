//! Stable-inode advisory locks. Hold across the entire read/modify/write cycle.
use anyhow::{Context, Result};
use std::fs::{File, OpenOptions};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;

pub struct RegistryLock(File);
impl RegistryLock {
    pub fn acquire(name: &str) -> Result<Self> {
        Self::open(name, false)
    }
    pub fn try_acquire(name: &str) -> Result<Self> {
        Self::open(name, true)
    }
    fn open(name: &str, nonblocking: bool) -> Result<Self> {
        let dir = crate::config::config_dir();
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{name}.lock"));
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(&path)?;
        let flags = nix::libc::LOCK_EX | if nonblocking { nix::libc::LOCK_NB } else { 0 };
        loop {
            // SAFETY: the file descriptor remains owned by this guard.
            if unsafe { nix::libc::flock(file.as_raw_fd(), flags) } == 0 {
                return Ok(Self(file));
            }
            let error = std::io::Error::last_os_error();
            if error.kind() != std::io::ErrorKind::Interrupted {
                return Err(error).with_context(|| format!("locking {}", path.display()));
            }
        }
    }
}
impl Drop for RegistryLock {
    fn drop(&mut self) {
        unsafe {
            nix::libc::flock(self.0.as_raw_fd(), nix::libc::LOCK_UN);
        }
    }
}
