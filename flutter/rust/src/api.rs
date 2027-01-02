//! What the Dart half calls. Plain functions run on a background thread; the
//! ones marked `sync` are quick.
use std::sync::Mutex;

use flutter_rust_bridge::frb;
use tillroll::{Align, Bitmap, Block, Direction, Language, Paper, TextStyle};
use tillroll_usb::SendOptions;

pub struct Failure {
    /// A stable word, the same as in the Rust crates.
    pub reason: String,
    pub detail: String,
}

fn failure(reason: &str, detail: impl ToString) -> Failure {
    Failure {
        reason: reason.into(),
        detail: detail.to_string(),
    }
}

pub struct UsbDevice {
    pub id: String,
    pub name: String,
    pub serial: bool,
    pub needs_permission: bool,
}

pub fn usb_list() -> Vec<UsbDevice> {
    tillroll_usb::list()
        .into_iter()
        .map(|p| UsbDevice {
            serial: p.id.kind == tillroll_usb::Kind::Serial,
            id: p.id.encode(),
            name: p.name,
            needs_permission: p.needs_permission,
        })
        .collect()
}

pub fn usb_send(
    id: String,
    bytes: Vec<u8>,
    baud: Option<u32>,
    strict: bool,
) -> Result<(), Failure> {
    tillroll_usb::send(&id, &bytes, SendOptions { baud, strict })
        .map_err(|e| failure(e.reason(), e))
}

pub fn network_send(host: String, port: u16, bytes: Vec<u8>) -> Result<(), Failure> {
    tillroll::network::send(&host, port, &bytes).map_err(|e| failure(e.reason(), e))
}

/// Loaded fonts, kept between receipts.
#[frb(opaque)]
pub struct FontSet(Mutex<tillroll::Fonts>);

/// The built in Cairo when `files` is empty.
pub fn load_fonts(files: Vec<Vec<u8>>) -> Result<FontSet, Failure> {
    let fonts = if files.is_empty() {
        tillroll::Fonts::cairo()
    } else {
        tillroll::Fonts::new(files).map_err(|e| failure("bad_font", e))?
    };
    Ok(FontSet(Mutex::new(fonts)))
}

pub enum BlockKind {
    Text,
    Row,
    Rule,
    Gap,
    Boxed,
    Image,
    TextPicture,
    Qr,
}

pub enum Side {
    Start,
    Center,
    CenterBlock,
    End,
}

/// One block with every kind's fields; the kind says which are read.
pub struct BlockData {
    pub kind: BlockKind,
    pub text: String,
    pub value: String,
    pub size: f32,
    pub bold: bool,
    pub side: Side,
    pub indent: u16,
    pub file: Vec<u8>,
    /// Image width, the height of a gap, or the letter size of a text picture.
    pub a: u16,
    /// Image or text picture height, or the dots to a QR square.
    pub b: u16,
}

pub struct Drawing {
    pub width: u32,
    pub height: u32,
    pub bytes: Vec<u8>,
    pub missing: Vec<String>,
}

pub fn draw(
    blocks: Vec<BlockData>,
    width: u32,
    rtl: bool,
    font: Option<String>,
    fonts: &FontSet,
) -> Result<Drawing, Failure> {
    let blocks: Vec<Block> = blocks.into_iter().map(block).collect();
    let mut paper = Paper::new(width);
    paper.font = font;
    if rtl {
        paper.direction = Direction::RightToLeft;
    }
    // A panic while drawing leaves nothing half done that matters here.
    let mut fonts = fonts.0.lock().unwrap_or_else(|e| e.into_inner());
    let drawn =
        tillroll::render(&blocks, &paper, &mut fonts).map_err(|e| failure("bad_receipt", e))?;
    Ok(Drawing {
        width: drawn.bitmap.width(),
        height: drawn.bitmap.height(),
        bytes: drawn.bitmap.bytes().to_vec(),
        missing: drawn.missing,
    })
}

fn block(b: BlockData) -> Block {
    let style = TextStyle {
        size: b.size,
        bold: b.bold,
        align: match b.side {
            Side::Start => Align::Start,
            Side::Center => Align::Center,
            Side::CenterBlock => Align::CenterBlock,
            Side::End => Align::End,
        },
        indent: b.indent,
    };
    match b.kind {
        BlockKind::Text => Block::text(b.text, style),
        BlockKind::Row => Block::row(b.text, b.value, style),
        BlockKind::Rule => Block::Rule,
        BlockKind::Gap => Block::Gap(b.a),
        BlockKind::Boxed => Block::boxed(b.text, style),
        BlockKind::Image => Block::Image {
            file: b.file,
            max_width: b.a,
            max_height: b.b,
        },
        BlockKind::TextPicture => Block::TextPicture {
            file: b.file,
            letter: b.a.min(255) as u8,
            max_height: b.b,
        },
        BlockKind::Qr => Block::Qr {
            text: b.text,
            module: b.b.min(255) as u8,
        },
    }
}

/// A picture as lines of plain characters.
pub fn text_picture(file: Vec<u8>, columns: u16) -> Result<String, Failure> {
    tillroll::text_picture(&file, columns)
        .ok_or_else(|| failure("bad_receipt", "the image could not be read"))
}

/// The print job for a drawing; `trim` leaves out the white on the right.
pub fn job(
    width: u32,
    bytes: Vec<u8>,
    star: bool,
    cut: bool,
    trim: bool,
) -> Result<Vec<u8>, Failure> {
    let image = Bitmap::from_packed(width, bytes)
        .ok_or_else(|| failure("bad_receipt", "the image is not whole rows"))?;
    Ok(match (star, trim) {
        (true, true) => tillroll::star_trimmed(&image),
        (true, false) => tillroll::star(&image),
        (false, true) => tillroll::escpos_trimmed(&image, cut),
        (false, false) => tillroll::escpos(&image, cut),
    })
}

#[frb(sync)]
pub fn drawer(star: bool) -> Vec<u8> {
    tillroll::open_drawer(if star {
        Language::Star
    } else {
        Language::EscPos
    })
}
