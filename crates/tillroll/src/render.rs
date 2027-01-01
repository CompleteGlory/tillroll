use std::io::Cursor;

use cosmic_text::{Attrs, Buffer, Color, Family, LayoutRun, Metrics, Shaping, Weight};

use crate::canvas::{Bitmap, Canvas};
use crate::receipt::FULL_WIDTH;
use crate::text_art::{TextPicture, LETTER_H, LETTER_W};
use crate::{Align, Block, Direction, Fonts, Paper, TextStyle};

const MARGIN: i32 = 16;
const TOP: i32 = 16;
const BOTTOM: i32 = 28;
const LINE_HEIGHT: f32 = 1.3;

/// Limits on an image file, so a damaged or hostile one cannot use up the
/// memory of a small till.
const MAX_IMAGE_SIDE: u32 = 8192;
const MAX_IMAGE_MEMORY: u64 = 96 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RenderError {
    /// The image in this block is damaged, too large or of another kind.
    #[error("the image in block {block} could not be read")]
    Image { block: usize },
    /// The text is too long for a QR code, or for one this paper can hold.
    #[error("the text in block {block} does not fit in a QR code")]
    Qr { block: usize },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rendered {
    pub bitmap: Bitmap,
    /// Characters no loaded font has, each once. They print as empty boxes.
    pub missing: Vec<String>,
}

/// Draw `blocks` from top to bottom. The same input always gives the same
/// image, on every system.
pub fn render(blocks: &[Block], paper: &Paper, fonts: &mut Fonts) -> Result<Rendered, RenderError> {
    let mut page = Page::new(paper, fonts);
    for (block, content) in blocks.iter().enumerate() {
        match content {
            Block::Text { text, style } => page.text(text, *style),
            Block::Row {
                label,
                value,
                style,
            } => page.row(label, value, *style),
            Block::Rule => {
                page.y += page.sx(4);
                let (x, w, y) = (page.margin, page.content(), page.y);
                page.canvas.fill(x, y, w, 2);
                page.y += page.sx(8);
            }
            Block::Gap(dots) => page.y += page.sx(i32::from(*dots)),
            Block::Boxed { text, style } => page.boxed(text, *style),
            Block::Image {
                file,
                max_width,
                max_height,
            } => page
                .image(file, *max_width, *max_height)
                .ok_or(RenderError::Image { block })?,
            Block::TextPicture {
                file,
                letter,
                max_height,
            } => page
                .text_picture(file, *letter, *max_height)
                .ok_or(RenderError::Image { block })?,
            Block::Qr { text, module } => {
                page.qr(text, *module).ok_or(RenderError::Qr { block })?
            }
        }
    }
    let height = page.y + page.sx(BOTTOM);
    page.canvas.grow_to(height as usize);
    Ok(Rendered {
        bitmap: page.canvas.into_bitmap(),
        missing: page.missing,
    })
}

struct Page<'a> {
    fonts: &'a mut Fonts,
    family: String,
    canvas: Canvas,
    y: i32,
    width: i32,
    scale: f32,
    margin: i32,
    rtl: bool,
    missing: Vec<String>,
}

impl<'a> Page<'a> {
    fn new(paper: &Paper, fonts: &'a mut Fonts) -> Self {
        let width = paper.width.clamp(64, 4096);
        let scale = width as f32 / FULL_WIDTH as f32;
        let sx = |v: i32| (v as f32 * scale).round() as i32;
        Page {
            family: paper
                .font
                .clone()
                .unwrap_or_else(|| fonts.family().to_string()),
            fonts,
            canvas: Canvas::new(width as usize),
            y: sx(TOP),
            width: width as i32,
            scale,
            margin: sx(MARGIN),
            rtl: paper.direction == Direction::RightToLeft,
            missing: Vec::new(),
        }
    }

    /// A size given for 80 mm paper, on this paper.
    fn sx(&self, v: i32) -> i32 {
        (v as f32 * self.scale).round() as i32
    }

    fn content(&self) -> i32 {
        self.width - 2 * self.margin
    }

    fn start(&self) -> cosmic_text::Align {
        if self.rtl {
            cosmic_text::Align::Right
        } else {
            cosmic_text::Align::Left
        }
    }

    fn end(&self) -> cosmic_text::Align {
        if self.rtl {
            cosmic_text::Align::Left
        } else {
            cosmic_text::Align::Right
        }
    }

    /// Lay `text` out in lines at most `width` dots wide. With no `side`,
    /// each line keeps to the side of its own script.
    fn shape(
        &mut self,
        text: &str,
        style: TextStyle,
        width: i32,
        side: Option<cosmic_text::Align>,
    ) -> Buffer {
        let size = if style.size.is_nan() {
            4.0
        } else {
            style.size.clamp(4.0, 400.0)
        };
        let size = size * self.scale;
        let weight = if style.bold {
            Weight::BOLD
        } else {
            Weight::NORMAL
        };
        let mut buffer = Buffer::new(
            &mut self.fonts.system,
            Metrics::new(size, size * LINE_HEIGHT),
        );
        buffer.set_size(Some(width.max(1) as f32), None);
        let attrs = Attrs::new()
            .family(Family::Name(&self.family))
            .weight(weight);
        buffer.set_text(text, &attrs, Shaping::Advanced, side);
        buffer.shape_until_scroll(&mut self.fonts.system, false);
        for run in buffer.layout_runs() {
            for glyph in run.glyphs.iter().filter(|g| g.glyph_id == 0) {
                let sign = &run.text[glyph.start..glyph.end];
                let printable = sign.chars().any(|c| !c.is_control() && !c.is_whitespace());
                if printable && !self.missing.iter().any(|m| m == sign) {
                    self.missing.push(sign.to_string());
                }
            }
        }
        buffer
    }

