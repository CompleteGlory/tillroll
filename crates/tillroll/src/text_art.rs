//! Pictures made of letters: every spot of the picture becomes the character
//! whose dots are closest to it in shape and darkness.

use std::io::Cursor;

use image::{DynamicImage, ImageDecoder, ImageReader};

/// Limits on an image file, so a damaged or hostile one cannot use up the
/// memory of a small till.
const MAX_SIDE: u32 = 8192;
const MAX_MEMORY: u64 = 96 * 1024 * 1024;

/// Dots across and down one character.
pub(crate) const LETTER_W: u32 = 4;
pub(crate) const LETTER_H: u32 = 7;
/// Parts of a character compared with the picture, across and down.
const PARTS_X: usize = 2;
const PARTS_Y: usize = 4;
const PARTS: usize = PARTS_X * PARTS_Y;

/// The characters and their dots: one hex digit a row from the top, its high
/// bit on the left. Drawn for this crate, so that their darkness runs evenly
/// from blank to nearly solid.
#[rustfmt::skip]
const LETTERS: [(char, u32); 64] = [
    (' ', 0x0000000), ('.', 0x0000040), (',', 0x0000048), (':', 0x0040040),
    (';', 0x0040048), ('\'', 0x4400000), ('`', 0x8400000), ('"', 0xAA00000),
    ('-', 0x000E000), ('_', 0x000000F), ('=', 0x00E0E00), ('~', 0x0005A00),
    ('+', 0x004E400), ('|', 0x4444444), ('/', 0x1122448), ('\\', 0x8844221),
    ('(', 0x2444442), (')', 0x4222224), ('[', 0x6444446), (']', 0x6222226),
    ('<', 0x0248420), ('>', 0x0842480), ('^', 0x4A00000), ('*', 0x00A4A00),
    ('i', 0x0404440), ('l', 0x0C4444E), ('r', 0x00AC880), ('c', 0x0068860),
    ('v', 0x00AAA40), ('x', 0x00A44A0), ('o', 0x004AA40), ('s', 0x006C2C0),
    ('z', 0x00E24E0), ('u', 0x00AAA60), ('n', 0x00CAAA0), ('L', 0x88888E0),
    ('T', 0xE444440), ('J', 0x2222AC0), ('Y', 0xAA44440), ('F', 0xE8C8880),
    ('E', 0xE8C88E0), ('P', 0xCAAC880), ('V', 0xAAAAA40), ('U', 0xAAAAAE0),
    ('O', 0x4AAAA40), ('D', 0xCAAAAC0), ('K', 0xAACCAA0), ('X', 0xAA44AA0),
    ('H', 0xAAEAAA0), ('A', 0x4AAEAA0), ('b', 0x88CAAC0), ('d', 0x226AA60),
    ('p', 0x00CAAC8), ('q', 0x006AA62), ('$', 0x46C46C4), ('0', 0x69BD960),
    ('G', 0x698B970), ('B', 0xE9E99E0), ('8', 0x6F96F96), ('@', 0x69BBB87),
    ('#', 0x6F66F66), ('N', 0x9DDFBB9), ('M', 0x9FFF999), ('W', 0x999FFF6),
];

/// Turn a PNG, JPEG, WebP or GIF into lines of plain characters, `columns`
/// wide (held between 8 and 1,024). `None` when the file cannot be read.
///
/// Show it in a font whose letters are all one width. Clear parts of the
/// picture stay blank, so cut the background out for the clearest result. To
/// print one, use [`Block::TextPicture`](crate::Block::TextPicture).
pub fn text_picture(file: &[u8], columns: u16) -> Option<String> {
    let columns = u32::from(columns.clamp(8, 1024));
    Some(TextPicture::new(file, columns, 4 * columns)?.to_text())
}

pub(crate) struct TextPicture {
    columns: usize,
    /// Places in [`LETTERS`], row by row.
    letters: Vec<u8>,
}

