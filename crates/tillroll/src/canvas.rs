/// A one bit image: rows packed with the leftmost dot in the high bit, 1 is
/// black.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bitmap {
    width: u32,
    bytes: Vec<u8>,
}

impl Bitmap {
    /// An image from packed rows; `None` when `bytes` is not whole rows of
    /// `width` dots or the width is 0 or over 65,535.
    pub fn from_packed(width: u32, bytes: Vec<u8>) -> Option<Self> {
        let row = (width as usize).div_ceil(8);
        ((1..=u16::MAX as u32).contains(&width) && bytes.len().is_multiple_of(row))
            .then_some(Bitmap { width, bytes })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        (self.bytes.len() / self.row_bytes()) as u32
    }

    /// Bytes in one packed row.
    pub fn row_bytes(&self) -> usize {
        (self.width as usize).div_ceil(8)
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Whether the dot at (`x`, `y`) is black; `false` outside the image.
    pub fn is_black(&self, x: u32, y: u32) -> bool {
        x < self.width
            && y < self.height()
            && self.bytes[y as usize * self.row_bytes() + x as usize / 8] & (0x80 >> (x % 8)) != 0
    }
}

/// One byte of ink per dot, growing downwards as it is drawn on.
pub(crate) struct Canvas {
    w: usize,
    px: Vec<u8>,
}

impl Canvas {
    pub fn new(w: usize) -> Self {
        Canvas { w, px: Vec::new() }
    }

    pub fn grow_to(&mut self, rows: usize) {
        if rows * self.w > self.px.len() {
            self.px.resize(rows * self.w, 0);
        }
    }

    /// Keep the darker ink at (x, y). Off the paper is dropped.
    pub fn cover(&mut self, x: i32, y: i32, ink: u8) {
        if ink == 0 || x < 0 || y < 0 || x as usize >= self.w {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        self.grow_to(y + 1);
        let dot = &mut self.px[y * self.w + x];
        *dot = ink.max(*dot);
    }

    pub fn fill(&mut self, x0: i32, y0: i32, w: i32, h: i32) {
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                self.cover(x, y, 255);
            }
        }
    }

    pub fn into_bitmap(self) -> Bitmap {
        let row = self.w.div_ceil(8);
        let height = self.px.len() / self.w;
        let mut bytes = vec![0u8; row * height];
        for (i, _) in self.px.iter().enumerate().filter(|(_, ink)| **ink >= 128) {
            let (x, y) = (i % self.w, i / self.w);
            bytes[y * row + x / 8] |= 0x80 >> (x % 8);
        }
        Bitmap {
            width: self.w as u32,
            bytes,
        }
    }
}
