use tillroll::*;

#[test]
fn escpos_sends_every_row_in_bands_of_128() {
    let bytes: Vec<u8> = (0..300u32 * 2).map(|i| i as u8).collect();
    let image = Bitmap::from_packed(16, bytes.clone()).unwrap();
    let job = escpos(&image, true);
    let mut at = 2;
    let mut rows: Vec<usize> = Vec::new();
    let mut sent: Vec<u8> = Vec::new();
    while job[at..].starts_with(&[0x1D, b'v', b'0', 0, 2, 0]) {
        let n = u16::from_le_bytes([job[at + 6], job[at + 7]]) as usize;
        sent.extend(&job[at + 8..at + 8 + n * 2]);
        rows.push(n);
        at += 8 + n * 2;
    }
    assert_eq!(rows, [128, 128, 44]);
    assert_eq!(sent, bytes);
    assert_eq!(job[at..], [0x1B, b'd', 5, 0x1D, b'V', 0x41, 5]);
    assert_eq!(escpos(&image, false)[at..], [0x1B, b'd', 5]);
}

#[test]
fn star_job() {
    let image = Bitmap::from_packed(8, vec![0xAA, 0x55]).unwrap();
    assert_eq!(
        star(&image),
        b"\x1b@\x1b*rA\x1b*rP0\0\x1b*rE13\0b\x01\0\xAAb\x01\0\x55\x1b\x0c\x04\x1b*rB"
    );
}

/// The picture an ESC/POS job prints on paper `row` bytes wide, and its blocks.
fn printed(job: &[u8], row: usize) -> (Vec<u8>, usize) {
    let (mut at, mut paper, mut blocks) = (2, Vec::new(), 0);
    while job[at..].starts_with(&[0x1D, b'v', b'0', 0]) {
        let n = |i: usize| u16::from_le_bytes([job[at + i], job[at + i + 1]]) as usize;
        let (bytes, rows) = (n(4), n(6));
        assert!((1..=row).contains(&bytes) && (1..=128).contains(&rows));
        for line in job[at + 8..at + 8 + bytes * rows].chunks(bytes) {
            paper.extend(line);
            paper.resize(paper.len() + row - bytes, 0);
        }
        at += 8 + bytes * rows;
        blocks += 1;
    }
    assert_eq!(job[at..], [0x1B, b'd', 5, 0x1D, b'V', 0x41, 5]);
    (paper, blocks)
}

/// The picture a Star job prints on paper `row` bytes wide.
fn star_printed(job: &[u8], row: usize) -> Vec<u8> {
    let (mut at, mut paper) = (2 + 4 + 6 + 7, Vec::new());
    while job[at] == b'b' {
        let bytes = u16::from_le_bytes([job[at + 1], job[at + 2]]) as usize;
        assert!((1..=row).contains(&bytes));
        paper.extend(&job[at + 3..at + 3 + bytes]);
        paper.resize(paper.len() + row - bytes, 0);
        at += 3 + bytes;
    }
    assert_eq!(job[at..], *b"\x1b\x0c\x04\x1b*rB");
    paper
}

#[test]
fn a_trimmed_job_prints_the_same_picture_in_fewer_bytes() {
    // Lines of many widths with blank rows between, over several bands.
    let row = 72;
    let rows = 619;
    let mut bytes = vec![0u8; row * rows];
    for y in (0..rows).filter(|y| y % 40 < 26) {
        let ink = [72, 20, 1, 45, 33][y / 40 % 5];
        bytes[y * row..y * row + ink].fill(0x81);
    }
    let image = Bitmap::from_packed(576, bytes.clone()).unwrap();
    let (plain, trimmed) = (escpos(&image, true), escpos_trimmed(&image, true));
    assert_eq!(printed(&plain, row), (bytes.clone(), 5));
    let (paper, blocks) = printed(&trimmed, row);
    assert_eq!(paper, bytes);
    assert!(blocks <= 15, "{blocks} blocks");
    assert!(
        trimmed.len() < plain.len() * 7 / 10,
        "{} bytes",
        trimmed.len()
    );

    assert_eq!(star_printed(&star(&image), row), bytes);
    assert_eq!(star_printed(&star_trimmed(&image), row), bytes);
    assert!(star_trimmed(&image).len() < star(&image).len() * 7 / 10);
}

#[test]
fn trimming_never_makes_a_job_bigger() {
    for (width, bytes) in [
        (8, vec![]),
        (8, vec![0; 300]),
        (16, vec![0xFF; 600]),
        (9, vec![0, 0x80, 0x80, 0]),
    ] {
        let image = Bitmap::from_packed(width, bytes.clone()).unwrap();
        let row = image.row_bytes();
        let trimmed = escpos_trimmed(&image, true);
        assert!(trimmed.len() <= escpos(&image, true).len());
        assert_eq!(printed(&trimmed, row).0, bytes);
        assert!(star_trimmed(&image).len() <= star(&image).len());
        assert_eq!(star_printed(&star_trimmed(&image), row), bytes);
    }
}

#[test]
fn drawer() {
    assert_eq!(open_drawer(Language::EscPos), [0x1B, b'p', 0, 0x19, 0xFA]);
    assert_eq!(open_drawer(Language::Star), [0x07]);
}

#[test]
fn a_bitmap_is_whole_rows() {
    assert!(Bitmap::from_packed(9, vec![0; 4]).is_some());
    assert!(Bitmap::from_packed(9, vec![0; 3]).is_none());
    assert!(Bitmap::from_packed(0, vec![]).is_none());
    assert_eq!(Bitmap::from_packed(8, vec![]).unwrap().height(), 0);
}