impl TextPicture {
    /// At most `columns` wide; narrower when it would pass `max_rows`.
    pub fn new(file: &[u8], columns: u32, max_rows: u32) -> Option<Self> {
        let picture = crate::render::trim(open(file)?.to_rgba8());
        let (w, h) = (f64::from(picture.width()), f64::from(picture.height()));
        let rows_per_column = h / w * f64::from(LETTER_W) / f64::from(LETTER_H);
        let columns = f64::from(columns)
            .min(f64::from(max_rows) / rows_per_column)
            .round()
            .max(1.0);
        let rows = (columns * rows_per_column)
            .round()
            .clamp(1.0, f64::from(max_rows.max(1)));
        let (columns, rows) = (columns as usize, rows as usize);

        // Brightness on white paper, and how solid each dot is.
        let flat = image::GrayAlphaImage::from_fn(picture.width(), picture.height(), |x, y| {
            let [r, g, b, a] = picture.get_pixel(x, y).0.map(u32::from);
            let light = (299 * r + 587 * g + 114 * b) / 1000;
            image::LumaA([(255 - (255 - light) * a / 255) as u8, a as u8])
        });
        let (gw, gh) = (columns * PARTS_X, rows * PARTS_Y);
        let colours: Vec<[f32; 4]> = image::imageops::resize(
            &picture,
            gw as u32,
            gh as u32,
            image::imageops::FilterType::Triangle,
        )
        .pixels()
        .map(|p| p.0.map(|c| f32::from(c) / 255.0))
        .collect();
        drop(picture);
        let small = image::imageops::resize(
            &flat,
            gw as u32,
            gh as u32,
            image::imageops::FilterType::Triangle,
        );
        let solid: Vec<bool> = small.pixels().map(|p| p.0[1] >= 128).collect();
        let mut ink = tones(
            gw,
            gh,
            small.pixels().map(|p| f32::from(p.0[0]) / 255.0).collect(),
            &solid,
        );
        let plain = backdrop(gw, gh, &colours);
        for (ink, plain) in ink.iter_mut().zip(plain) {
            if plain {
                *ink *= BACKDROP;
            }
        }

        let shapes = LETTERS.map(|(_, dots)| parts(dots));
        let mut letters = Vec::with_capacity(columns * rows);
        for row in 0..rows {
            for column in 0..columns {
                let want: [f32; PARTS] = std::array::from_fn(|i| {
                    let (x, y) = (i % PARTS_X, i / PARTS_X);
                    ink[(row * PARTS_Y + y) * gw + column * PARTS_X + x]
                });
                letters.push(closest(&want, &shapes));
            }
        }
        Some(TextPicture { columns, letters })
    }

    pub fn columns(&self) -> usize {
        self.columns
    }

    pub fn rows(&self) -> usize {
        self.letters.len() / self.columns
    }

    /// Every black dot, before any enlarging.
    pub fn dots(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.letters.iter().enumerate().flat_map(|(i, letter)| {
            let (column, row) = ((i % self.columns) as u32, (i / self.columns) as u32);
            black(LETTERS[usize::from(*letter)].1)
                .map(move |(x, y)| (column * LETTER_W + x, row * LETTER_H + y))
        })
    }

    fn to_text(&self) -> String {
        let mut out = String::with_capacity(self.letters.len() + self.rows());
        for line in self.letters.chunks(self.columns) {
            let line: String = line.iter().map(|i| LETTERS[usize::from(*i)].0).collect();
            out.push_str(line.trim_end());
            out.push('\n');
        }
        out
    }
}

/// The picture, the way up it was taken.
fn open(file: &[u8]) -> Option<DynamicImage> {
    let mut reader = ImageReader::new(Cursor::new(file))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_MEMORY);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().ok()?;
    if decoder.total_bytes() > MAX_MEMORY {
        return None;
    }
    let way_up = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut picture = DynamicImage::from_decoder(decoder).ok()?;
    picture.apply_orientation(way_up);
    Some(picture)
}

fn black(dots: u32) -> impl Iterator<Item = (u32, u32)> {
    (0..LETTER_H)
        .flat_map(|y| (0..LETTER_W).map(move |x| (x, y)))
        .filter(move |(x, y)| dots >> ((LETTER_H - 1 - y) * 4 + 3 - x) & 1 == 1)
}

/// How dark each part of a character is, from 0 to 1.
fn parts(dots: u32) -> [f32; PARTS] {
    let part = |x: u32, y: u32| {
        (y as usize * PARTS_Y / LETTER_H as usize) * PARTS_X
            + x as usize * PARTS_X / LETTER_W as usize
    };
    let (mut ink, mut area) = ([0.0; PARTS], [0.0f32; PARTS]);
    for y in 0..LETTER_H {
        for x in 0..LETTER_W {
            area[part(x, y)] += 1.0;
        }
    }
    for (x, y) in black(dots) {
        ink[part(x, y)] += 1.0;
    }
    std::array::from_fn(|i| ink[i] / area[i])
}

