//! Fontconfig-free FreeType font loading for platforms without Fontconfig
//! (Android/iOS). (fressh fork)
//!
//! Instead of discovering fonts by family name via Fontconfig, the embedder
//! passes a font **file path** as `FontDesc::name`; we load it directly with
//! FreeType using default render settings, and do no fallback. This shares the
//! actual glyph rasterization (`get_glyph`/`metrics`/`normalize_buffer`) with
//! the Fontconfig path in `super`.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::rc::Rc;

use freetype::face::LoadFlag;

use super::{
    Error, FaceLoadingProperties, FontDesc, FontKey, FreeTypeLoader, FreeTypeRasterizer, GlyphKey,
    Size,
};

/// Location of a FreeType face on disk. Mirrors `fc::FtFaceLocation` so the
/// shared `FreeTypeLoader` works without Fontconfig.
#[derive(Hash, Eq, PartialEq, Debug, Clone)]
pub struct FtFaceLocation {
    pub path: PathBuf,
    pub index: isize,
}

impl FtFaceLocation {
    pub fn new(path: PathBuf, index: isize) -> Self {
        Self { path, index }
    }
}

/// Subpixel geometry. Mirrors `fc::Rgba`; without Fontconfig we always use
/// grayscale (`Unknown`), but the variants exist so the shared rasterization
/// code compiles unchanged.
#[derive(Debug)]
pub enum Rgba {
    Unknown,
    Rgb,
    Bgr,
    Vrgb,
    Vbgr,
    None,
}

impl FreeTypeRasterizer {
    /// Load a font face from a direct file path (`desc.name`).
    pub(super) fn get_face(&mut self, desc: &FontDesc, size: Size) -> Result<FontKey, Error> {
        let font_key = font_key_for(desc, size);

        if !self.loader.faces.contains_key(&font_key) {
            let location = FtFaceLocation::new(PathBuf::from(&desc.name), 0);
            self.loader.face_from_path(location, font_key, size)?;
        }

        Ok(font_key)
    }

    /// No Fontconfig fallback: always use the requested face.
    pub(super) fn face_for_glyph(&mut self, glyph_key: GlyphKey) -> FontKey {
        glyph_key.font_key
    }
}

impl FreeTypeLoader {
    /// Build a face from a path with default (non-Fontconfig) render settings:
    /// grayscale antialiasing, normal hinting, no synthetic transforms.
    pub(super) fn face_from_path(
        &mut self,
        location: FtFaceLocation,
        font_key: FontKey,
        size: Size,
    ) -> Result<(), Error> {
        let ft_face = match self.ft_faces.get(&location) {
            Some(ft_face) => Rc::clone(ft_face),
            None => self.load_ft_face(location)?,
        };

        let non_scalable = if ft_face.is_scalable() { None } else { Some(size.as_px()) };
        let colored_bitmap = ft_face.has_color() && !ft_face.is_scalable();

        let face = FaceLoadingProperties {
            load_flags: LoadFlag::TARGET_NORMAL,
            render_mode: freetype::RenderMode::Normal,
            lcd_filter: freetype::ffi::FT_LCD_FILTER_NONE,
            non_scalable,
            colored_bitmap,
            embolden: false,
            matrix: None,
            pixelsize_fixup_factor: None,
            ft_face,
            rgba: Rgba::Unknown,
        };

        self.faces.insert(font_key, face);

        Ok(())
    }
}

/// Deterministic font key from the descriptor + size so repeated `load_font`
/// calls for the same font reuse the loaded face.
fn font_key_for(desc: &FontDesc, size: Size) -> FontKey {
    let mut hasher = DefaultHasher::new();
    desc.hash(&mut hasher);
    size.hash(&mut hasher);
    FontKey { token: hasher.finish() as u32 }
}
