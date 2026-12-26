//! Hardened Unix Domain Socket (`AF_UNIX`) transport for Linux, macOS, and BSD.
//!
//! Security invariants enforced without a single `unsafe` block:
//! 1. Parent directory is created with mode `0700`, verified not to be a symlink,
//!    verified owned by the current effective UID, and verified to have zero
//!    group/other permission bits (`mode & 0o077 == 0`).
//! 2. Socket paths stay strictly below [`MAX_UNIX_SOCKET_PATH_BYTES`] (96 bytes)
//!    so macOS's 104-byte `sun_path` limit is never exceeded.
//! 3. Symlinks at the socket path are rejected immediately; live sockets refuse
//!    duplicate binds while stale dead sockets are safely unlinked.
//! 4. Socket permissions are tightened to `0600` immediately on bind.
//! 5. Every accepted peer is verified against `rustix::process::geteuid()` using
//!    kernel peer credentials (`SO_PEERCRED` on Linux, `LOCAL_PEERCRED` on macOS/BSD)
//!    via `interprocess::local_socket::traits::StreamCommon::peer_creds`.

use std::fs::{self, Permissions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use interprocess::local_socket::traits::StreamCommon;
use interprocess::os::unix::uds_local_socket::Stream as InterprocessUnixStream;

use crate::error::{LeviError, Result};

use super::{
    LEVI_ENDPOINT_PREFIX, LOCAL_IPC_IO_TIMEOUT_SECS, LocalIpcStream, LocalTransportKind,
    MAX_UNIX_SOCKET_PATH_BYTES, VerifiedPeerIdentity, WORKSPACE_HASH_HEX_LEN,
};

const OWNER_DIRECTORY_MODE: u32 = 0o700;
const OWNER_SOCKET_MODE: u32 = 0o600;
const GROUP_AND_OTHER_MASK: u32 = 0o077;
const SOCKET_FILE_EXTENSION: &str = ".sock";
const MAX_SOCKET_LEAF_WITH_SEPARATOR_BYTES: usize =
    1 + LEVI_ENDPOINT_PREFIX.len() + WORKSPACE_HASH_HEX_LEN + SOCKET_FILE_EXTENSION.len();

pub(crate) fn default_socket_path_for_hash(workspace_hash: &str) -> Result<PathBuf> {
    let current_uid = rustix::process::geteuid().as_raw();
    let runtime_root = select_runtime_directory(current_uid);
    let socket_path = runtime_root.join(format!(
        "{LEVI_ENDPOINT_PREFIX}{workspace_hash}{SOCKET_FILE_EXTENSION}"
    ));
    validate_socket_path_length(&socket_path)?;
    Ok(socket_path)
}

fn select_runtime_directory(current_uid: u32) -> PathBuf {
    if let Ok(xdg_runtime) = std::env::var("XDG_RUNTIME_DIR") {
        let candidate = PathBuf::from(xdg_runtime).join("levi");
        if candidate.as_os_str().len() + MAX_SOCKET_LEAF_WITH_SEPARATOR_BYTES
            <= MAX_UNIX_SOCKET_PATH_BYTES
        {
            return candidate;
        }
    }
    let temp_candidate = std::env::temp_dir().join(format!("levi-{current_uid}"));
    if temp_candidate.as_os_str().len() + MAX_SOCKET_LEAF_WITH_SEPARATOR_BYTES
        <= MAX_UNIX_SOCKET_PATH_BYTES
    {
        return temp_candidate;
    }
    PathBuf::from(format!("/tmp/levi-{current_uid}"))
}

fn validate_socket_path_length(socket_path: &Path) -> Result<()> {
    let path_len = socket_path.as_os_str().len();
    if path_len > MAX_UNIX_SOCKET_PATH_BYTES {
        return Err(LeviError::LocalIpc(format!(
            "Unix socket path '{}' ({path_len} bytes) exceeds safe cross-OS limit ({MAX_UNIX_SOCKET_PATH_BYTES} bytes)",
            socket_path.display()
        )));
    }
    Ok(())
}

fn ensure_owner_private_directory(directory: &Path, expected_uid: u32) -> Result<()> {
    if let Ok(existing_meta) = fs::symlink_metadata(directory) {
        if existing_meta.file_type().is_symlink() || !existing_meta.is_dir() {
            return Err(LeviError::LocalIpc(format!(
                "refusing to use non-directory or symlink socket parent '{}'",
                directory.display()
            )));
        }
        if existing_meta.uid() != expected_uid {
            return Err(LeviError::LocalIpc(format!(
                "socket parent '{}' is owned by UID {}, expected {expected_uid}",
                directory.display(),
                existing_meta.uid()
            )));
        }
        if (existing_meta.mode() & GROUP_AND_OTHER_MASK) != 0 {
            fs::set_permissions(directory, Permissions::from_mode(OWNER_DIRECTORY_MODE)).map_err(
                |error| LeviError::Io {
                    path: directory.to_path_buf(),
                    source: error,
                },
            )?;
        }
    } else {
        fs::create_dir_all(directory).map_err(|error| LeviError::Io {
            path: directory.to_path_buf(),
            source: error,
        })?;
        fs::set_permissions(directory, Permissions::from_mode(OWNER_DIRECTORY_MODE)).map_err(
            |error| LeviError::Io {
                path: directory.to_path_buf(),
                source: error,
            },
        )?;
    }

    let verified_meta = fs::symlink_metadata(directory).map_err(|error| LeviError::Io {
        path: directory.to_path_buf(),
        source: error,
    })?;
    if verified_meta.file_type().is_symlink()
        || !verified_meta.is_dir()
        || verified_meta.uid() != expected_uid
        || (verified_meta.mode() & GROUP_AND_OTHER_MASK) != 0
    {
        return Err(LeviError::LocalIpc(format!(
            "socket parent '{}' failed owner-only 0700 verification",
            directory.display()
        )));
    }
    Ok(())
}

fn verify_socket_target_before_connect(socket_path: &Path, expected_uid: u32) -> Result<()> {
    validate_socket_path_length(socket_path)?;
    let socket_meta = fs::symlink_metadata(socket_path).map_err(|error| {
        LeviError::LocalIpc(format!(
            "cannot inspect local socket '{}': {error}",
            socket_path.display()
        ))
    })?;
    if socket_meta.file_type().is_symlink() {
        return Err(LeviError::LocalIpc(format!(
            "refusing to connect through symlink at '{}'",
            socket_path.display()
        )));
    }
    if !socket_meta.file_type().is_socket() {
        return Err(LeviError::LocalIpc(format!(
            "path '{}' is not a Unix domain socket",
            socket_path.display()
        )));
    }
    if socket_meta.uid() != expected_uid {
        return Err(LeviError::LocalIpc(format!(
            "refusing to connect to socket '{}' owned by UID {} (expected {expected_uid})",
            socket_path.display(),
            socket_meta.uid()
        )));
    }
    Ok(())
}

pub(crate) struct UnixIpcServer {
    socket_path: PathBuf,
    listener: UnixListener,
    owner_uid: u32,
}

impl UnixIpcServer {
    pub(crate) fn bind(socket_path: &Path) -> Result<Self> {
        validate_socket_path_length(socket_path)?;
        let owner_uid = rustix::process::geteuid().as_raw();
        let parent_directory = socket_path.parent().ok_or_else(|| {
            LeviError::LocalIpc(format!(
                "socket path '{}' has no parent directory",
                socket_path.display()
            ))
        })?;
        ensure_owner_private_directory(parent_directory, owner_uid)?;

        if let Ok(existing_meta) = fs::symlink_metadata(socket_path) {
            if existing_meta.file_type().is_symlink() {
                return Err(LeviError::LocalIpc(format!(
                    "refusing to bind over symlink at '{}'",
                    socket_path.display()
                )));
            }
            if !existing_meta.file_type().is_socket() {
                return Err(LeviError::LocalIpc(format!(
                    "refusing to overwrite non-socket file at '{}'",
                    socket_path.display()
                )));
            }
            if UnixStream::connect(socket_path).is_ok() {
                return Err(LeviError::LocalIpc(format!(
                    "an active Levi local listener is already bound at '{}'",
                    socket_path.display()
                )));
            }
            fs::remove_file(socket_path).map_err(|error| LeviError::Io {
                path: socket_path.to_path_buf(),
                source: error,
            })?;
        }

        let listener = UnixListener::bind(socket_path).map_err(|error| {
            LeviError::LocalIpc(format!(
                "failed to bind Unix socket '{}': {error}",
                socket_path.display()
            ))
        })?;
        fs::set_permissions(socket_path, Permissions::from_mode(OWNER_SOCKET_MODE)).map_err(
            |error| LeviError::Io {
                path: socket_path.to_path_buf(),
                source: error,
            },
        )?;

        Ok(Self {
            socket_path: socket_path.to_path_buf(),
            listener,
            owner_uid,
        })
    }

    pub(crate) fn set_nonblocking(&self, nonblocking: bool) -> Result<()> {
        self.listener.set_nonblocking(nonblocking).map_err(|error| {
            LeviError::LocalIpc(format!(
                "failed updating Unix listener nonblocking mode: {error}"
            ))
        })
    }

    pub(crate) fn accept_verified(&self) -> Result<(LocalIpcStream, VerifiedPeerIdentity)> {
        let (raw_stream, _peer_address) = self.listener.accept().map_err(|error| {
            LeviError::LocalIpc(format!("failed accepting Unix socket connection: {error}"))
        })?;
        // macOS/BSD accept() inherits O_NONBLOCK from a non-blocking listener;
        // reset accepted streams to blocking mode so reads honor SO_RCVTIMEO.
        raw_stream.set_nonblocking(false).map_err(|error| {
            LeviError::LocalIpc(format!("failed restoring Unix blocking mode: {error}"))
        })?;
        let timeout = Some(Duration::from_secs(LOCAL_IPC_IO_TIMEOUT_SECS));
        raw_stream.set_read_timeout(timeout).map_err(|error| {
            LeviError::LocalIpc(format!("failed setting Unix read timeout: {error}"))
        })?;
        raw_stream.set_write_timeout(timeout).map_err(|error| {
            LeviError::LocalIpc(format!("failed setting Unix write timeout: {error}"))
        })?;

        let wrapped = InterprocessUnixStream::from(raw_stream);
        let peer_creds = wrapped.peer_creds().map_err(|error| {
            LeviError::LocalIpc(format!("kernel peer credential check failed: {error}"))
        })?;
        let peer_euid = peer_creds.euid().ok_or_else(|| {
            LeviError::LocalIpc("OS kernel did not provide peer effective UID".into())
        })?;
        if peer_euid != self.owner_uid {
            return Err(LeviError::LocalIpc(format!(
                "rejected local connection from UID {peer_euid} (only owner UID {} is permitted)",
                self.owner_uid
            )));
        }
        let peer_pid = peer_creds
            .pid()
            .and_then(|raw_pid| u32::try_from(raw_pid).ok());
        let identity = VerifiedPeerIdentity {
            os_user_id: peer_euid.to_string(),
            process_id: peer_pid,
            transport_kind: LocalTransportKind::UnixDomainSocket,
        };
        Ok((
            LocalIpcStream::from_unix(UnixIpcStream { stream: wrapped }),
            identity,
        ))
    }
}

impl Drop for UnixIpcServer {
    fn drop(&mut self) {
        if let Ok(meta) = fs::symlink_metadata(&self.socket_path)
            && meta.file_type().is_socket()
        {
            let _ = fs::remove_file(&self.socket_path);
        }
    }
}

pub(crate) struct UnixIpcStream {
    stream: InterprocessUnixStream,
}

impl UnixIpcStream {
    pub(crate) fn connect(socket_path: &Path, timeout: Duration) -> Result<Self> {
        let owner_uid = rustix::process::geteuid().as_raw();
        verify_socket_target_before_connect(socket_path, owner_uid)?;
        let raw_stream = UnixStream::connect(socket_path).map_err(|error| {
            LeviError::LocalIpc(format!(
                "failed connecting to Unix socket '{}': {error}",
                socket_path.display()
            ))
        })?;
        raw_stream
            .set_read_timeout(Some(timeout))
            .map_err(|error| {
                LeviError::LocalIpc(format!("failed setting Unix client read timeout: {error}"))
            })?;
        raw_stream
            .set_write_timeout(Some(timeout))
            .map_err(|error| {
                LeviError::LocalIpc(format!("failed setting Unix client write timeout: {error}"))
            })?;
        Ok(Self {
            stream: InterprocessUnixStream::from(raw_stream),
        })
    }
}

impl Read for UnixIpcStream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.stream.read(buffer)
    }
}

impl Write for UnixIpcStream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.stream.write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}