    fn draw_run(&mut self, run: &LayoutRun, x: i32, y: i32) {
        let base = y + run.line_y as i32;
        for glyph in run.glyphs {
            let at = glyph.physical((0.0, 0.0), 1.0);
            let canvas = &mut self.canvas;
            self.fonts.cache.with_pixels(
                &mut self.fonts.system,
                at.cache_key,
                Color::rgb(0, 0, 0),
                |dx, dy, ink| canvas.cover(x + at.x + dx, base + at.y + dy, ink.a()),
            );
        }
    }

    fn draw(&mut self, buffer: &Buffer, x: i32, y: i32) {
        for run in buffer.layout_runs() {
            self.draw_run(&run, x, y);
        }
    }

    fn text(&mut self, text: &str, style: TextStyle) {
        if text.is_empty() {
            return;
        }
        let y = self.y;
        let height = match style.align {
            Align::Center => {
                let buffer = self.shape(text, style, self.content(), None);
                for run in buffer.layout_runs() {
                    let x = centre(self.width, run.line_w) - lead(&run);
                    self.draw_run(&run, x, y);
                }
                measure(&buffer).1
            }
            Align::CenterBlock => {
                let buffer = self.shape(text, style, self.content(), None);
                let (w, h) = measure(&buffer);
                self.draw(&buffer, centre(self.width, w) - block_lead(&buffer), y);
                h
            }
            Align::Start | Align::End => {
                let at_start = style.align == Align::Start;
                let indent = self.indent(style);
                let side = if at_start { self.start() } else { self.end() };
                let buffer = self.shape(text, style, self.content() - indent, Some(side));
                // The indent is taken from the side reading starts on.
                let x = self.margin + if self.rtl { 0 } else { indent };
                self.draw(&buffer, x, y);
                measure(&buffer).1
            }
        };
        self.y += height.ceil() as i32;
    }

    /// The indent, never more than half the paper.
    fn indent(&self, style: TextStyle) -> i32 {
        self.sx(i32::from(style.indent)).min(self.content() / 2)
    }

    fn row(&mut self, label: &str, value: &str, style: TextStyle) {
        let indent = self.indent(style);
        let (gap, narrowest) = (self.sx(12), self.sx(40));
        let room = self.content() - indent;
        let mut value_buffer = self.shape(value, style, self.content(), None);
        let (mut value_w, mut value_h) = measure(&value_buffer);
        let mut wrapped = false;
        if value_w > (room - gap - narrowest) as f32 {
            // A long value gets three fifths of the paper and more lines,
            // rather than running over its label.
            let w = room * 3 / 5;
            value_buffer = self.shape(value, style, w, Some(self.end()));
            (value_w, value_h) = (w as f32, measure(&value_buffer).1);
            wrapped = true;
        }
        let label_w = ((room - gap) as f32 - value_w).max(narrowest as f32) as i32;
        let label_buffer = self.shape(label, style, label_w, Some(self.start()));
        let label_h = measure(&label_buffer).1;
        let far = self.width - self.margin;
        let (label_x, value_x) = if self.rtl {
            (far - indent - label_w, self.margin)
        } else {
            (self.margin + indent, far - value_w.round() as i32)
        };
        let y = self.y;
        self.draw(&label_buffer, label_x, y);
        if !value.is_empty() {
            let lead = if wrapped {
                0
            } else {
                block_lead(&value_buffer)
            };
            self.draw(&value_buffer, value_x - lead, y);
        }
        self.y += label_h.max(value_h).ceil() as i32;
    }

    fn boxed(&mut self, text: &str, style: TextStyle) {
        if text.is_empty() {
            return;
        }
        let (pad_x, pad_y, line) = (self.sx(28), self.sx(6), self.sx(4).max(3));
        let buffer = self.shape(text, style, self.content() - 2 * pad_x, None);
        let (w, h) = measure(&buffer);
        let box_w = (w.ceil() as i32 + 2 * pad_x).min(self.content());
        let box_h = h.ceil() as i32 + 2 * pad_y;
        let (x, y) = ((self.width - box_w) / 2, self.y);
        self.canvas.fill(x, y, box_w, line);
        self.canvas.fill(x, y + box_h - line, box_w, line);
        self.canvas.fill(x, y, line, box_h);
        self.canvas.fill(x + box_w - line, y, line, box_h);
        for run in buffer.layout_runs() {
            let x = centre(self.width, run.line_w) - lead(&run);
            self.draw_run(&run, x, y + pad_y);
        }
        self.y += box_h;
    }