/// Darkness counts most, then where in the character it is.
fn closest(want: &[f32; PARTS], shapes: &[[f32; PARTS]; 64]) -> u8 {
    let mean = |p: &[f32; PARTS]| p.iter().sum::<f32>() / PARTS as f32;
    let dark = mean(want);
    let score = |shape: &[f32; PARTS]| {
        let apart: f32 = shape.iter().zip(want).map(|(a, b)| (a - b) * (a - b)).sum();
        let off = mean(shape) - dark;
        apart / PARTS as f32 * 0.5 + off * off * 6.0
    };
    let mut best = (0, f32::MAX);
    for (i, shape) in shapes.iter().enumerate() {
        let score = score(shape);
        if score < best.1 {
            best = (i as u8, score);
        }
    }
    best.0
}

/// The ink wanted in every part, from the brightness `v`. Contrast is evened
/// out over the picture, so dark clothes keep their folds and light faces
/// their features.
fn tones(w: usize, h: usize, mut v: Vec<f32>, solid: &[bool]) -> Vec<f32> {
    let mut seen: Vec<f32> = v.iter().zip(solid).filter(|p| *p.1).map(|p| *p.0).collect();
    if seen.is_empty() {
        return vec![0.0; v.len()];
    }
    seen.sort_by(f32::total_cmp);
    let (low, high) = (seen[seen.len() * 2 / 100], seen[seen.len() * 97 / 100]);
    // A picture of one tone keeps it.
    if high - low > 0.02 {
        v.iter_mut()
            .for_each(|v| *v = ((*v - low) / (high - low)).clamp(0.0, 1.0));
    }
    let squares: Vec<f32> = v.iter().map(|v| v * v).collect();
    let (rx, ry) = (w / 14 + 1, w / 7 + 1);
    let near = around(w, h, &v, solid, rx, ry);
    let near_squares = around(w, h, &squares, solid, rx, ry);
    let even: Vec<f32> = (0..v.len())
        .map(|i| {
            let mean = near[i];
            let spread = (near_squares[i] - mean * mean).max(0.0).sqrt().max(0.045);
            let local = 0.10 + 0.88 * mean.sqrt() + (v[i] - mean) / spread * 0.17;
            (0.72 * local + 0.28 * v[i].sqrt()).clamp(0.0, 1.0)
        })
        .collect();
    let soft = around(w, h, &even, solid, 3, 3);
    let close = around(w, h, &v, solid, 6, 6);
    (0..v.len())
        .map(|i| {
            if !solid[i] {
                return 0.0;
            }
            let sharp = (even[i] + 1.1 * (even[i] - soft[i])).clamp(0.0, 1.0);
            // Only square roots: they give the same answer on every system.
            // Eyes, glasses and whiskers are darker than what is around them.
            let line = (close[i] - v[i] - 0.03).max(0.0) * 2.5;
            let dark = (1.0 - sharp + line).min(1.0);
            let dark = ((dark - 0.08) / 0.92).max(0.0);
            dark * dark.sqrt().sqrt() * DARKEST
        })
        .collect()
}

/// How much of its ink a plain background keeps.
const BACKDROP: f32 = 0.2;

/// The plain colours that reach the top or the sides of the picture, so they
/// can be drawn lightly behind a face. Nothing is marked when the background
/// is busy: a guess there can take the person away with it.
fn backdrop(w: usize, h: usize, colours: &[[f32; 4]]) -> Vec<bool> {
    let apart =
        |a: &[f32; 4], b: &[f32; 4]| (0..3).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum::<f32>();
    if w < 8 || h < 8 {
        return vec![false; w * h];
    }
    let side = h * 6 / 10;
    let edge: Vec<usize> = (0..w)
        .chain((1..side).flat_map(|y| [y * w, y * w + w - 1]))
        .collect();
    let near = 0.13f32;
    // Something already cut out has no background to fade.
    if edge.iter().any(|&i| colours[i][3] < 0.5) {
        return vec![false; w * h];
    }
    // Leaves, shelves and crowds differ from one part to the next.
    let flat = |i: usize| {
        let (x, y) = (i % w, i / w);
        let (x2, y2) = (
            if x + 2 < w { x + 2 } else { x - 2 },
            if y + 2 < h { y + 2 } else { y - 2 },
        );
        let step = 0.08f32;
        apart(&colours[i], &colours[y * w + x2]) < step * step
            && apart(&colours[i], &colours[y2 * w + x]) < step * step
    };
    let even = edge.iter().filter(|&&i| flat(i)).count();
    let mut kinds: Vec<([f32; 4], usize)> = Vec::new();
    for &i in &edge {
        match kinds
            .iter_mut()
            .find(|k| apart(&k.0, &colours[i]) < near * near)
        {
            Some(kind) => kind.1 += 1,
            None => kinds.push((colours[i], 1)),
        }
    }
    kinds.retain(|k| k.1 * 100 >= edge.len() * 5);
    let known: usize = kinds.iter().map(|k| k.1).sum();
    if even * 100 < edge.len() * 40 || known * 100 < edge.len() * 80 {
        return vec![false; w * h];
    }
    let plain = |i: usize| {
        colours[i][3] > 0.5 && kinds.iter().any(|k| apart(&k.0, &colours[i]) < near * near)
    };
    let mut found = vec![false; w * h];
    let mut next = edge;
    while let Some(i) = next.pop() {
        if found[i] || !plain(i) {
            continue;
        }
        found[i] = true;
        let (x, y) = (i % w, i / w);
        // Two steps, to cross the blurred line between two colours.
        for (dx, dy) in [
            (-2i32, 0i32),
            (-1, 0),
            (1, 0),
            (2, 0),
            (0, -2),
            (0, -1),
            (0, 1),
            (0, 2),
        ] {
            let (x, y) = (x as i32 + dx, y as i32 + dy);
            if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                next.push(y as usize * w + x as usize);
            }
        }
    }
    found
}

