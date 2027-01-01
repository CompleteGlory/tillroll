/// The width sizes and gaps are given for: 80 mm paper at 203 dpi. Narrower
/// paper scales them down, so one receipt fits both.
pub(crate) const FULL_WIDTH: u32 = 576;

/// Which side reading starts on. It decides where labels stand, whatever
/// language each word is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Direction {
    #[default]
    LeftToRight,
    RightToLeft,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paper {
    /// Printable width in dots, held between 64 and 4,096.
    pub width: u32,
    pub direction: Direction,
    /// Font family; `None` for the default of [`crate::Fonts`].
    pub font: Option<String>,
}

impl Paper {
    pub fn new(width: u32) -> Self {
        Paper {
            width,
            direction: Direction::default(),
            font: None,
        }
    }

    /// 80 mm paper: 576 dots.
    pub fn mm80() -> Self {
        Paper::new(FULL_WIDTH)
    }

    /// 58 mm paper: 384 dots.
    pub fn mm58() -> Self {
        Paper::new(384)
    }

    pub fn rtl(mut self) -> Self {
        self.direction = Direction::RightToLeft;
        self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    /// The side reading starts on.
    #[default]
    Start,
    /// Every line centred.
    Center,
    /// The lines centred together as one block.
    CenterBlock,
    /// The side reading ends on.
    End,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    /// Letter size in dots on 80 mm paper. 29 is ordinary receipt text.
    pub size: f32,
    pub bold: bool,
    pub align: Align,
    /// Dots to move in from the starting side. Not used when centred.
    pub indent: u16,
}

impl TextStyle {
    pub fn new(size: f32) -> Self {
        TextStyle {
            size,
            bold: false,
            align: Align::Start,
            indent: 0,
        }
    }

    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }

    pub fn centered(mut self) -> Self {
        self.align = Align::Center;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn indent(mut self, dots: u16) -> Self {
        self.indent = dots;
        self
    }
}

impl Default for TextStyle {
    fn default() -> Self {
        TextStyle::new(29.0)
    }
}

/// One piece of a receipt, printed under the one before it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Block {
    Text {
        text: String,
        style: TextStyle,
    },
    /// A label where reading starts and a value at the other edge.
    Row {
        label: String,
        value: String,
        style: TextStyle,
    },
    /// A thin line across the paper.
    Rule,
    /// Blank paper, in dots.
    Gap(u16),
    /// Centred text in a frame, such as an order number.
    Boxed {
        text: String,
        style: TextStyle,
    },
    /// A PNG, JPEG, WebP or GIF, printed in solid black and never wider than
    /// the paper. Blank borders are trimmed.
    Image {
        file: Vec<u8>,
        max_width: u16,
        max_height: u16,
    },
    /// A picture drawn with small letters, as wide as the paper allows. Made
    /// for photos: clear parts stay blank, so cut the background out first.
    TextPicture {
        /// A PNG, JPEG, WebP or GIF. Blank borders are trimmed.
        file: Vec<u8>,
        /// 1 is the smallest letter and the clearest picture, 4 by 7 dots; 2
        /// doubles it, and so on up to 8. Not scaled to the paper.
        letter: u8,
        /// The picture gets narrower to fit.
        max_height: u16,
    },
    /// A QR code with `module` dots to each square, less if it would not fit.
    Qr {
        text: String,
        module: u8,
    },
}

impl Block {
    pub fn text(text: impl Into<String>, style: TextStyle) -> Self {
        Block::Text {
            text: text.into(),
            style,
        }
    }

    pub fn row(label: impl Into<String>, value: impl Into<String>, style: TextStyle) -> Self {
        Block::Row {
            label: label.into(),
            value: value.into(),
            style,
        }
    }

    pub fn boxed(text: impl Into<String>, style: TextStyle) -> Self {
        Block::Boxed {
            text: text.into(),
            style,
        }
    }

    /// The smallest letters, and up to about 20 cm of paper.
    pub fn text_picture(file: impl Into<Vec<u8>>) -> Self {
        Block::TextPicture {
            file: file.into(),
            letter: 1,
            max_height: 1600,
        }
    }

    pub fn qr(text: impl Into<String>) -> Self {
        Block::Qr {
            text: text.into(),
            module: 6,
        }
    }
}
