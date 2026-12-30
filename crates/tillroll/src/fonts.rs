use cosmic_text::{fontdb, FontSystem, SwashCache};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum FontError {
    /// The file at this place in the list is not a font.
    #[error("font {0} could not be read")]
    Unreadable(usize),
    #[error("at least one font is needed")]
    None,
}

/// The fonts receipts are drawn with. Load them once and reuse them: loading
/// is slow, and drawn letters are remembered.
pub struct Fonts {
    pub(crate) system: FontSystem,
    pub(crate) cache: SwashCache,
    family: String,
}

impl Fonts {
    /// Load TTF or OTF files. The first one's family is the default; a letter
    /// it lacks is looked for in the others. System fonts are never used.
    pub fn new(files: impl IntoIterator<Item = Vec<u8>>) -> Result<Self, FontError> {
        let mut db = fontdb::Database::new();
        for (i, file) in files.into_iter().enumerate() {
            let before = db.len();
            db.load_font_data(file);
            if db.len() == before {
                return Err(FontError::Unreadable(i));
            }
        }
        let family = db
            .faces()
            .next()
            .and_then(|face| face.families.first())
            .map(|(name, _)| name.clone())
            .ok_or(FontError::None)?;
        Ok(Fonts {
            system: FontSystem::new_with_locale_and_db("en-US".into(), db),
            cache: SwashCache::new(),
            family,
        })
    }

    /// The built in Cairo, for Latin and Arabic.
    #[cfg(feature = "cairo")]
    pub fn cairo() -> Self {
        Fonts::new([
            include_bytes!("../fonts/Cairo-Regular.ttf").to_vec(),
            include_bytes!("../fonts/Cairo-Bold.ttf").to_vec(),
        ])
        .expect("the built in fonts load")
    }

    /// The default family's name.
    pub fn family(&self) -> &str {
        &self.family
    }
}
