//! Raw TCP printing, the port 9100 way.
//!
//! The connection is not encrypted and the printer asks for no password: use
//! it only on a network you trust.

use std::io::{ErrorKind, Read, Write};
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::thread;
use std::time::{Duration, Instant};

/// The port receipt printers listen on.
pub const DEFAULT_PORT: u16 = 9100;

const ATTEMPTS: u32 = 3;
const RETRY_AFTER: Duration = Duration::from_millis(300);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(4);
/// How long the printer may take no data at all (cover open, out of paper).
const STALL_TIMEOUT: Duration = Duration::from_secs(20);
/// After the last byte, the printer's status is read until it has been quiet
/// this long,
const QUIET: Duration = Duration::from_millis(200);
/// or this long in all.
const LAST_STATUS: Duration = Duration::from_secs(5);
/// How much to hand over at a time. Windows takes a block of any size at once,
/// before the printer has any of it, and a cut connection would go unseen.
const PIECE: usize = 16 * 1024;
/// How long to wait before trying a busy connection again.
const PAUSE: Duration = Duration::from_millis(5);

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

/// Send `bytes`, unchanged, to the printer at `host`.
///
/// `Ok` means the whole job was handed to the connection. The last of it may
/// still be on its way, and a printer that does not know the commands prints
/// nothing and does not say so.
///
/// Connecting is tried three times, because a printer finishing another job
/// can refuse the first. The data is written once, so nothing prints twice.
pub fn send(host: &str, port: u16, bytes: &[u8]) -> Result<(), NetworkError> {
    let mut stream = connect(host, port)?;
    // One thread that never blocks. Closing a socket does not wake a read that
    // is waiting in another thread on Windows, so a second thread could wait
    // for as long as the printer keeps the connection open.
    stream
        .set_nonblocking(true)
        .map_err(|e| NetworkError::Io(e.to_string()))?;
    let mut left = bytes;
    let mut moved = Instant::now();
    while !left.is_empty() {
        // Star printers keep sending status. If nobody reads it, they stop
        // taking data and the job never prints, so read and drop it.
        drop_status(&mut stream);
        match stream.write(&left[..left.len().min(PIECE)]) {
            Ok(0) => return Err(NetworkError::Io("the connection closed".into())),
            Ok(n) => {
                left = &left[n..];
                moved = Instant::now();
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                if moved.elapsed() >= STALL_TIMEOUT {
                    return Err(NetworkError::Timeout);
                }
                // Status may be what the printer is waiting to get rid of.
                if !matches!(drop_status(&mut stream), Status::Heard) {
                    thread::sleep(PAUSE);
                }
            }
            Err(e) => return Err(NetworkError::Io(e.to_string())),
        }
    }
    // Say that was all, then give trailing status a moment to arrive: closing
    // with unread data can make the printer drop the job.
    let _ = stream.shutdown(Shutdown::Write);
    let sent = Instant::now();
    let mut heard = sent;
    while heard.elapsed() < QUIET && sent.elapsed() < LAST_STATUS {
        match drop_status(&mut stream) {
            Status::Closed => break,
            Status::Heard => heard = Instant::now(),
            Status::Quiet => thread::sleep(PAUSE),
        }
    }
    Ok(())
}

enum Status {
    Heard,
    Quiet,
    Closed,
}

/// Read and drop one piece of what the printer has said.
fn drop_status(stream: &mut TcpStream) -> Status {
    match stream.read(&mut [0u8; 16 * 1024]) {
        Ok(0) => Status::Closed,
        Ok(_) => Status::Heard,
        Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {
            Status::Quiet
        }
        Err(_) => Status::Closed,
    }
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
