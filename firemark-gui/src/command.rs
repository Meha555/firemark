use clap::Parser;
use firemark::cli::args::{
    BackgroundPattern, BlendMode, BorderStyle, CliArgs, FiligraneStyle, FontStyle, FontWeight,
    Position,
};
use firemark::config::merge::resolve_config;
use firemark::config::types::WatermarkConfig;

use crate::app::FiremarkApp;
use crate::ui::{
    background_name, blend_name, border_style_name, filigrane_name, font_style_name,
    font_weight_name, position_name,
};

impl FiremarkApp {
    /// 按当前表单值拼出 firemark 命令行参数，供解析与展示复用。
    /// 只在字段偏离默认值时追加对应 flag，保持命令简洁。
    pub(crate) fn argv(&self) -> Vec<String> {
        let mut v = vec!["firemark".to_string()];
        if !self.input.is_empty() {
            v.push(self.input.clone());
        }
        if !self.output.is_empty() {
            v.push("-o".to_string());
            v.push(self.output.clone());
        }
        if !self.suffix.is_empty() {
            v.push("-S".to_string());
            v.push(self.suffix.clone());
        }
        if self.recursive {
            v.push("-R".to_string());
        }
        if !self.jobs.is_empty() {
            v.push("-j".to_string());
            v.push(self.jobs.clone());
        }
        if self.overwrite {
            v.push("--overwrite".to_string());
        }
        if !self.main_text.is_empty() {
            v.push("-m".to_string());
            v.push(self.main_text.clone());
        }
        if !self.secondary_text.is_empty() {
            v.push("-s".to_string());
            v.push(self.secondary_text.clone());
        }
        if !self.image.is_empty() {
            v.push("-I".to_string());
            v.push(self.image.clone());
        }
        if !self.qr_data.is_empty() {
            v.push("--qr-data".to_string());
            v.push(self.qr_data.clone());
        }
        if self.qr_code_position != Position::Center {
            v.push("--qr-code-position".to_string());
            v.push(position_name(self.qr_code_position).to_string());
        }
        if !self.qr_code_size.is_empty() {
            v.push("--qr-code-size".to_string());
            v.push(self.qr_code_size.clone());
        }
        if !self.template.is_empty() {
            v.push("--template".to_string());
            v.push(self.template.clone());
        }
        v.push("-t".to_string());
        v.push(self.watermark_type.to_string());
        v.push("-c".to_string());
        v.push(self.color.clone());
        v.push("-O".to_string());
        v.push(format!("{:.2}", self.opacity));
        v.push("-r".to_string());
        v.push(format!("{:.2}", self.rotation));
        v.push("-p".to_string());
        v.push(position_name(self.position).to_string());
        if !self.font.is_empty() {
            v.push("-f".to_string());
            v.push(self.font.clone());
        }
        if self.font_weight != FontWeight::Regular {
            v.push("--font-weight".to_string());
            v.push(font_weight_name(self.font_weight).to_string());
        }
        if !self.auto_font_size {
            v.push("--font-size".to_string());
            v.push(format!("{:.1}", self.font_size));
        }
        if self.font_style != FontStyle::Normal {
            v.push("--font-style".to_string());
            v.push(font_style_name(self.font_style).to_string());
        }
        if !self.letter_spacing.is_empty() {
            v.push("--letter-spacing".to_string());
            v.push(self.letter_spacing.clone());
        }
        if !self.margin.is_empty() {
            v.push("--margin".to_string());
            v.push(self.margin.clone());
        }
        if (self.scale - 0.4).abs() > 0.001 {
            v.push("--scale".to_string());
            v.push(format!("{:.2}", self.scale));
        }
        if !self.tile_spacing.is_empty() {
            v.push("--tile-spacing".to_string());
            v.push(self.tile_spacing.clone());
        }
        if !self.tile_rows.is_empty() {
            v.push("--tile-rows".to_string());
            v.push(self.tile_rows.clone());
        }
        if !self.tile_cols.is_empty() {
            v.push("--tile-cols".to_string());
            v.push(self.tile_cols.clone());
        }
        if !self.offset.is_empty() {
            v.push("--offset".to_string());
            v.push(self.offset.clone());
        }
        if self.background != BackgroundPattern::None {
            v.push("-b".to_string());
            v.push(background_name(self.background).to_string());
        }
        if !self.bg_color.is_empty() {
            v.push("--bg-color".to_string());
            v.push(self.bg_color.clone());
        }
        if (self.bg_opacity - 0.15).abs() > 0.001 {
            v.push("--bg-opacity".to_string());
            v.push(format!("{:.2}", self.bg_opacity));
        }
        if self.blend != BlendMode::Normal {
            v.push("--blend".to_string());
            v.push(blend_name(self.blend).to_string());
        }
        if self.border {
            v.push("--border".to_string());
        }
        if !self.border_color.is_empty() {
            v.push("--border-color".to_string());
            v.push(self.border_color.clone());
        }
        if !self.border_width.is_empty() {
            v.push("--border-width".to_string());
            v.push(self.border_width.clone());
        }
        if self.border_style != BorderStyle::Solid {
            v.push("--border-style".to_string());
            v.push(border_style_name(self.border_style).to_string());
        }
        if self.shadow {
            v.push("--shadow".to_string());
        }
        if !self.shadow_color.is_empty() {
            v.push("--shadow-color".to_string());
            v.push(self.shadow_color.clone());
        }
        if !self.shadow_offset.is_empty() {
            v.push("--shadow-offset".to_string());
            v.push(self.shadow_offset.clone());
        }
        if !self.shadow_blur.is_empty() {
            v.push("--shadow-blur".to_string());
            v.push(self.shadow_blur.clone());
        }
        if (self.shadow_opacity - 0.4).abs() > 0.001 {
            v.push("--shadow-opacity".to_string());
            v.push(format!("{:.2}", self.shadow_opacity));
        }
        if self.invert {
            v.push("--invert".to_string());
        }
        if self.grayscale {
            v.push("--grayscale".to_string());
        }
        if self.filigrane != FiligraneStyle::Guilloche {
            v.push("--filigrane".to_string());
            v.push(filigrane_name(self.filigrane).to_string());
        }
        if !self.pages.is_empty() {
            v.push("--pages".to_string());
            v.push(self.pages.clone());
        }
        if !self.skip_pages.is_empty() {
            v.push("--skip-pages".to_string());
            v.push(self.skip_pages.clone());
        }
        if !self.layer_name.is_empty() {
            v.push("--layer-name".to_string());
            v.push(self.layer_name.clone());
        }
        if self.no_flatten {
            v.push("--no-flatten".to_string());
        }
        if self.behind {
            v.push("--behind".to_string());
        }
        if !self.quality.is_empty() {
            v.push("-q".to_string());
            v.push(self.quality.clone());
        }
        if !self.dpi.is_empty() {
            v.push("--dpi".to_string());
            v.push(self.dpi.clone());
        }
        if self.strip_metadata {
            v.push("--strip-metadata".to_string());
        }
        if !self.png_compression.is_empty() {
            v.push("--png-compression".to_string());
            v.push(self.png_compression.clone());
        }
        if !self.color_profile.is_empty() {
            v.push("--color-profile".to_string());
            v.push(self.color_profile.clone());
        }
        if self.no_anti_ai {
            v.push("--no-anti-ai".to_string());
        }
        if self.no_copy_poison {
            v.push("--no-copy-poison".to_string());
        }
        v
    }

    /// 命令行展示字符串，含空格的参数加双引号。
    pub(crate) fn command_string(&self) -> String {
        self.argv()
            .iter()
            .map(|s| {
                if s.contains(' ') {
                    format!("\"{s}\"")
                } else {
                    s.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub(crate) fn build_config(&self) -> anyhow::Result<WatermarkConfig> {
        let args = CliArgs::parse_from(self.argv());
        resolve_config(&args)
    }
}