/// The ink asked for in full black, a little over the darkest character.
const DARKEST: f32 = 0.85;

/// The mean of the solid parts within `rx` and `ry` of each one.
fn around(w: usize, h: usize, v: &[f32], solid: &[bool], rx: usize, ry: usize) -> Vec<f32> {
    // Sums of everything above and to the left make any box four look ups.
    let mut sums = vec![(0.0f64, 0u32); (w + 1) * (h + 1)];
    for y in 0..h {
        let mut line = (0.0f64, 0u32);
        for x in 0..w {
            if solid[y * w + x] {
                line.0 += f64::from(v[y * w + x]);
                line.1 += 1;
            }
            let above = sums[y * (w + 1) + x + 1];
            sums[(y + 1) * (w + 1) + x + 1] = (above.0 + line.0, above.1 + line.1);
        }
    }
    let at = |x: usize, y: usize| sums[y * (w + 1) + x];
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        let (y0, y1) = (y.saturating_sub(ry), (y + ry + 1).min(h));
        for x in 0..w {
            let (x0, x1) = (x.saturating_sub(rx), (x + rx + 1).min(w));
            let (a, b, c, d) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
            let count = d.1 + a.1 - b.1 - c.1;
            out.push(if count == 0 {
                v[y * w + x]
            } else {
                ((d.0 - b.0 - c.0 + a.0) / f64::from(count)) as f32
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_are_all_different_and_run_from_blank_to_dark() {
        for (i, a) in LETTERS.iter().enumerate() {
            assert!(a.0.is_ascii_graphic() || a.0 == ' ');
            for b in &LETTERS[i + 1..] {
                assert!(a.0 != b.0 && a.1 != b.1, "{} and {}", a.0, b.0);
            }
        }
        let mut dark: Vec<u32> = LETTERS.iter().map(|l| l.1.count_ones()).collect();
        dark.sort_unstable();
        assert_eq!(dark[0], 0);
        assert!(dark[63] >= 18);
        assert!(dark.windows(2).all(|d| d[1] - d[0] <= 2), "{dark:?}");
    }

    /// A dark square in the middle of a background drawn by `colour`.
    fn on(colour: impl Fn(usize, usize) -> [f32; 4]) -> Vec<bool> {
        let parts: Vec<[f32; 4]> = (0..60 * 60)
            .map(|i| match (i % 60, i / 60) {
                (20..40, 20..40) => [0.1, 0.1, 0.1, 1.0],
                (x, y) => colour(x, y),
            })
            .collect();
        backdrop(60, 60, &parts)
    }

    #[test]
    fn a_plain_background_is_found_without_what_stands_in_front() {
        let stripes = on(|x, _| match x / 15 % 2 {
            0 => [0.9, 0.5, 0.5, 1.0],
            _ => [0.9, 0.9, 0.8, 1.0],
        });
        for found in [on(|_, _| [0.7, 0.8, 0.9, 1.0]), stripes] {
            assert!(found[0] && found[59] && found[60 * 50 + 30]);
            assert!(!found[60 * 30 + 30]);
        }
    }

    #[test]
    fn a_busy_background_is_left_alone() {
        let found = on(|x, y| {
            let leaf = ((x * 7 + y * 13) % 5) as f32 / 5.0;
            [leaf * 0.5, leaf, leaf * 0.3, 1.0]
        });
        assert!(!found.contains(&true));
    }

    #[test]
    fn a_picture_already_cut_out_is_left_alone() {
        assert!(!on(|_, _| [0.0; 4]).contains(&true));
        assert!(!backdrop(4, 4, &[[1.0; 4]; 16]).contains(&true));
    }
}
