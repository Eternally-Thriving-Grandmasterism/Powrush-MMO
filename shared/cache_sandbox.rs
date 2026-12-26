//! SECURITY-CACHE-SANDBOX-1 — zero-trust local save, cache and UGC boundary.
//!
//! Local saves are untrusted input. Reads refuse symlinks, non-regular files
//! and files over a fixed byte cap before any bytes are loaded. Writes refuse
//! symlink targets and oversize payloads, and replace the destination by a
//! same-directory temp file plus rename. Persist names cannot leave the user
//! save directory. Player-authored single-line text drops control and
//! bidirectional override characters and is clamped to a character bound.

use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;

/// Default cap for one local save or cache file (1 MiB).
pub const SAVE_MAX_BYTES: u64 = 1024 * 1024;
/// Tighter cap for settings JSON (256 KiB).
pub const SETTINGS_MAX_BYTES: u64 = 256 * 1024;
/// Settings cap under the name used by the slice-2 follow-up.
pub const MAX_SETTINGS_BYTES: u64 = SETTINGS_MAX_BYTES;
/// House name character bound already used by house naming.
pub const HOUSE_NAME_MAX_CHARS: usize = 32;
/// Player given-name character bound already used by the persona.
pub const PLAYER_NAME_MAX_CHARS: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SandboxError {
    NotFound,
    Symlink,
    NotRegular,
    TooLarge { len: u64, cap: u64 },
    InvalidUtf8,
    UnsafeName,
    Io(io::ErrorKind),
}

impl std::fmt::Display for SandboxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => write!(f, "not found"),
            Self::Symlink => write!(f, "symlink refused"),
            Self::NotRegular => write!(f, "not a regular file"),
            Self::TooLarge { len, cap } => write!(f, "file is {len} bytes, cap {cap}"),
            Self::InvalidUtf8 => write!(f, "not utf-8"),
            Self::UnsafeName => write!(f, "unsafe persist name"),
            Self::Io(kind) => write!(f, "io error {kind:?}"),
        }
    }
}

impl std::error::Error for SandboxError {}

impl From<SandboxError> for io::Error {
    fn from(err: SandboxError) -> Self {
        let kind = match err {
            SandboxError::NotFound => io::ErrorKind::NotFound,
            SandboxError::InvalidUtf8 => io::ErrorKind::InvalidData,
            SandboxError::Io(kind) => kind,
            _ => io::ErrorKind::PermissionDenied,
        };
        io::Error::new(kind, err)
    }
}

fn io_sandbox(err: io::Error) -> SandboxError {
    if err.kind() == io::ErrorKind::NotFound {
        SandboxError::NotFound
    } else {
        SandboxError::Io(err.kind())
    }
}

/// True when `path` is a symlink. Missing paths are not symlinks.
pub fn is_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
}

