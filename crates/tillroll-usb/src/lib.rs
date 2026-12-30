//! USB receipt printers on Windows, macOS and Linux: list what is on a USB
//! cable and write a finished print job to one, unchanged.
//!
//! Three device kinds on every desktop platform (plus the Windows spooler):
//! - [`Kind::Printer`]: a USB printer-class interface (class 7) with a bulk OUT
//!   endpoint. Most Epson / Xprinter / Rongta heads.
//! - [`Kind::Vendor`]: a vendor-specific interface (class 0xFF) with a bulk OUT
//!   endpoint. Some Xprinter / clone boards.
//! - [`Kind::Serial`]: a USB-serial bridge (CH340/CH341, CP210x, FTDI, PL2303)
//!   reached as a serial port at a baud rate.
//! - [`Kind::Queue`]: Windows only, an installed printer queue printed RAW
//!   through the spooler (a printer only reachable through its vendor driver).
//!
//! A printer is saved by its [`PrinterId`] (platform, kind, vendor/product id,
//! serial when readable, and the OS path as a hint) and found again by
//! [`model::refind`] on every send, so a replug or a reboot that moves it to
//! another port or path still prints.
//!
//! Every write goes out in chunks of at most [`MAX_CHUNK`] bytes, each with
//! [`WRITE_TIMEOUT`]; a failed or short write is a [`PrintError`] with a plain
//! [`PrintError::reason`] an app can act on.

pub mod model;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod serial_unix;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod usbdev;
#[cfg(windows)]
mod windows;
#[cfg_attr(not(windows), allow(dead_code))]
mod winparse;

#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(target_os = "macos")]
use macos as platform;
#[cfg(windows)]
use windows as platform;
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod unsupported;
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
use unsupported as platform;

use std::time::Duration;

pub use model::{Kind, PrinterId, UsbPrinter};

/// Largest single write (one bulk OUT transfer / one WriteFile). 16 KiB is the
/// most every USB host stack takes in one bulk transfer (Android before API 28
/// caps it there too), and a printer's own buffer drains at that pace.
pub const MAX_CHUNK: usize = 16 * 1024;

/// How long one chunk may take before the send gives up as [`PrintError::Timeout`].
/// A receipt's raster bands print in well under this; a printer with its
/// cover open or out of paper stops taking data and hits it.
pub const WRITE_TIMEOUT: Duration = Duration::from_secs(10);

/// The serial speed when none is saved: what most USB-serial thermal heads
/// ship at. See [`BAUD_CHOICES`].
pub const DEFAULT_BAUD: u32 = 9600;

/// The serial speeds worth offering in a settings screen.
pub const BAUD_CHOICES: [u32; 4] = [9600, 19200, 38400, 115200];

/// Why a USB print failed, with a stable [`Self::reason`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PrintError {
    /// The saved printer is not on any USB port now (unplugged or off).
    #[error("the USB printer is not connected")]
    NotFound,
    /// The OS refused to open it (Linux: not in the `lp` / `dialout` group;
    /// macOS: entitlement). `detail` names the path.
    #[error("no permission to use the USB printer: {0}")]
    Permission(String),
    /// Another program or driver holds it (CUPS, the Windows spooler mid-job).
    #[error("the USB printer is busy: {0}")]
    Busy(String),
    /// A chunk took longer than [`WRITE_TIMEOUT`] (cover open, no paper).
    #[error("the USB printer stopped taking data")]
    Timeout,
    /// The device took fewer bytes than were sent.
    #[error("short write: {written} of {total} bytes")]
    ShortWrite { written: usize, total: usize },
    /// Strict mode only: the saved printer cannot be told apart from another
    /// one of the same model ([`SendOptions::strict`]).
    #[error("cannot tell which USB printer this is")]
    Ambiguous,
    /// No USB printing on this platform (Android needs its Java API; iOS has none).
    #[error("USB printing is not supported here")]
    Unsupported,
    /// The saved id does not parse (written by a newer build, or damaged).
    #[error("bad USB printer id")]
    BadId,
    /// Anything else the OS said.
    #[error("USB printer error: {0}")]
    Io(String),
}

impl PrintError {
    /// The stable reason code: `unplugged`, `permission`, `busy`, `timeout`,
    /// `ambiguous` (strict mode only), `unsupported` or `io` (a short write and
    /// a bad id read as `io`).
    pub fn reason(&self) -> &'static str {
        match self {
            PrintError::NotFound => "unplugged",
            PrintError::Permission(_) => "permission",
            PrintError::Busy(_) => "busy",
            PrintError::Timeout => "timeout",
            PrintError::Ambiguous => "ambiguous",
            PrintError::Unsupported => "unsupported",
            PrintError::ShortWrite { .. } | PrintError::BadId | PrintError::Io(_) => "io",
        }
    }
}

/// Whether this platform prints to USB printers through this crate.
pub fn supported() -> bool {
    cfg!(any(target_os = "linux", target_os = "macos", windows))
}

/// The USB printers on this machine now, deduplicated, in a stable order
/// (by name, then id). Never fails: a source that errors (no permission to
/// read descriptors, no spooler) contributes nothing.
pub fn list() -> Vec<UsbPrinter> {
    let mut out = platform::list();
    out.sort_by(|a, b| {
        a.name
            .cmp(&b.name)
            .then_with(|| a.id.encode().cmp(&b.id.encode()))
    });
    out.dedup_by(|a, b| a.id == b.id);
    out
}

/// How [`send`] writes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SendOptions {
    /// The speed of a [`Kind::Serial`] printer (`None` = [`DEFAULT_BAUD`]);
    /// other kinds ignore it.
    pub baud: Option<u32>,
    /// Refuse instead of guessing. By default a saved printer that moved to
    /// another port, with no serial number to know it by, is taken to be the
    /// first connected one of the same model. With two such printers that can
    /// be the wrong one; `strict` returns [`PrintError::Ambiguous`] instead.
    pub strict: bool,
}

/// Write `bytes` to the printer saved as `id` (a [`PrinterId::encode`] string),
/// finding it again first so a replug still prints.
///
/// Blocks until the printer has taken everything. A failed job is never sent
/// again: part of it may already be on paper.
pub fn send(id: &str, bytes: &[u8], options: SendOptions) -> Result<(), PrintError> {
    if !supported() {
        return Err(PrintError::Unsupported);
    }
    let saved = PrinterId::decode(id).ok_or(PrintError::BadId)?;
    let now = platform::list();
    let found = if options.strict {
        model::refind_strict(&saved, &now)?
    } else {
        model::refind(&saved, &now).ok_or(PrintError::NotFound)?
    };
    let baud = options.baud.filter(|b| *b > 0).unwrap_or(DEFAULT_BAUD);
    platform::write(found, bytes, baud)
}
