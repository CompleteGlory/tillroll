use crate::Bitmap;

const ESC: u8 = 0x1B;
const GS: u8 = 0x1D;

/// Rows in one `GS v 0` block. Small portable printers drop a tall image sent
/// as one block; in bands, each prints before the next arrives.
const BAND_ROWS: usize = 128;

/// What one more block must save, in bytes, before a trimmed job is split again.
/// Some printers pause or leave a gap after every block.
const BLOCK_COST: usize = 1000;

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
    let rows = image.height() as usize;
    let bands = (0..rows).step_by(BAND_ROWS).map(|start| Band {
        rows: BAND_ROWS.min(rows - start),
        bytes: image.row_bytes(),
    });
    escpos_bands(image, bands, cut)
}

/// The same print as [`escpos`] in fewer bytes: the white to the right of the
/// ink is left out. For slow links such as Bluetooth.
///
/// It sends a few more image blocks, each only as wide as its ink. Most
/// printers should print it the same, but some leave a gap after every block,
/// so try it on the printer first.
pub fn escpos_trimmed(image: &Bitmap, cut: bool) -> Vec<u8> {
    escpos_bands(image, trimmed_bands(&ink_widths(image)), cut)
}

/// Rows sent as one block, and how many bytes of each row are sent.
#[derive(Clone, Copy)]
struct Band {
    rows: usize,
    bytes: usize,
}

fn escpos_bands(image: &Bitmap, bands: impl IntoIterator<Item = Band>, cut: bool) -> Vec<u8> {
    let mut lines = image.bytes().chunks(image.row_bytes());
    let mut job = vec![ESC, b'@'];
    for band in bands {
        job.extend([GS, b'v', b'0', 0]);
        job.extend((band.bytes as u16).to_le_bytes());
        job.extend((band.rows as u16).to_le_bytes());
        for line in lines.by_ref().take(band.rows) {
            job.extend(&line[..band.bytes]);
        }
    }
    job.extend([ESC, b'd', 5]);
    if cut {
        job.extend([GS, b'V', 0x41, 5]);
    }
    job
}

/// How many bytes of each row reach its last black dot. A blank row still sends
/// one, as a block cannot be empty.
fn ink_widths(image: &Bitmap) -> Vec<usize> {
    image
        .bytes()
        .chunks(image.row_bytes())
        .map(|line| {
            line.iter()
                .rposition(|byte| *byte != 0)
                .map_or(1, |last| last + 1)
        })
        .collect()
}

/// The split into bands that sends the least, counting [`BLOCK_COST`] for each.
fn trimmed_bands(widths: &[usize]) -> Vec<Band> {
    // For the rows before each one: the lowest cost, and the last band in it.
    let mut best = vec![(0, Band { rows: 0, bytes: 0 })];
    for end in 1..=widths.len() {
        let mut bytes = 0;
        let mut lowest = (usize::MAX, Band { rows: 0, bytes: 0 });
        for rows in 1..=BAND_ROWS.min(end) {
            bytes = bytes.max(widths[end - rows]);
            let cost = best[end - rows].0 + rows * bytes + BLOCK_COST;
            if cost < lowest.0 {
                lowest = (cost, Band { rows, bytes });
            }
        }
        best.push(lowest);
    }
    let mut bands = Vec::new();
    let mut end = widths.len();
    while end > 0 {
        let band = best[end].1;
        bands.push(band);
        end -= band.rows;
    }
    bands.reverse();
    bands
}

/// A Star graphic mode job that prints `image` and always cuts.
pub fn star(image: &Bitmap) -> Vec<u8> {
    star_rows(image, |_| image.row_bytes())
}

/// The same print as [`star`] in fewer bytes: each row stops at its last black
/// dot. Not tried on a real Star yet, so try it on the printer first.
pub fn star_trimmed(image: &Bitmap) -> Vec<u8> {
    let widths = ink_widths(image);
    star_rows(image, |row| widths[row])
}

fn star_rows(image: &Bitmap, bytes_of: impl Fn(usize) -> usize) -> Vec<u8> {
    let mut job = Vec::new();
    job.extend([ESC, b'@']);
    job.extend(b"\x1b*rA"); // enter raster mode
    job.extend(b"\x1b*rP0\0"); // continuous page
    job.extend(b"\x1b*rE13\0"); // end of job: feed and partial cut
    for (row, line) in image.bytes().chunks(image.row_bytes()).enumerate() {
        let bytes = bytes_of(row);
        job.push(b'b');
        job.extend((bytes as u16).to_le_bytes());
        job.extend(&line[..bytes]);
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