/// Read a regular file, refusing symlinks and anything larger than `cap`.
pub fn read_bounded_bytes(path: &Path, cap: u64) -> Result<Vec<u8>, SandboxError> {
    let meta = fs::symlink_metadata(path).map_err(io_sandbox)?;
    if meta.file_type().is_symlink() {
        return Err(SandboxError::Symlink);
    }
    if !meta.file_type().is_file() {
        return Err(SandboxError::NotRegular);
    }
    if meta.len() > cap {
        return Err(SandboxError::TooLarge {
            len: meta.len(),
            cap,
        });
    }
    let file = fs::File::open(path).map_err(io_sandbox)?;
    let mut buf = Vec::new();
    file.take(cap.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(io_sandbox)?;
    if buf.len() as u64 > cap {
        return Err(SandboxError::TooLarge {
            len: buf.len() as u64,
            cap,
        });
    }
    Ok(buf)
}

/// Bounded UTF-8 read. Same refusals as [`read_bounded_bytes`].
pub fn read_bounded_utf8(path: &Path, cap: u64) -> Result<String, SandboxError> {
    let bytes = read_bounded_bytes(path, cap)?;
    String::from_utf8(bytes).map_err(|_| SandboxError::InvalidUtf8)
}

/// Bounded file read used by save loaders.
pub fn read_bounded_file(path: &Path, cap: u64) -> Result<String, SandboxError> {
    read_bounded_utf8(path, cap)
}

/// Bounded JSON text read. The bytes must be UTF-8; callers parse the schema.
pub fn read_bounded_json_file(path: &Path, cap: u64) -> Result<String, SandboxError> {
    read_bounded_utf8(path, cap)
}

/// One persist filename, or `data/<filename>`. Rejects traversal, absolute
/// paths, NUL, backslashes, separators inside the filename, and controls.
pub fn validate_persist_name(named: &str) -> Result<&str, SandboxError> {
    safe_persist_name(named)
}

pub fn safe_persist_name(named: &str) -> Result<&str, SandboxError> {
    if named.is_empty() || named.contains('\0') || named.contains('\\') {
        return Err(SandboxError::UnsafeName);
    }
    if named.chars().any(|c| c.is_control()) {
        return Err(SandboxError::UnsafeName);
    }
    let file = if let Some(rest) = named.strip_prefix("data/") {
        rest
    } else {
        named
    };
    if file.is_empty()
        || file == "."
        || file == ".."
        || file.contains("..")
        || file.contains('/')
        || file.contains('\\')
        || Path::new(file).is_absolute()
        || named.starts_with('/')
    {
        return Err(SandboxError::UnsafeName);
    }
    Ok(file)
}

fn is_bidi_override(c: char) -> bool {
    matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

fn is_stripped_control(c: char) -> bool {
    let u = c as u32;
    c == '\0'
        || (u <= 0x1F)
        || (0x7F..=0x9F).contains(&u)
        || is_bidi_override(c)
}

/// Single-line UGC sanitizer: drop C0/C1/BiDi controls, turn other whitespace
/// into one space, trim, and clamp to `max_chars` characters.
pub fn sanitize_single_line_ugc(raw: &str, max_chars: usize) -> String {
    sanitize_ugc_line(raw, max_chars)
}

pub fn sanitize_ugc_line(raw: &str, max_chars: usize) -> String {
    let mut out = String::new();
    let mut pending_space = false;
    for c in raw.chars() {
        if is_stripped_control(c) {
            if c == '\n' || c == '\r' || c == '\t' {
                pending_space = !out.is_empty();
            }
            continue;
        }
        if c.is_whitespace() {
            pending_space = !out.is_empty();
            continue;
        }
        if pending_space {
            out.push(' ');
            pending_space = false;
        }
        out.push(c);
    }
    out.chars().take(max_chars).collect()
}

/// Refuse a write when the destination or its staging file is a symlink, or
/// when the payload is larger than `cap`.
pub fn check_write_target(dest: &Path, payload_len: usize, cap: u64) -> Result<(), SandboxError> {
    if payload_len as u64 > cap {
        return Err(SandboxError::TooLarge {
            len: payload_len as u64,
            cap,
        });
    }
    if is_symlink(dest) {
        return Err(SandboxError::Symlink);
    }
    if dest.exists() {
        let meta = fs::symlink_metadata(dest).map_err(io_sandbox)?;
        if !meta.file_type().is_file() {
            return Err(SandboxError::NotRegular);
        }
    }
    Ok(())
}

/// Atomic bounded write: stage `<dest>.sandbox.tmp` in the same directory,
/// sync, then rename onto `dest`. Symlink destinations and staging files are
/// refused, as are payloads over `cap`.
pub fn atomic_bounded_write(dest: &Path, bytes: &[u8], cap: u64) -> Result<(), SandboxError> {
    check_write_target(dest, bytes.len(), cap)?;
    if let Some(parent) = dest.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(io_sandbox)?;
        }
    }
    let mut tmp_name = dest.as_os_str().to_owned();
    tmp_name.push(".sandbox.tmp");
    let tmp = std::path::PathBuf::from(tmp_name);
    if is_symlink(&tmp) {
        return Err(SandboxError::Symlink);
    }
    {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp)
            .map_err(io_sandbox)?;
        file.write_all(bytes).map_err(io_sandbox)?;
        file.sync_all().map_err(io_sandbox)?;
    }
    fs::rename(&tmp, dest).map_err(io_sandbox)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "powrush-scs1-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn scs1_oversize_file_is_rejected_without_panic() {
        let dir = scratch("oversize");
        let path = dir.join("big.json");
        fs::write(&path, vec![b'a'; 64]).unwrap();
        let err = read_bounded_utf8(&path, 16).unwrap_err();
        assert!(matches!(err, SandboxError::TooLarge { cap: 16, .. }));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn scs1_symlink_read_and_write_are_rejected() {
        let dir = scratch("symlink");
        let target = dir.join("real.json");
        fs::write(&target, b"{\"ok\":true}").unwrap();
        let link = dir.join("link.json");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert_eq!(read_bounded_utf8(&link, SAVE_MAX_BYTES).unwrap_err(), SandboxError::Symlink);
        let err = atomic_bounded_write(&link, b"{\"x\":1}", SAVE_MAX_BYTES).unwrap_err();
        assert_eq!(err, SandboxError::Symlink);
        assert_eq!(fs::read_to_string(&target).unwrap(), "{\"ok\":true}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn scs1_path_traversal_names_are_rejected() {
        for bad in [
            "../etc/passwd",
            "/etc/passwd",
            "foo\\bar",
            "a/b",
            "powrush_settings.json\0",
            "..",
            "data/../powrush_house.json",
        ] {
            assert_eq!(safe_persist_name(bad), Err(SandboxError::UnsafeName), "{bad:?}");
        }
        assert_eq!(safe_persist_name("powrush_settings.json").unwrap(), "powrush_settings.json");
        assert_eq!(safe_persist_name("data/powrush_house.json").unwrap(), "powrush_house.json");
    }

    #[test]
    fn scs1_ugc_strips_bidi_and_controls_and_clamps() {
        let raw = "Mi\u{202E}ra\n\t House\u{2066}!";
        let clean = sanitize_ugc_line(raw, 32);
        assert_eq!(clean, "Mira House!");
        assert!(!clean.chars().any(|c| c.is_control() || is_bidi_override(c)));
        let long = "A".repeat(40);
        assert_eq!(sanitize_ugc_line(&long, HOUSE_NAME_MAX_CHARS).chars().count(), 32);
        assert_eq!(sanitize_ugc_line("  Ada   Lovelace  ", 64), "Ada Lovelace");
    }

    #[test]
    fn scs1_valid_round_trip_and_malformed_json_do_not_panic() {
        let dir = scratch("round");
        let path = dir.join("powrush_settings.json");
        let body = br#"{"schema":"powrush_settings_v1","age_confirmed":true}"#;
        atomic_bounded_write(&path, body, SETTINGS_MAX_BYTES).unwrap();
        let back = read_bounded_json_file(&path, SETTINGS_MAX_BYTES).unwrap();
        assert_eq!(back.as_bytes(), body);
        fs::write(&path, b"{not json").unwrap();
        let raw = read_bounded_json_file(&path, SETTINGS_MAX_BYTES).unwrap();
        assert!(serde_json::from_str::<serde_json::Value>(&raw).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
