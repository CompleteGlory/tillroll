use crate::Bitmap;

const ESC: u8 = 0x1B;
const GS: u8 = 0x1D;

/// Rows in one `GS v 0` block. Small portable printers drop a tall image sent
/// as one block; in bands, each prints before the next arrives.
const BAND_ROWS: usize = 128;

/// The commands a printer understands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    /// Epson and nearly every other receipt printer.
    EscPos,
    /// Star's own graphic mode (the TSP100 family).
    Star,
}

/// An ESC/POS job that prints `image`, feeds it clear of the tear bar and,
/// with `cut`, cuts the paper. Blank rows are sent as they are: some portable
/// printers ignore feed commands and would close the gaps.
pub fn escpos(image: &Bitmap, cut: bool) -> Vec<u8> {
    let row = image.row_bytes();
    let mut job = Vec::with_capacity(image.bytes().len() + 64);
    job.extend([ESC, b'@']);
    for band in image.bytes().chunks(row * BAND_ROWS) {
        let rows = band.len() / row;
        job.extend([GS, b'v', b'0', 0]);
        job.extend((row as u16).to_le_bytes());
        job.extend((rows as u16).to_le_bytes());
        job.extend(band);
    }
    job.extend([ESC, b'd', 5]);
    if cut {
        job.extend([GS, b'V', 0x41, 5]);
    }
    job
}

/// A Star graphic mode job that prints `image` and always cuts.
pub fn star(image: &Bitmap) -> Vec<u8> {
    let row = image.row_bytes();
    let mut job = Vec::with_capacity(image.bytes().len() + image.height() as usize * 3 + 32);
    job.extend([ESC, b'@']);
    job.extend(b"\x1b*rA"); // enter raster mode
    job.extend(b"\x1b*rP0\0"); // continuous page
    job.extend(b"\x1b*rE13\0"); // end of job: feed and partial cut
    for line in image.bytes().chunks(row) {
        job.push(b'b');
        job.extend((row as u16).to_le_bytes());
        job.extend(line);
    }
    job.extend([ESC, 0x0C, 0x04]); // print and run the end of job
    job.extend(b"\x1b*rB"); // leave raster mode
    job
}

/// The command that opens a cash drawer plugged into the printer.
pub fn open_drawer(language: Language) -> Vec<u8> {
    match language {
        Language::EscPos => vec![ESC, b'p', 0, 0x19, 0xFA],
        Language::Star => vec![0x07],
    }
}
