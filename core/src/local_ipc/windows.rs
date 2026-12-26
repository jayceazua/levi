//! Hardened Windows Named Pipe transport (`\\.\pipe\levi-...`).
//!
//! Security invariants enforced without a single `unsafe` block:
//! 1. `FILE_FLAG_FIRST_PIPE_INSTANCE` is enabled automatically by `interprocess`
//!    on listener creation, preventing local pipe-squatting attacks.
//! 2. `accept_remote(false)` enables `PIPE_REJECT_REMOTE_CLIENTS`, blocking all
//!    SMB / network connections at the Windows kernel layer.
//! 3. A protected owner-only SDDL DACL (`D:P(A;;GA;;;OW)(A;;GA;;;SY)`) restricts
//!    pipe handle access exclusively to the current Windows user SID and `SYSTEM`.
//! 4. Accepted connections record the kernel-verified client PID via
//!    `GetNamedPipeClientProcessId` (`stream.client_process_id()`).

use std::io::{self, Read, Write};

use interprocess::os::windows::named_pipe::{
    DuplexPipeStream, PipeListener, PipeListenerOptions, pipe_mode,
};
use interprocess::os::windows::security_descriptor::SecurityDescriptor;
use widestring::U16CString;

use crate::error::{LeviError, Result};

use super::{LocalIpcStream, LocalTransportKind, VerifiedPeerIdentity, validate_windows_pipe_name};

/// Protected Windows SDDL DACL granting Generic All strictly to Owner Rights (`OW`)
/// and Local System (`SY`), blocking all other local user accounts.
const WINDOWS_OWNER_ONLY_SDDL: &str = "D:P(A;;GA;;;OW)(A;;GA;;;SY)";

fn build_pipe_path(pipe_name: &str) -> Result<String> {
    validate_windows_pipe_name(pipe_name)?;
    Ok(format!(r"\\.\pipe\{pipe_name}"))
}

fn build_owner_only_security_descriptor() -> Result<SecurityDescriptor> {
    let wide_sddl = U16CString::from_str(WINDOWS_OWNER_ONLY_SDDL).map_err(|error| {
        LeviError::LocalIpc(format!("failed encoding Windows SDDL string: {error}"))
    })?;
    SecurityDescriptor::deserialize(&wide_sddl).map_err(|error| {
        LeviError::LocalIpc(format!(
            "failed constructing owner-only Windows SecurityDescriptor: {error}"
        ))
    })
}

pub(crate) struct WindowsIpcServer {
    listener: PipeListener<pipe_mode::Bytes, pipe_mode::Bytes>,
}

impl WindowsIpcServer {
    pub(crate) fn bind(pipe_name: &str) -> Result<Self> {
        let full_path = build_pipe_path(pipe_name)?;
        let security_descriptor = build_owner_only_security_descriptor()?;
        let listener = PipeListenerOptions::new()
            .path(full_path)
            .accept_remote(false)
            .security_descriptor(Some(security_descriptor))
            .create_duplex::<pipe_mode::Bytes>()
            .map_err(|error| {
                LeviError::LocalIpc(format!(
                    "failed creating hardened Windows named pipe '{pipe_name}': {error}"
                ))
            })?;
        Ok(Self { listener })
    }

    pub(crate) fn set_nonblocking(&self, nonblocking: bool) -> Result<()> {
        self.listener.set_nonblocking(nonblocking).map_err(|error| {
            LeviError::LocalIpc(format!(
                "failed updating Windows named pipe nonblocking mode: {error}"
            ))
        })
    }

    pub(crate) fn accept_verified(&self) -> Result<(LocalIpcStream, VerifiedPeerIdentity)> {
        let pipe_stream = self.listener.accept().map_err(|error| {
            LeviError::LocalIpc(format!(
                "failed accepting Windows named pipe connection: {error}"
            ))
        })?;
        let process_id = pipe_stream.client_process_id().ok();
        let identity = VerifiedPeerIdentity {
            os_user_id: "windows_current_owner".into(),
            process_id,
            transport_kind: LocalTransportKind::WindowsNamedPipe,
        };
        Ok((
            LocalIpcStream::from_windows(WindowsIpcStream {
                stream: pipe_stream,
            }),
            identity,
        ))
    }
}

pub(crate) struct WindowsIpcStream {
    stream: DuplexPipeStream<pipe_mode::Bytes>,
}

impl WindowsIpcStream {
    pub(crate) fn connect(pipe_name: &str) -> Result<Self> {
        let full_path = build_pipe_path(pipe_name)?;
        let stream =
            DuplexPipeStream::<pipe_mode::Bytes>::connect_by_path(full_path).map_err(|error| {
                LeviError::LocalIpc(format!(
                    "failed connecting to Windows named pipe '{pipe_name}': {error}"
                ))
            })?;
        Ok(Self { stream })
    }
}

impl Read for WindowsIpcStream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.stream.read(buffer)
    }
}

impl Write for WindowsIpcStream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.stream.write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}
