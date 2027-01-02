//! Draw a receipt as an image and turn it into a print job.
//!
//! Receipt printers disagree about Arabic: some have no Arabic letters, others
//! print them unjoined or in the wrong order. This crate draws every line
//! itself, with joined letters and right to left order, so any printer that
//! can print an image prints it correctly.
//!
//! ```
//! # #[cfg(feature = "cairo")] {
//! use tillroll::{escpos, render, Block, Fonts, Paper, TextStyle};
//!
//! let mut fonts = Fonts::cairo();
//! let blocks = [
//!     Block::text("مقهى النيل", TextStyle::new(40.0).bold().centered()),
//!     Block::Rule,
//!     Block::row("قهوة تركي", "55.00", TextStyle::new(29.0)),
//! ];
//! let drawn = render(&blocks, &Paper::mm80().rtl(), &mut fonts).unwrap();
//! assert!(drawn.missing.is_empty());
//! let job: Vec<u8> = escpos(&drawn.bitmap, true);
//! # assert!(!job.is_empty()); }
//! ```

mod canvas;
mod command;
mod fonts;
#[cfg(feature = "network")]
pub mod network;
mod receipt;
mod render;
mod text_art;

pub use canvas::Bitmap;
pub use command::{escpos, escpos_trimmed, open_drawer, star, star_trimmed, Language};
pub use fonts::{FontError, Fonts};
pub use receipt::{Align, Block, Direction, Paper, TextStyle};
pub use render::{render, RenderError, Rendered};
pub use text_art::text_picture;
