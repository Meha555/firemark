use std::sync::mpsc::Receiver;

use eframe::egui;
use image::RgbaImage;
use firemark::cli::args::{
    BackgroundPattern, BlendMode, BorderStyle, FiligraneStyle, FontStyle, FontWeight, Position,
};
use firemark::watermark::WatermarkType;

/// 状态栏消息的类型，决定显示颜色。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Info,
    Success,
    Error,
}

/// GUI 应用的持久状态。字段对 crate 内其他模块公开，便于按职责拆分方法。
pub struct FiremarkApp {
    // ── 输入输出 ──
    pub input: String,
    pub output: String,
    pub suffix: String,
    pub recursive: bool,
    pub jobs: String,
    pub overwrite: bool,

    // ── 内容与模板 ──
    pub main_text: String,
    pub secondary_text: String,
    pub image: String,
    pub qr_data: String,
    pub qr_code_position: Position,
    pub qr_code_size: String,
    pub template: String,

    // ── 排版 ──
    pub watermark_type: WatermarkType,
    pub font: String,
    pub font_weight: FontWeight,
    pub font_size: f32,
    pub auto_font_size: bool,
    pub font_style: FontStyle,
    pub letter_spacing: String,

    // ── 位置与布局 ──
    pub position: Position,
    pub rotation: f32,
    pub margin: String,
    pub scale: f32,
    pub tile_spacing: String,
    pub tile_rows: String,
    pub tile_cols: String,
    pub offset: String,

    // ── 样式 ──
    pub color: String,
    pub opacity: f32,
    pub background: BackgroundPattern,
    pub bg_color: String,
    pub bg_opacity: f32,
    pub blend: BlendMode,
    pub border: bool,
    pub border_color: String,
    pub border_width: String,
    pub border_style: BorderStyle,
    pub shadow: bool,
    pub shadow_color: String,
    pub shadow_offset: String,
    pub shadow_blur: String,
    pub shadow_opacity: f32,
    pub invert: bool,
    pub grayscale: bool,
    pub no_anti_ai: bool,
    pub no_copy_poison: bool,
    pub filigrane: FiligraneStyle,

    // ── PDF ──
    pub pages: String,
    pub skip_pages: String,
    pub layer_name: String,
    pub no_flatten: bool,
    pub behind: bool,

    // ── 输出质量 ──
    pub quality: String,
    pub dpi: String,
    pub strip_metadata: bool,
    pub png_compression: String,
    pub color_profile: String,

    pub preview_texture: Option<egui::TextureHandle>,
    pub preview_dirty: bool,
    pub pdf_current_page: usize,
    pub pdf_total_pages: Option<usize>,
    pub zoom: Option<f32>,
    pub pan_offset: egui::Vec2,
    pub task_receiver: Option<Receiver<Result<Option<RgbaImage>, String>>>,
    pub task_message: Option<&'static str>,
    pub status: String,
    pub status_kind: StatusKind,
}

impl Default for FiremarkApp {
    fn default() -> Self {
        Self {
            input: String::new(),
            output: String::new(),
            suffix: String::new(),
            recursive: false,
            jobs: String::new(),
            overwrite: false,

            // 初始无水印文字，拖入图片后直接展示原图。
            main_text: String::new(),
            secondary_text: String::new(),
            image: String::new(),
            qr_data: String::new(),
            qr_code_position: Position::Center,
            qr_code_size: String::new(),
            template: String::new(),

            watermark_type: WatermarkType::Diagonal,
            font: String::new(),
            font_weight: FontWeight::Regular,
            font_size: 40.0,
            auto_font_size: true,
            font_style: FontStyle::Normal,
            letter_spacing: String::new(),

            position: Position::Center,
            rotation: -45.0,
            margin: String::new(),
            scale: 0.4,
            tile_spacing: String::new(),
            tile_rows: String::new(),
            tile_cols: String::new(),
            offset: String::new(),

            color: "#0000FF".to_string(),
            opacity: 0.5,
            background: BackgroundPattern::None,
            bg_color: String::new(),
            bg_opacity: 0.15,
            blend: BlendMode::Normal,
            border: false,
            border_color: String::new(),
            border_width: String::new(),
            border_style: BorderStyle::Solid,
            shadow: false,
            shadow_color: String::new(),
            shadow_offset: String::new(),
            shadow_blur: String::new(),
            shadow_opacity: 0.4,
            invert: false,
            grayscale: false,
            no_anti_ai: false,
            no_copy_poison: false,
            filigrane: FiligraneStyle::Guilloche,

            pages: String::new(),
            skip_pages: String::new(),
            layer_name: String::new(),
            no_flatten: false,
            behind: false,

            quality: String::new(),
            dpi: String::new(),
            strip_metadata: false,
            png_compression: String::new(),
            color_profile: String::new(),

            preview_texture: None,
            preview_dirty: false,
            pdf_current_page: 1,
            pdf_total_pages: None,
            zoom: None,
            pan_offset: egui::Vec2::ZERO,
            task_receiver: None,
            task_message: None,
            status: "Drag an image here or browse to begin.".to_string(),
            status_kind: StatusKind::Info,
        }
    }
}

impl FiremarkApp {
    /// 统一设置状态消息及其类型。
    pub(crate) fn set_status(&mut self, kind: StatusKind, msg: impl Into<String>) {
        self.status_kind = kind;
        self.status = msg.into();
    }
}

impl FiremarkApp {
    pub(crate) fn poll_task(&mut self, ctx: &egui::Context) {
        let Some(receiver) = self.task_receiver.take() else {
            return;
        };
        match receiver.try_recv() {
            Ok(Ok(image)) => {
                self.task_message = None;
                if let Some(image) = image {
                    self.load_preview_texture(ctx, image);
                } else {
                    self.set_status(StatusKind::Success, "Watermark generated.");
                }
            }
            Ok(Err(error)) => {
                self.task_message = None;
                self.set_status(StatusKind::Error, error);
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                self.task_receiver = Some(receiver);
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.task_message = None;
                self.set_status(StatusKind::Error, "Background task stopped unexpectedly.");
            }
        }
    }
}

impl eframe::App for FiremarkApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.task_message.is_some() {
            ctx.request_repaint();
        }
        self.poll_task(ctx);
        if self.preview_dirty {
            self.preview_dirty = false;
            self.start_preview();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.handle_drops(ui.ctx());

        egui::Panel::left("controls")
            .default_size(380.0)
            .min_size(300.0)
            .max_size(560.0)
            .resizable(true)
            .show(ui, |ui| {
                egui::Panel::bottom("actions").show(ui, |ui| {
                    self.actions(ui);
                });
                egui::CentralPanel::default().show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("controls-scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            self.controls(ui);
                        });
                });
            });

        egui::CentralPanel::default().show(ui, |ui| {
            self.preview(ui);
        });
    }
}
