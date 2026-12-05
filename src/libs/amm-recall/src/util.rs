use std::io::Write;
use std::path::Path;

/// Write `data` to `path` atomically (tmp file + rename) with owner-only
/// permissions on Unix (spec: 指示ログの機密保護 / review N1).
pub(crate) fn write_private_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
  if let Some(dir) = path.parent() {
    std::fs::create_dir_all(dir)?;
  }
  let tmp = path.with_extension("tmp");
  {
    let mut f = open_private(&tmp, false)?;
    f.write_all(data)?;
    f.sync_all()?;
  }
  std::fs::rename(&tmp, path)
}

/// Open for create/append (or truncate) with 0600 on Unix. On Windows the
/// file inherits the per-user %LOCALAPPDATA% ACL.
pub(crate) fn open_private(path: &Path, append: bool) -> std::io::Result<std::fs::File> {
  let mut o = std::fs::OpenOptions::new();
  o.create(true).write(true);
  if append {
    o.append(true);
  } else {
    o.truncate(true);
  }
  #[cfg(unix)]
  {
    use std::os::unix::fs::OpenOptionsExt;
    o.mode(0o600);
  }
  let f = o.open(path)?;
  #[cfg(unix)]
  {
    use std::os::unix::fs::PermissionsExt;
    // Enforce even when the file pre-existed with looser permissions.
    f.set_permissions(std::fs::Permissions::from_mode(0o600))?;
  }
  Ok(f)
}

pub(crate) fn now_secs() -> u64 {
  std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}
