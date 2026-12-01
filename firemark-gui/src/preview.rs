use eframe::egui;
use firemark::render::canvas::Canvas;
use firemark::watermark::create_renderer;
use firemark::watermark::filigrane::render_filigrane;
use image::RgbaImage;

use crate::app::{FiremarkApp, StatusKind};

impl FiremarkApp {
    /// PDF 翻页：delta 为 +1 或 -1，越界时夹取到有效范围。
    pub(crate) fn go_page(&mut self, delta: i32) {
        if let Some(total) = self.pdf_total_pages {
            let new = (self.pdf_current_page as i32 + delta).clamp(1, total as i32);
            if new != self.pdf_current_page as i32 {
                self.pdf_current_page = new as usize;
                self.preview_dirty = true;
            }
        }
    }


    pub(crate) fn load_preview_texture(&mut self, ctx: &egui::Context, src: RgbaImage) {
        let (w, h) = (src.width(), src.height());
        if self.main_text.is_empty() {
            // 无文字水印时直接展示原图本身。
            let color_image =
                egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &src.into_raw());
            self.set_preview_texture(ctx, color_image);
            self.set_status(StatusKind::Info, format!("Loaded ({w}x{h})."));
            return;
        }
        let config = match self.build_config() {
            Ok(c) => c,
            Err(e) => {
                self.set_status(StatusKind::Error, format!("Config error: {e}"));
                return;
            }
        };
        let renderer = create_renderer(config.watermark_type);
        let mut wm = match renderer.render(&config, w, h) {
            Ok(c) => c,
            Err(e) => {
                self.set_status(StatusKind::Error, format!("Render error: {e}"));
                return;
            }
        };
        // 叠加 filigrane 安全图案，与生成管线保持一致。
        let fil_opacity = config.opacity * 0.36;
        let filigrane = render_filigrane(w, h, config.color, fil_opacity, config.filigrane);
        wm.blit(&filigrane, 0, 0);
        let mut base = Canvas::from_image(src);
        base.blit(&wm, 0, 0);
        let img = base.into_image();
        let color_image =
            egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &img.into_raw());
        self.set_preview_texture(ctx, color_image);
        self.set_status(StatusKind::Info, format!("Preview updated ({w}x{h})."));
    }

    fn set_preview_texture(&mut self, ctx: &egui::Context, color_image: egui::ColorImage) {
        match &mut self.preview_texture {
            Some(t) => t.set(color_image, Default::default()),
            None => {
                let t = ctx.load_texture("preview", color_image, Default::default());
                self.preview_texture = Some(t);
            }
        }
    }
}

impl FiremarkApp {
    pub(crate) fn start_preview(&mut self) {
        if self.task_message.is_some() || self.input.is_empty() {
            return;
        }
        let path = std::path::PathBuf::from(&self.input);
        let is_pdf = matches!(
            firemark::pipeline::io::detect_format(&path),
            Ok(firemark::pipeline::io::FileFormat::Pdf)
        );
        if is_pdf {
            match firemark::pipeline::pdf_pipeline::pdf_page_count(&path) {
                Ok(total) => {
                    let total = (total as usize).max(1);
                    self.pdf_total_pages = Some(total);
                    self.pdf_current_page = self.pdf_current_page.clamp(1, total);
                }
                Err(error) => {
                    self.set_status(StatusKind::Error, format!("Failed to read PDF: {error}"));
                    return;
                }
            }
        } else {
            self.pdf_total_pages = None;
            self.pdf_current_page = 1;
        }
        let page = self.pdf_current_page as u32;
        let config = match self.build_config() {
            Ok(config) => config,
            Err(error) => {
                self.set_status(StatusKind::Error, format!("Config error: {error}"));
                return;
            }
        };
        let (sender, receiver) = std::sync::mpsc::channel();
        self.task_receiver = Some(receiver);
        self.task_message = Some("Rendering preview...");
        self.set_status(StatusKind::Info, "Rendering preview...");
        std::thread::spawn(move || {
            let result = render_preview_image(path.to_string_lossy().as_ref(), page, config)
                .map(Some)
                .map_err(|error| error.to_string());
            let _ = sender.send(result);
        });
    }
}


fn render_preview_image(
    path: &str,
    page: u32,
    config: firemark::config::types::WatermarkConfig,
) -> anyhow::Result<RgbaImage> {
    let source = if matches!(
        firemark::pipeline::io::detect_format(std::path::Path::new(path)),
        Ok(firemark::pipeline::io::FileFormat::Pdf)
    ) {
        firemark::pipeline::pdf_pipeline::rasterize_pdf_preview(
            std::path::Path::new(path),
            page,
            150,
        )?
    } else {
        image::open(path)?.to_rgba8()
    };
    let (w, h) = (source.width(), source.height());
    if config.main_text.is_empty() {
        return Ok(source);
    }
    let renderer = create_renderer(config.watermark_type);
    let mut wm = renderer.render(&config, w, h)?;
    let filigrane = render_filigrane(w, h, config.color, config.opacity * 0.36, config.filigrane);
    wm.blit(&filigrane, 0, 0);
    let mut base = Canvas::from_image(source);
    base.blit(&wm, 0, 0);
    Ok(base.into_image())
}
