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
