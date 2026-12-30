//! Raw TCP printing, the port 9100 way.
//!
//! The connection is not encrypted and the printer asks for no password: use
//! it only on a network you trust.

use std::io::{ErrorKind, Read, Write};
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::thread;
use std::time::Duration;

/// The port receipt printers listen on.
pub const DEFAULT_PORT: u16 = 9100;

const ATTEMPTS: u32 = 3;
const RETRY_AFTER: Duration = Duration::from_millis(300);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(4);
/// How long the printer may take no data at all (cover open, out of paper).
const STALL_TIMEOUT: Duration = Duration::from_secs(20);
/// How long to go on reading the printer's status after the last byte.
const LAST_STATUS: Duration = Duration::from_millis(200);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum NetworkError {
    /// No printer answered at this address. Nothing was printed.
    #[error("the printer could not be reached: {0}")]
    Unreachable(String),
    /// The printer stopped taking data. Part of the job may be on paper.
    #[error("the printer stopped taking data")]
    Timeout,
    /// The connection broke. Part of the job may be on paper.
    #[error("the connection to the printer broke: {0}")]
    Io(String),
}

impl NetworkError {
    /// The stable reason code: `unreachable`, `timeout` or `io`.
    pub fn reason(&self) -> &'static str {
        match self {
            NetworkError::Unreachable(_) => "unreachable",
            NetworkError::Timeout => "timeout",
            NetworkError::Io(_) => "io",
        }
    }
}

/// Send `bytes`, unchanged, to the printer at `host`. Blocks until it has
/// taken them all.
///
/// Connecting is tried three times, because a printer finishing another job
/// can refuse the first. The data is written once, so nothing prints twice.
pub fn send(host: &str, port: u16, bytes: &[u8]) -> Result<(), NetworkError> {
    let mut stream = connect(host, port)?;
    let io = |e: std::io::Error| NetworkError::Io(e.to_string());
    stream.set_write_timeout(Some(STALL_TIMEOUT)).map_err(io)?;
    // Star printers keep sending status. If nobody reads it, they stop taking
    // data and the job never prints, so read and drop it while writing.
    let mut status = stream.try_clone().map_err(io)?;
    let reader = thread::spawn(move || {
        let mut buffer = [0u8; 512];
        while matches!(status.read(&mut buffer), Ok(n) if n > 0) {}
    });
    let written = stream
        .write_all(bytes)
        .and_then(|()| stream.flush())
        .map_err(|e| match e.kind() {
            ErrorKind::TimedOut | ErrorKind::WouldBlock => NetworkError::Timeout,
            _ => NetworkError::Io(e.to_string()),
        });
    if written.is_ok() {
        // Say that was all, then give trailing status a moment to arrive:
        // closing with unread data can make the printer drop the job.
        let _ = stream.shutdown(Shutdown::Write);
        let mut waited = Duration::ZERO;
        while !reader.is_finished() && waited < LAST_STATUS {
            thread::sleep(Duration::from_millis(10));
            waited += Duration::from_millis(10);
        }
    }
    let _ = stream.shutdown(Shutdown::Both);
    let _ = reader.join();
    written
}

fn connect(host: &str, port: u16) -> Result<TcpStream, NetworkError> {
    let mut why = format!("{host} has no address");
    for attempt in 0..ATTEMPTS {
        if attempt > 0 {
            thread::sleep(RETRY_AFTER);
        }
        let addresses = match (host, port).to_socket_addrs() {
            Ok(found) => found,
            Err(e) => {
                why = e.to_string();
                continue;
            }
        };
        for address in addresses {
            match TcpStream::connect_timeout(&address, CONNECT_TIMEOUT) {
                Ok(stream) => return Ok(stream),
                Err(e) => why = e.to_string(),
            }
        }
    }
    Err(NetworkError::Unreachable(why))
}