    fn image(&mut self, file: &[u8], max_width: u16, max_height: u16) -> Option<()> {
        let mut reader = image::ImageReader::new(Cursor::new(file))
            .with_guessed_format()
            .ok()?;
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(MAX_IMAGE_SIDE);
        limits.max_image_height = Some(MAX_IMAGE_SIDE);
        limits.max_alloc = Some(MAX_IMAGE_MEMORY);
        reader.limits(limits);
        let picture = trim(reader.decode().ok()?.to_rgba8());
        let box_w = self.sx(i32::from(max_width)).clamp(1, self.content()) as f32;
        let box_h = self.sx(i32::from(max_height)).max(1) as f32;
        let (w, h) = (picture.width() as f32, picture.height() as f32);
        // A small picture grows to at most four times its size.
        let scale = (box_w / w).min(box_h / h).min(4.0);
        let fitted = image::imageops::resize(
            &picture,
            ((w * scale).round() as u32).max(1),
            ((h * scale).round() as u32).max(1),
            image::imageops::FilterType::Lanczos3,
        );
        let x0 = (self.width - fitted.width() as i32) / 2;
        for (x, y, dot) in fitted.enumerate_pixels() {
            let [r, g, b, a] = dot.0.map(f32::from);
            let light = 0.299 * r + 0.587 * g + 0.114 * b;
            // Ink against white paper, solid from about a third of black.
            if (255.0 - light) * a / (255.0 * 255.0) >= 0.35 {
                self.canvas.cover(x0 + x as i32, self.y + y as i32, 255);
            }
        }
        self.y += fitted.height() as i32;
        Some(())
    }

    fn text_picture(&mut self, file: &[u8], letter: u8, max_height: u16) -> Option<()> {
        let dot = i32::from(letter.clamp(1, 8));
        let (w, h) = (LETTER_W as i32 * dot, LETTER_H as i32 * dot);
        let columns = (self.content() / w).max(1) as u32;
        let rows = (self.sx(i32::from(max_height)) / h).max(1) as u32;
        let picture = TextPicture::new(file, columns, rows)?;
        let x0 = (self.width - picture.columns() as i32 * w) / 2;
        for (x, y) in picture.dots() {
            let (x, y) = (x as i32 * dot, y as i32 * dot);
            self.canvas.fill(x0 + x, self.y + y, dot, dot);
        }
        self.y += picture.rows() as i32 * h;
        Some(())
    }

    fn qr(&mut self, text: &str, module: u8) -> Option<()> {
        let code = qrcode::QrCode::with_error_correction_level(text.as_bytes(), qrcode::EcLevel::M)
            .ok()?;
        let side = code.width() as i32;
        // Three blank squares all round, so it can be scanned.
        let largest = self.width / (side + 6);
        if largest < 1 {
            return None;
        }
        let module = self.sx(i32::from(module)).max(2).min(largest);
        let (x0, y0) = ((self.width - side * module) / 2, self.y + 3 * module);
        for (i, dot) in code.to_colors().iter().enumerate() {
            if *dot == qrcode::Color::Dark {
                let (col, row) = (i as i32 % side, i as i32 / side);
                self.canvas
                    .fill(x0 + col * module, y0 + row * module, module, module);
            }
        }
        self.y = y0 + (side + 3) * module;
        Some(())
    }
}

fn centre(width: i32, content: f32) -> i32 {
    ((width as f32 - content) / 2.0).round() as i32
}

/// The widest line and the height of all of them.
fn measure(buffer: &Buffer) -> (f32, f32) {
    buffer.layout_runs().fold((0.0, 0.0), |(w, h), run| {
        (
            f32::max(w, run.line_w),
            f32::max(h, run.line_top + run.line_height),
        )
    })
}

/// How far in a right to left line starts: it is laid out against the right
/// of the width it was given, so placing it by its own width needs this.
fn lead(run: &LayoutRun) -> i32 {
    if !run.rtl {
        return 0;
    }
    run.glyphs
        .iter()
        .map(|g| g.x)
        .reduce(f32::min)
        .map_or(0, |x| x.round() as i32)
}

fn block_lead(buffer: &Buffer) -> i32 {
    buffer
        .layout_runs()
        .filter(|run| run.rtl && !run.glyphs.is_empty())
        .map(|run| lead(&run))
        .min()
        .unwrap_or(0)
}

/// Cut away clear and nearly white borders.
pub(crate) fn trim(picture: image::RgbaImage) -> image::RgbaImage {
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for (x, y, dot) in picture.enumerate_pixels() {
        let [r, g, b, a] = dot.0;
        if a > 24 && u16::from(r) + u16::from(g) + u16::from(b) < 3 * 235 {
            (x0, y0) = (x0.min(x), y0.min(y));
            (x1, y1) = (x1.max(x), y1.max(y));
        }
    }
    if x0 > x1 {
        return picture;
    }
    image::imageops::crop_imm(&picture, x0, y0, x1 - x0 + 1, y1 - y0 + 1).to_image()
}
