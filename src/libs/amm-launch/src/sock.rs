//! IPC socket location + same-user authorization (review S2).
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};

pub fn uid() -> u32 {
  unsafe { libc::geteuid() }
}

/// `<runtime>/amm-launch-<uid>/` : must be a real directory (not a symlink),
/// owned by us, mode 0700.
pub fn socket_dir() -> PathBuf {
  let base = std::env::var_os("XDG_RUNTIME_DIR")
    .map(PathBuf::from)
    .filter(|p| p.is_absolute())
    .unwrap_or_else(|| std::env::temp_dir());
  base.join(format!("amm-launch-{}", uid()))
}

pub fn socket_path() -> PathBuf {
  socket_dir().join("sock")
}

/// Create (or validate) the private directory. Refuses a pre-existing
/// directory that is a symlink, not ours, or accessible to group/others.
pub fn ensure_private_dir(dir: &Path) -> std::io::Result<()> {
  match std::fs::symlink_metadata(dir) {
    Ok(m) => {
      if !m.is_dir() || m.file_type().is_symlink() {
        return Err(std::io::Error::other("socket dir is not a plain directory"));
      }
      if m.uid() != uid() {
        return Err(std::io::Error::other("socket dir owned by another user"));
      }
      if m.permissions().mode() & 0o077 != 0 {
        return Err(std::io::Error::other("socket dir is accessible to group/others (expected 0700)"));
      }
      Ok(())
    }
    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
      std::fs::create_dir_all(dir)?;
      std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
    }
    Err(e) => Err(e),
  }
}

/// UID of the peer process on the other end of `s`.
pub fn peer_uid(s: &UnixStream) -> std::io::Result<u32> {
  use std::os::fd::AsRawFd;
  #[cfg(any(target_os = "linux", target_os = "android"))]
  unsafe {
    let mut cred: libc::ucred = std::mem::zeroed();
    let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    let r = libc::getsockopt(s.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, &mut cred as *mut _ as *mut _, &mut len);
    if r != 0 {
      return Err(std::io::Error::last_os_error());
    }
    Ok(cred.uid)
  }
  #[cfg(not(any(target_os = "linux", target_os = "android")))]
  unsafe {
    let (mut u, mut g): (libc::uid_t, libc::gid_t) = (0, 0);
    if libc::getpeereid(s.as_raw_fd(), &mut u, &mut g) != 0 {
      return Err(std::io::Error::last_os_error());
    }
    Ok(u)
  }
}

pub fn is_same_user(s: &UnixStream) -> bool {
  peer_uid(s).map(|u| u == uid()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn private_dir_created_0700_and_loose_rejected() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("x");
    ensure_private_dir(&p).unwrap();
    assert_eq!(std::fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o700);
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(ensure_private_dir(&p).is_err());
  }

  #[test]
  fn symlinked_dir_rejected() {
    let d = tempfile::tempdir().unwrap();
    let real = d.path().join("real");
    std::fs::create_dir(&real).unwrap();
    std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o700)).unwrap();
    let link = d.path().join("link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    assert!(ensure_private_dir(&link).is_err());
  }

  #[test]
  fn peer_is_same_user() {
    let (a, _b) = UnixStream::pair().unwrap();
    assert!(is_same_user(&a));
  }
}
