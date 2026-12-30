//! A private rclone must not outlive the file manager (#6357).
use std::io::{self, Read};
use std::os::unix::process::CommandExt;
use std::process::Command;

pub fn secret() -> Option<[u8; 24]> {
    let mut bytes = [0; 24];
    std::fs::File::open("/dev/urandom").ok()?.read_exact(&mut bytes).ok()?;
    Some(bytes)
}

/// Linux follows the thread that forked the child. Keep that thread alive
/// until the child closes stderr. Check the parent again in case it exited
/// between fork and prctl.
pub fn exit_with_parent(command: &mut Command) {
    let parent = std::process::id() as libc::pid_t;
    unsafe {
        command.pre_exec(move || {
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0) != 0 {
                return Err(io::Error::last_os_error());
            }
            if libc::getppid() != parent {
                return Err(io::Error::from_raw_os_error(libc::ESRCH));
            }
            Ok(())
        });
    }
}

/// A preview must not inherit execute permission or follow a replaced link (#6357).
pub fn private_copy(path: &std::path::Path) -> io::Result<()> {
    set_mode(path, 0o600)
}

// The archive reader can drop execute bits. Only the owner runs the verified helper (#6357).
pub fn rclone_permissions(path: &std::path::Path) -> io::Result<()> {
    set_mode(path, 0o700)
}

fn set_mode(path: &std::path::Path, mode: u32) -> io::Result<()> {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let file = std::fs::File::options().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path)?;
    if !file.metadata()?.is_file() { return Err(io::ErrorKind::InvalidInput.into()); }
    file.set_permissions(std::fs::Permissions::from_mode(mode))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    #[test]
    fn only_a_regular_download_can_become_a_private_copy() {
        let dir = std::env::temp_dir().join(format!("rf-preview-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let file = dir.join("a");
        std::fs::write(&file, b"example").unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        let link = dir.join("link");
        symlink(&file, &link).unwrap();
        assert!(private_copy(&link).is_err());
        assert!(private_copy(&dir).is_err());
        assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o755);
        private_copy(&file).unwrap();
        assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
