use ab_glyph::{Font, FontArc, PxScale, ScaleFont};

use crate::cli::args::FontWeight;
use crate::error::{FiremarkError, Result};

// Embedded Liberation fonts from the assets directory.
static LIBERATION_SANS_REGULAR: &[u8] =
    include_bytes!("../../assets/fonts/LiberationSans-Regular.ttf");
static LIBERATION_SANS_BOLD: &[u8] = include_bytes!("../../assets/fonts/LiberationSans-Bold.ttf");
static LIBERATION_MONO_REGULAR: &[u8] =
    include_bytes!("../../assets/fonts/LiberationMono-Regular.ttf");
// Embedded CJK fallback font for characters missing from Liberation Sans.
static CJK_SANS_REGULAR: &[u8] = include_bytes!("../../assets/fonts/NotoSansSC-VF.ttf");

/// Load a font by name or file path, selecting the appropriate weight.
///
/// - `None`, `"sans"`, or `"default"` returns the embedded Liberation Sans
///   (Regular or Bold depending on `weight`).
/// - `"mono"` returns the embedded Liberation Mono Regular.
/// - A path containing `'.'` or `'/'` is loaded from the filesystem.
/// - Anything else falls back to the embedded sans font.
///
/// Missing glyphs are rendered through the embedded Noto Sans SC fallback.
pub fn load_font(name: Option<&str>, weight: FontWeight) -> Result<FontArc> {
    match name {
        None | Some("sans") | Some("default") => load_embedded_sans(weight),
        Some("mono") => FontArc::try_from_slice(LIBERATION_MONO_REGULAR)
            .map_err(|e| FiremarkError::Font(format!("Failed to load embedded mono font: {e}"))),
        Some(s) if s.contains('.') || s.contains('/') => load_from_file(s),
        Some(_) => load_embedded_sans(weight),
    }
}

/// Return a font that contains `ch`, falling back to the embedded CJK font.
pub(crate) fn font_for_char(font: &FontArc, ch: char) -> &FontArc {
    if font.glyph_id(ch).0 == 0 {
        static FALLBACK: std::sync::LazyLock<FontArc> = std::sync::LazyLock::new(|| {
            FontArc::try_from_slice(CJK_SANS_REGULAR)
                .expect("embedded CJK font must be a valid OpenType font")
        });
        &FALLBACK
    } else {
        font
    }
}

/// Measure the rendered width and height of `text` at the given scale.
///
/// Supports line breaks: width is the longest line, height is the line count
/// times the line height. Returns `(width, height)` in pixels.
pub fn measure_text(font: &FontArc, text: &str, scale: f32) -> (f32, f32) {
    let px_scale = PxScale::from(scale);
    let line_height = font.as_scaled(px_scale).height();
    let mut max_width: f32 = 0.0;
    let mut lines: usize = 0;
    for line in text.split('\n') {
        max_width = max_width.max(measure_line(font, line, px_scale));
        lines += 1;
    }
    (max_width, line_height * lines as f32)
}

/// 单行文本的渲染宽度。
fn measure_line(font: &FontArc, text: &str, px_scale: PxScale) -> f32 {
    let mut width: f32 = 0.0;
    let mut prev: Option<(ab_glyph::GlyphId, &FontArc)> = None;

    for ch in text.chars() {
        let ch_font = font_for_char(font, ch);
        let scaled = ch_font.as_scaled(px_scale);
        let glyph_id = ch_font.glyph_id(ch);
        if let Some((prev_id, prev_font)) = prev {
            if std::ptr::eq(prev_font, ch_font) {
                width += scaled.kern(prev_id, glyph_id);
            }
        }
        width += scaled.h_advance(glyph_id);
        prev = Some((glyph_id, ch_font));
    }
    width
}

/// Compute a font scale so that `text` fills approximately `target_ratio` of `canvas_width`.
pub fn auto_scale(text: &str, canvas_width: u32, target_ratio: f32, font: &FontArc) -> f32 {
    let target_width = canvas_width as f32 * target_ratio;

    // Start with a reasonable initial scale and iterate to converge.
    let mut scale: f32 = 40.0;
    for _ in 0..10 {
        let (w, _) = measure_text(font, text, scale);
        if w <= 0.0 {
            break;
        }
        scale *= target_width / w;
    }
    scale.max(1.0)
}

// ── Internal helpers ──

fn load_embedded_sans(weight: FontWeight) -> Result<FontArc> {
    let data = match weight {
        FontWeight::Bold | FontWeight::Black => LIBERATION_SANS_BOLD,
        _ => LIBERATION_SANS_REGULAR,
    };
    FontArc::try_from_slice(data)
        .map_err(|e| FiremarkError::Font(format!("Failed to load embedded sans font: {e}")))
}

fn load_from_file(path: &str) -> Result<FontArc> {
    let bytes = std::fs::read(path)
        .map_err(|e| FiremarkError::Font(format!("Failed to read font file '{path}': {e}")))?;
    FontArc::try_from_vec(bytes)
        .map_err(|e| FiremarkError::Font(format!("Failed to parse font file '{path}': {e}")))
}

#[cfg(test)]
mod tests {
    use ab_glyph::Font;

    use super::{font_for_char, load_font, measure_text};
    use crate::cli::args::FontWeight;

    #[test]
    fn resolves_missing_chinese_glyphs_through_fallback() {
        let font = load_font(None, FontWeight::Regular).expect("embedded font must load");
        assert_ne!(font_for_char(&font, '我').glyph_id('我').0, 0);
    }

    #[test]
    fn mixed_script_measurement_is_additive_across_fonts() {
        let font = load_font(None, FontWeight::Regular).expect("embedded font must load");
        let scale = 40.0;
        let latin = measure_text(&font, "A", scale).0;
        let cjk = measure_text(&font, "我", scale).0;
        let mixed = measure_text(&font, "A我", scale).0;
        // 跨字体边界无 kern，混排宽度应等于各段宽度之和。
        assert!((mixed - (latin + cjk)).abs() < 0.01);
    }

    #[test]
    fn measures_multiline_text() {
        let font = load_font(None, FontWeight::Regular).expect("embedded font must load");
        let scale = 40.0;
        let (single_w, single_h) = measure_text(&font, "A", scale);
        let (multi_w, multi_h) = measure_text(&font, "A\nA", scale);
        // 两行高度累加，宽度取最长行。
        assert!((multi_h - single_h * 2.0).abs() < 0.01);
        assert!((multi_w - single_w).abs() < 0.01);
    }
}
