//! Cross-platform I/O descriptors and traits.

#[cfg(unix)]
pub(crate) type RawFd = std::os::fd::RawFd;

#[cfg(unix)]
pub use std::os::fd::AsRawFd;

#[cfg(windows)]
pub(crate) type RawFd = std::os::windows::io::RawSocket;

#[cfg(windows)]
use std::os::windows::io::{AsRawHandle, AsRawSocket};

/// Cross-platform abstraction for extracting a raw descriptor/socket.
#[cfg(windows)]
#[allow(dead_code)]
pub trait AsRawFd {
    /// Extracts the raw socket/file descriptor.
    fn as_raw_fd(&self) -> RawFd;
}

#[cfg(windows)]
impl<T: AsRawSocket> AsRawFd for T {
    fn as_raw_fd(&self) -> RawFd {
        self.as_raw_socket()
    }
}

/// Yokio-local trait for types that can provide a pollable descriptor on Windows.
/// Implemented per-type (not via blanket impl) to avoid coherence conflicts with
/// `File`, which could theoretically implement `AsRawSocket` in a future
/// `windows-sys` release.
#[cfg(windows)]
pub(crate) trait AsRawSource {
    fn raw_source(&self) -> RawFd;
}

#[cfg(windows)]
impl AsRawSource for std::net::TcpStream {
    fn raw_source(&self) -> RawFd {
        self.as_raw_socket() as RawFd
    }
}

#[cfg(windows)]
impl AsRawSource for std::net::TcpListener {
    fn raw_source(&self) -> RawFd {
        self.as_raw_socket() as RawFd
    }
}

#[cfg(windows)]
impl AsRawSource for std::net::UdpSocket {
    fn raw_source(&self) -> RawFd {
        self.as_raw_socket() as RawFd
    }
}

#[cfg(windows)]
impl AsRawSource for std::fs::File {
    fn raw_source(&self) -> RawFd {
        self.as_raw_handle() as RawFd
    }
}
