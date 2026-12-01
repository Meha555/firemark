use clap::Parser;
use eframe::egui;
use firemark::cli::args::{
    BackgroundPattern, BlendMode, BorderStyle, CliArgs, FiligraneStyle, FontStyle, FontWeight,
    Position,
};
use firemark::config::merge::resolve_config;
use firemark::pipeline::dispatch;
use firemark::watermark::WatermarkType;

use crate::app::{FiremarkApp, StatusKind};

const TYPES: &[WatermarkType] = &[
    WatermarkType::Diagonal,
    WatermarkType::Stamp,
    WatermarkType::Stencil,
    WatermarkType::Typewriter,
    WatermarkType::Handwritten,
    WatermarkType::Redacted,
    WatermarkType::Badge,
    WatermarkType::Ribbon,
    WatermarkType::Seal,
    WatermarkType::Frame,
    WatermarkType::Tile,
    WatermarkType::Mosaic,
    WatermarkType::Weave,
    WatermarkType::Ghost,
    WatermarkType::Watercolor,
    WatermarkType::Noise,
    WatermarkType::Halftone,
];

const POSITIONS: &[Position] = &[
    Position::Center,
    Position::TopLeft,
    Position::TopRight,
    Position::BottomLeft,
    Position::BottomRight,
    Position::Tile,
];

const FONT_WEIGHTS: &[FontWeight] = &[
    FontWeight::Thin,
    FontWeight::Light,
    FontWeight::Regular,
    FontWeight::Bold,
    FontWeight::Black,
];

const FILIGRANES: &[FiligraneStyle] = &[
    FiligraneStyle::Full,
    FiligraneStyle::Guilloche,
    FiligraneStyle::Rosette,
    FiligraneStyle::Crosshatch,
    FiligraneStyle::Border,
    FiligraneStyle::Lissajous,
    FiligraneStyle::Moire,
    FiligraneStyle::Spiral,
    FiligraneStyle::Mesh,
    FiligraneStyle::Plume,
    FiligraneStyle::Constellation,
    FiligraneStyle::Ripple,
    FiligraneStyle::None,
];

const BLENDS: &[BlendMode] = &[
    BlendMode::Normal,
    BlendMode::Multiply,
    BlendMode::Screen,
    BlendMode::Overlay,
    BlendMode::SoftLight,
];

const FONT_STYLES: &[FontStyle] = &[FontStyle::Normal, FontStyle::Italic];

const BACKGROUNDS: &[BackgroundPattern] = &[
    BackgroundPattern::None,
    BackgroundPattern::Grid,
    BackgroundPattern::Dots,
    BackgroundPattern::Lines,
    BackgroundPattern::Crosshatch,
];

const BORDER_STYLES: &[BorderStyle] =
    &[BorderStyle::Solid, BorderStyle::Dashed, BorderStyle::Dotted];

pub(crate) fn position_name(p: Position) -> &'static str {
    match p {
        Position::Center => "center",
        Position::TopLeft => "top-left",
        Position::TopRight => "top-right",
        Position::BottomLeft => "bottom-left",
        Position::BottomRight => "bottom-right",
        Position::Tile => "tile",
    }
}

pub(crate) fn font_weight_name(w: FontWeight) -> &'static str {
    match w {
        FontWeight::Thin => "thin",
        FontWeight::Light => "light",
        FontWeight::Regular => "regular",
        FontWeight::Bold => "bold",
        FontWeight::Black => "black",
    }
}

pub(crate) fn filigrane_name(f: FiligraneStyle) -> &'static str {
    match f {
        FiligraneStyle::Full => "full",
        FiligraneStyle::Guilloche => "guilloche",
        FiligraneStyle::Rosette => "rosette",
        FiligraneStyle::Crosshatch => "crosshatch",
        FiligraneStyle::Border => "border",
        FiligraneStyle::Lissajous => "lissajous",
        FiligraneStyle::Moire => "moire",
        FiligraneStyle::Spiral => "spiral",
        FiligraneStyle::Mesh => "mesh",
        FiligraneStyle::Plume => "plume",
        FiligraneStyle::Constellation => "constellation",
        FiligraneStyle::Ripple => "ripple",
        FiligraneStyle::None => "none",
    }
}

pub(crate) fn blend_name(b: BlendMode) -> &'static str {
    match b {
        BlendMode::Normal => "normal",
        BlendMode::Multiply => "multiply",
        BlendMode::Screen => "screen",
        BlendMode::Overlay => "overlay",
        BlendMode::SoftLight => "soft-light",
    }
}

pub(crate) fn font_style_name(s: FontStyle) -> &'static str {
    match s {
        FontStyle::Normal => "normal",
        FontStyle::Italic => "italic",
    }
}

pub(crate) fn background_name(b: BackgroundPattern) -> &'static str {
    match b {
        BackgroundPattern::None => "none",
        BackgroundPattern::Grid => "grid",
        BackgroundPattern::Dots => "dots",
        BackgroundPattern::Lines => "lines",
        BackgroundPattern::Crosshatch => "crosshatch",
    }
}

pub(crate) fn border_style_name(s: BorderStyle) -> &'static str {
    match s {
        BorderStyle::Solid => "solid",
        BorderStyle::Dashed => "dashed",
        BorderStyle::Dotted => "dotted",
    }
}

/// 字体下拉框的展示标签：空字符串表示内置 sans，路径直接展示文件名。
fn font_label(font: &str) -> String {
    match font {
        "" => "Default (sans)".to_string(),
        "mono" => "Monospace".to_string(),
        p => p.to_string(),
    }
}

/// 把颜色字符串（hex 或颜色名）解析为 egui 的色值，解析失败回退到白色。
fn color_to_color32(s: &str) -> egui::Color32 {
    firemark::render::color::parse_color(s)
        .map(|[r, g, b, a]| egui::Color32::from_rgba_unmultiplied(r, g, b, a))
        .unwrap_or(egui::Color32::WHITE)
}

/// 把 egui 色值转为 hex 字符串，忽略 alpha（透明度由 opacity 控制）。
fn color32_to_hex(c: egui::Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

impl FiremarkApp {
    /// 处理拖入窗口的图片文件，取第一个文件的路径。
    pub(crate) fn handle_drops(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if let Some(file) = dropped.first() {
            self.input = file.path().to_string_lossy().to_string();
            self.preview_dirty = true;
        }
    }

    /// 左侧控制面板，按功能分组。参数调整不触发预览，由「Preview」按钮显式触发。
    pub(crate) fn controls(&mut self, ui: &mut egui::Ui) {
        ui.heading("firemark");
        ui.separator();

        egui::CollapsingHeader::new("Content")
            .default_open(true)
            .show(ui, |ui| {
                ui.label("Input file");
                ui.horizontal(|ui| {
                    let browse_width = 86.0;
                    let input_width =
                        (ui.available_width() - browse_width - ui.spacing().item_spacing.x)
                            .max(80.0);
                    ui.add_sized(
                        [input_width, 24.0],
                        egui::TextEdit::singleline(&mut self.input),
                    );
                    if ui
                        .add_sized([browse_width, 24.0], egui::Button::new("Browse…"))
                        .clicked()
                    {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter(
                                "Supported files",
                                firemark::pipeline::io::FileFormat::formats_string(),
                            )
                            .pick_file()
                        {
                            self.input = path.to_string_lossy().to_string();
                            self.preview_dirty = true;
                        }
                    }
                });

                ui.label("Output (optional)");
                Self::full_width_text_edit(ui, &mut self.output);

                ui.label("Suffix (optional)");
                Self::full_width_text_edit(ui, &mut self.suffix);

                ui.label("Main text");
                let width = ui.available_width();
                ui.add_sized(
                    [width, 60.0],
                    egui::TextEdit::multiline(&mut self.main_text),
                );

                ui.label("Secondary text");
                Self::full_width_text_edit(ui, &mut self.secondary_text);

                ui.label("Image watermark (optional)");
                ui.horizontal(|ui| {
                    let browse_width = 86.0;
                    let input_width =
                        (ui.available_width() - browse_width - ui.spacing().item_spacing.x)
                            .max(80.0);
                    ui.add_sized(
                        [input_width, 24.0],
                        egui::TextEdit::singleline(&mut self.image),
                    );
                    if ui
                        .add_sized([browse_width, 24.0], egui::Button::new("Browse…"))
                        .clicked()
                    {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Image", firemark::pipeline::io::FileFormat::formats_string())
                            .pick_file()
                        {
                            self.image = path.to_string_lossy().to_string();
                            self.preview_dirty = true;
                        }
                    }
                });

                ui.label("QR data (optional)");
                Self::full_width_text_edit(ui, &mut self.qr_data);

                combo(
                    ui,
                    "qr-position",
                    &mut self.qr_code_position,
                    POSITIONS,
                    |p| position_name(p).to_string(),
                );
                ui.label("QR size (optional, empty = auto)");
                Self::full_width_text_edit(ui, &mut self.qr_code_size);
                ui.label("Template (optional)");
                Self::full_width_text_edit(ui, &mut self.template);
            });

        egui::CollapsingHeader::new("Typography")
            .default_open(true)
            .show(ui, |ui| {
                combo(ui, "type", &mut self.watermark_type, TYPES, |t| {
                    t.to_string()
                });

                ui.label("Font");
                let font_label = font_label(&self.font);
                egui::ComboBox::from_id_salt("font")
                    .width(ui.available_width())
                    .selected_text(font_label)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.font, String::new(), "Default (sans)");
                        ui.selectable_value(&mut self.font, "mono".to_string(), "Monospace");
                        if ui.button("Browse font file…").clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("Font", &["ttf", "otf"])
                                .pick_file()
                            {
                                self.font = path.to_string_lossy().to_string();
                                self.preview_dirty = true;
                            }
                        }
                    });

                combo(
                    ui,
                    "font-weight",
                    &mut self.font_weight,
                    FONT_WEIGHTS,
                    |w| font_weight_name(w).to_string(),
                );

                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.auto_font_size, "Auto");
                    if ui
                        .add_enabled(
                            !self.auto_font_size,
                            egui::DragValue::new(&mut self.font_size)
                                .range(1.0..=500.0)
                                .speed(1.0)
                                .suffix(" px"),
                        )
                        .changed()
                    {
                        self.preview_dirty = true;
                    }
                });

                combo(ui, "font-style", &mut self.font_style, FONT_STYLES, |s| {
                    font_style_name(s).to_string()
                });
                ui.label("Letter spacing (optional)");
                Self::full_width_text_edit(ui, &mut self.letter_spacing);
            });

        egui::CollapsingHeader::new("Layout")
            .default_open(true)
            .show(ui, |ui| {
                combo(ui, "position", &mut self.position, POSITIONS, |p| {
                    position_name(p).to_string()
                });
                ui.add(egui::Slider::new(&mut self.rotation, -90.0..=90.0).text("Rotation"));
                ui.add(egui::Slider::new(&mut self.scale, 0.05..=1.0).text("Scale"));
                ui.label("Margin (optional)");
                Self::full_width_text_edit(ui, &mut self.margin);
                ui.label("Tile spacing (optional)");
                Self::full_width_text_edit(ui, &mut self.tile_spacing);
                ui.label("Tile rows (optional)");
                Self::full_width_text_edit(ui, &mut self.tile_rows);
                ui.label("Tile cols (optional)");
                Self::full_width_text_edit(ui, &mut self.tile_cols);
                ui.label("Offset (optional, \"x,y\")");
                Self::full_width_text_edit(ui, &mut self.offset);
            });

        egui::CollapsingHeader::new("Style")
            .default_open(true)
            .show(ui, |ui| {
                ui.label("Color");
                ui.horizontal(|ui| {
                    let mut color32 = color_to_color32(&self.color);
                    if ui.color_edit_button_srgba(&mut color32).changed() {
                        self.color = color32_to_hex(color32);
                    }
                    Self::full_width_text_edit(ui, &mut self.color);
                });

                ui.add(egui::Slider::new(&mut self.opacity, 0.0..=1.0).text("Opacity"));

                combo(ui, "background", &mut self.background, BACKGROUNDS, |b| {
                    background_name(b).to_string()
                });
                ui.label("Background color (optional)");
                Self::full_width_text_edit(ui, &mut self.bg_color);
                ui.add(
                    egui::Slider::new(&mut self.bg_opacity, 0.0..=1.0).text("Background opacity"),
                );

                combo(ui, "blend", &mut self.blend, BLENDS, |b| {
                    blend_name(b).to_string()
                });

                ui.checkbox(&mut self.border, "Border");
                ui.label("Border color (optional)");
                Self::full_width_text_edit(ui, &mut self.border_color);
                ui.label("Border width (optional)");
                Self::full_width_text_edit(ui, &mut self.border_width);
                combo(
                    ui,
                    "border-style",
                    &mut self.border_style,
                    BORDER_STYLES,
                    |s| border_style_name(s).to_string(),
                );

                ui.checkbox(&mut self.shadow, "Shadow");
                ui.label("Shadow color (optional)");
                Self::full_width_text_edit(ui, &mut self.shadow_color);
                ui.label("Shadow offset (optional, \"x,y\")");
                Self::full_width_text_edit(ui, &mut self.shadow_offset);
                ui.label("Shadow blur (optional)");
                Self::full_width_text_edit(ui, &mut self.shadow_blur);
                ui.add(
                    egui::Slider::new(&mut self.shadow_opacity, 0.0..=1.0).text("Shadow opacity"),
                );

                ui.checkbox(&mut self.invert, "Invert");
                ui.checkbox(&mut self.grayscale, "Grayscale");
                ui.checkbox(&mut self.no_anti_ai, "Disable anti-AI hardening");
                ui.checkbox(&mut self.no_copy_poison, "Disable PDF copy poisoning");
                combo(ui, "filigrane", &mut self.filigrane, FILIGRANES, |f| {
                    filigrane_name(f).to_string()
                });
            });

        egui::CollapsingHeader::new("Input & Output")
            .default_open(false)
            .show(ui, |ui| {
                ui.checkbox(&mut self.recursive, "Recursive (-R)");
                ui.label("Jobs (optional, empty = CPU count)");
                Self::full_width_text_edit(ui, &mut self.jobs);
                ui.checkbox(&mut self.overwrite, "Overwrite");
            });

        egui::CollapsingHeader::new("PDF")
            .default_open(false)
            .show(ui, |ui| {
                ui.label("Pages (optional, e.g. 1,3-5 or all)");
                Self::full_width_text_edit(ui, &mut self.pages);
                ui.label("Skip pages (optional)");
                Self::full_width_text_edit(ui, &mut self.skip_pages);
                ui.label("Layer name (optional)");
                Self::full_width_text_edit(ui, &mut self.layer_name);
                ui.checkbox(&mut self.no_flatten, "No flatten");
                ui.checkbox(&mut self.behind, "Behind");
            });

        egui::CollapsingHeader::new("Quality")
            .default_open(false)
            .show(ui, |ui| {
                ui.label("JPEG quality (optional, 1-100)");
                Self::full_width_text_edit(ui, &mut self.quality);
                ui.label("DPI (optional)");
                Self::full_width_text_edit(ui, &mut self.dpi);
                ui.checkbox(&mut self.strip_metadata, "Strip metadata");
                ui.label("PNG compression (optional, 0-9)");
                Self::full_width_text_edit(ui, &mut self.png_compression);
                ui.label("Color profile (optional)");
                Self::full_width_text_edit(ui, &mut self.color_profile);
            });
    }

    /// 固定在侧栏底部的操作区：按钮、命令块、状态。
    pub(crate) fn actions(&mut self, ui: &mut egui::Ui) {
        ui.separator();

        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(self.task_message.is_none(), egui::Button::new("Preview"))
                .clicked()
            {
                self.preview_dirty = true;
            }
            if ui
                .add_enabled(self.task_message.is_none(), egui::Button::new("Generate"))
                .clicked()
            {
                self.generate();
            }
            if ui.button("Import config").clicked() {
                self.import_config();
            }
            if ui.button("Export config").clicked() {
                self.export_config();
            }
        });

        ui.separator();

        self.command_block(ui);

        ui.separator();
        let status_color = match self.status_kind {
            StatusKind::Info => ui.visuals().text_color(),
            StatusKind::Success => egui::Color32::from_rgb(0x35, 0xB6, 0x50),
            StatusKind::Error => egui::Color32::from_rgb(0xE0, 0x50, 0x50),
        };
        ui.label(egui::RichText::new(&self.status).color(status_color));
    }

    /// 右侧预览：图片按可用区域等比例缩放并居中。底部居中显示缩放与翻页控件。
    pub(crate) fn preview(&mut self, ui: &mut egui::Ui) {
        let current_zoom = self.zoom.unwrap_or(1.0);

        // ctrl + 滚轮缩放；普通滚轮用于滚动。
        let zoom_delta = ui.input(|i| i.zoom_delta());
        if zoom_delta != 1.0 {
            self.zoom = Some((current_zoom * zoom_delta).clamp(0.1, 10.0));
        }

        // 工具条固定在预览区底部；无预览内容时不显示。
        if self.preview_texture.is_some() {
            egui::Panel::bottom("preview-toolbar").show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("−").clicked() {
                        self.zoom = Some((current_zoom / 1.2).max(0.1));
                    }
                    ui.label(format!("{:.0}%", current_zoom * 100.0));
                    if ui.button("+").clicked() {
                        self.zoom = Some((current_zoom * 1.2).min(10.0));
                    }
                    if ui.button("Fit").clicked() {
                        self.zoom = None;
                        self.pan_offset = egui::Vec2::ZERO;
                    }
                    if let Some(total) = self.pdf_total_pages {
                        ui.separator();
                        if ui.button("←").clicked() {
                            self.go_page(-1);
                        }
                        ui.label(format!("Page {}/{}", self.pdf_current_page, total));
                        if ui.button("→").clicked() {
                            self.go_page(1);
                        }
                    }
                });
            });
        }

        egui::CentralPanel::default().show(ui, |ui| {
            let available = ui.available_size();
            if let Some(t) = &self.preview_texture {
                let size = t.size_vec2();
                if let Some(z) = self.zoom {
                    // 拖拽平移：内容跟随鼠标移动。
                    let pan_response = ui.interact(
                        ui.available_rect_before_wrap(),
                        ui.make_persistent_id("pan-area"),
                        egui::Sense::drag(),
                    );
                    if pan_response.dragged() {
                        self.pan_offset -= pan_response.drag_delta();
                    }
                    egui::ScrollArea::both()
                        .scroll_offset(self.pan_offset)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add(egui::Image::from_texture(t).fit_to_exact_size(size * z));
                        });
                } else {
                    ui.allocate_ui_with_layout(
                        available,
                        egui::Layout::centered_and_justified(egui::Direction::TopDown),
                        |ui| {
                            ui.add(
                                egui::Image::from_texture(t)
                                    .shrink_to_fit()
                                    .max_size(available),
                            );
                        },
                    );
                }
            } else if self.input.is_empty() {
                ui.allocate_ui_with_layout(
                    available,
                    egui::Layout::centered_and_justified(egui::Direction::TopDown),
                    |ui| {
                        ui.label("Drag an image here or browse to begin.");
                    },
                );
            }
            if let Some(message) = self.task_message {
                // 使用中央预览面板的完整矩形，避免遮罩落到内容布局的剩余区域。
                let overlay = ui.max_rect();
                ui.painter().rect_filled(
                    overlay,
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(0, 0, 0, 110),
                );
                egui::Area::new(ui.make_persistent_id("preview-loading"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(overlay.center())
                    .pivot(egui::Align2::CENTER_CENTER)
                    .show(ui.ctx(), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.spinner();
                            ui.label(egui::RichText::new(message).color(egui::Color32::WHITE));
                        });
                    });
            }
        });
    }

    fn command_block(&mut self, ui: &mut egui::Ui) {
        ui.label("Command");
        let bg = egui::Color32::from_rgb(24, 26, 31);
        let fg = egui::Color32::from_rgb(220, 220, 220);
        let response = egui::Frame::new()
            .fill(bg)
            .corner_radius(6.0)
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(self.command_string())
                            .monospace()
                            .color(fg),
                    )
                    .wrap(),
                );
            });

        let pointer_in_block = ui.input(|input| {
            input
                .pointer
                .hover_pos()
                .is_some_and(|position| response.response.rect.contains(position))
        });
        if pointer_in_block {
            let rect = response.response.rect;
            let button_width = 56.0;
            let button_height = 24.0;
            let button_rect = egui::Rect::from_min_size(
                egui::pos2(
                    (rect.right() - button_width - 6.0).max(rect.left() + 6.0),
                    rect.top() + 4.0,
                ),
                egui::vec2(button_width, button_height),
            );
            let button_response = ui.interact(
                button_rect,
                ui.make_persistent_id("copy-button"),
                egui::Sense::click(),
            );
            let visuals = if button_response.hovered() {
                &ui.visuals().widgets.hovered
            } else {
                &ui.visuals().widgets.inactive
            };
            ui.painter()
                .rect_filled(button_rect, egui::CornerRadius::same(4), visuals.bg_fill);
            ui.painter().text(
                button_rect.center(),
                egui::Align2::CENTER_CENTER,
                "Copy",
                egui::FontId::proportional(12.0),
                visuals.text_color(),
            );
            if button_response.clicked() {
                ui.copy_text(self.command_string());
                self.set_status(StatusKind::Success, "Command copied.");
            }
        }
    }

    /// 从 TOML 配置文件导入参数并填回表单。
    pub(crate) fn import_config(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("TOML", &["toml"])
            .pick_file()
        else {
            return;
        };
        let content = match std::fs::read_to_string(&path) {
            Ok(c) => c,
            Err(e) => {
                self.set_status(StatusKind::Error, format!("Failed to read config: {e}"));
                return;
            }
        };
        let cfg: firemark::config::loader::TomlConfig = match toml::from_str(&content) {
            Ok(c) => c,
            Err(e) => {
                self.set_status(StatusKind::Error, format!("Config parse error: {e}"));
                return;
            }
        };
        self.apply_toml(cfg);
        self.preview_dirty = true;
        self.set_status(StatusKind::Success, format!("Config imported from {}.", path.display()));
    }

    /// 把 TomlConfig 的字段逐项写回表单字段，未出现的字段保持现状。
    fn apply_toml(&mut self, c: firemark::config::loader::TomlConfig) {
        if let Some(v) = c.output {
            self.output = v.to_string_lossy().to_string();
        }
        if let Some(v) = c.suffix {
            self.suffix = v;
        }
        if let Some(v) = c.recursive {
            self.recursive = v;
        }
        if let Some(v) = c.jobs {
            self.jobs = v.to_string();
        }
        if let Some(v) = c.overwrite {
            self.overwrite = v;
        }
        if let Some(v) = c.watermark_type {
            self.watermark_type = v;
        }
        if let Some(v) = c.main_text {
            self.main_text = v;
        }
        if let Some(v) = c.secondary_text {
            self.secondary_text = v;
        }
        if let Some(v) = c.image_path {
            self.image = v.to_string_lossy().to_string();
        }
        if let Some(v) = c.qr_data {
            self.qr_data = v;
        }
        if let Some(v) = c.qr_code_position {
            self.qr_code_position = v;
        }
        if let Some(v) = c.qr_code_size {
            self.qr_code_size = v.to_string();
        }
        if let Some(v) = c.template {
            self.template = v;
        }
        if let Some(v) = c.font {
            self.font = v;
        }
        if let Some(v) = c.font_size {
            self.font_size = v;
            self.auto_font_size = false;
        }
        if let Some(v) = c.font_weight {
            self.font_weight = v;
        }
        if let Some(v) = c.font_style {
            self.font_style = v;
        }
        if let Some(v) = c.letter_spacing {
            self.letter_spacing = format!("{v}");
        }
        if let Some(v) = c.position {
            self.position = v;
        }
        if let Some(v) = c.rotation {
            self.rotation = v;
        }
        if let Some(v) = c.margin {
            self.margin = v.to_string();
        }
        if let Some(v) = c.scale {
            self.scale = v;
        }
        if let Some(v) = c.tile_spacing {
            self.tile_spacing = v.to_string();
        }
        if let Some(v) = c.tile_rows {
            self.tile_rows = v.to_string();
        }
        if let Some(v) = c.tile_cols {
            self.tile_cols = v.to_string();
        }
        if let Some(v) = c.offset {
            self.offset = format!("{},{}", v[0], v[1]);
        }
        if let Some(v) = c.color {
            self.color = v;
        }
        if let Some(v) = c.opacity {
            self.opacity = v;
        }
        if let Some(v) = c.background {
            self.background = v;
        }
        if let Some(v) = c.bg_color {
            self.bg_color = v;
        }
        if let Some(v) = c.bg_opacity {
            self.bg_opacity = v;
        }
        if let Some(v) = c.blend {
            self.blend = v;
        }
        if let Some(v) = c.border {
            self.border = v;
        }
        if let Some(v) = c.border_color {
            self.border_color = v;
        }
        if let Some(v) = c.border_width {
            self.border_width = v.to_string();
        }
        if let Some(v) = c.border_style {
            self.border_style = v;
        }
        if let Some(v) = c.shadow {
            self.shadow = v;
        }
        if let Some(v) = c.shadow_color {
            self.shadow_color = v;
        }
        if let Some(v) = c.shadow_offset {
            self.shadow_offset = format!("{},{}", v[0], v[1]);
        }
        if let Some(v) = c.shadow_blur {
            self.shadow_blur = v.to_string();
        }
        if let Some(v) = c.shadow_opacity {
            self.shadow_opacity = v;
        }
        if let Some(v) = c.invert {
            self.invert = v;
        }
        if let Some(v) = c.grayscale {
            self.grayscale = v;
        }
        if let Some(v) = c.anti_ai {
            self.no_anti_ai = !v;
        }
        if let Some(v) = c.copy_poison {
            self.no_copy_poison = !v;
        }
        if let Some(v) = c.filigrane {
            self.filigrane = v;
        }
        if let Some(v) = c.pages {
            self.pages = v;
        }
        if let Some(v) = c.skip_pages {
            self.skip_pages = v;
        }
        if let Some(v) = c.layer_name {
            self.layer_name = v;
        }
        if let Some(v) = c.flatten {
            self.no_flatten = !v;
        }
        if let Some(v) = c.behind {
            self.behind = v;
        }
        if let Some(v) = c.quality {
            self.quality = v.to_string();
        }
        if let Some(v) = c.dpi {
            self.dpi = v.to_string();
        }
        if let Some(v) = c.strip_metadata {
            self.strip_metadata = v;
        }
        if let Some(v) = c.png_compression {
            self.png_compression = v.to_string();
        }
        if let Some(v) = c.color_profile {
            self.color_profile = v.to_string_lossy().to_string();
        }
    }

    fn to_toml_config(&self) -> firemark::config::loader::TomlConfig {
        use std::path::PathBuf;

        let parse_u32 = |value: &str| value.trim().parse::<u32>().ok();
        let parse_f32 = |value: &str| value.trim().parse::<f32>().ok();
        let parse_offset = |value: &str| {
            let mut parts = value.split(',').map(str::trim);
            Some([parts.next()?.parse::<i32>().ok()?, parts.next()?.parse::<i32>().ok()?])
        };
        let config = firemark::config::loader::TomlConfig {
            output: (!self.output.is_empty()).then(|| PathBuf::from(&self.output)),
            suffix: (!self.suffix.is_empty()).then(|| self.suffix.clone()),
            recursive: Some(self.recursive),
            jobs: self.jobs.trim().parse().ok(),
            overwrite: Some(self.overwrite),
            watermark_type: Some(self.watermark_type),
            main_text: (!self.main_text.is_empty()).then(|| self.main_text.clone()),
            secondary_text: (!self.secondary_text.is_empty()).then(|| self.secondary_text.clone()),
            image_path: (!self.image.is_empty()).then(|| PathBuf::from(&self.image)),
            qr_data: (!self.qr_data.is_empty()).then(|| self.qr_data.clone()),
            qr_code_position: Some(self.qr_code_position),
            qr_code_size: parse_u32(&self.qr_code_size),
            template: (!self.template.is_empty()).then(|| self.template.clone()),
            font: (!self.font.is_empty()).then(|| self.font.clone()),
            font_size: (!self.auto_font_size).then_some(self.font_size),
            font_weight: Some(self.font_weight),
            font_style: Some(self.font_style),
            letter_spacing: parse_f32(&self.letter_spacing),
            position: Some(self.position),
            rotation: Some(self.rotation),
            margin: parse_u32(&self.margin),
            scale: Some(self.scale),
            tile_spacing: parse_u32(&self.tile_spacing),
            tile_rows: parse_u32(&self.tile_rows),
            tile_cols: parse_u32(&self.tile_cols),
            offset: parse_offset(&self.offset),
            color: Some(self.color.clone()),
            opacity: Some(self.opacity),
            background: Some(self.background),
            bg_color: (!self.bg_color.is_empty()).then(|| self.bg_color.clone()),
            bg_opacity: Some(self.bg_opacity),
            blend: Some(self.blend),
            border: Some(self.border),
            border_color: (!self.border_color.is_empty()).then(|| self.border_color.clone()),
            border_width: parse_u32(&self.border_width),
            border_style: Some(self.border_style),
            shadow: Some(self.shadow),
            shadow_color: (!self.shadow_color.is_empty()).then(|| self.shadow_color.clone()),
            shadow_offset: parse_offset(&self.shadow_offset),
            shadow_blur: parse_u32(&self.shadow_blur),
            shadow_opacity: Some(self.shadow_opacity),
            invert: Some(self.invert),
            grayscale: Some(self.grayscale),
            filigrane: Some(self.filigrane),
            anti_ai: Some(!self.no_anti_ai),
            pages: (!self.pages.is_empty()).then(|| self.pages.clone()),
            skip_pages: (!self.skip_pages.is_empty()).then(|| self.skip_pages.clone()),
            layer_name: (!self.layer_name.is_empty()).then(|| self.layer_name.clone()),
            flatten: Some(!self.no_flatten),
            copy_poison: Some(!self.no_copy_poison),
            behind: Some(self.behind),
            quality: self.quality.trim().parse().ok(),
            dpi: self.dpi.trim().parse().ok(),
            strip_metadata: Some(self.strip_metadata),
            png_compression: self.png_compression.trim().parse().ok(),
            color_profile: (!self.color_profile.is_empty()).then(|| PathBuf::from(&self.color_profile)),
            preset: Default::default(),
        };
        config
    }

    /// 把当前参数导出为 firemark 原生的 TOML 配置格式。
    pub(crate) fn export_config(&mut self) {
        let config = self.to_toml_config();
        let toml_str = match toml::to_string_pretty(&config) {
            Ok(s) => s,
            Err(e) => {
                self.set_status(StatusKind::Error, format!("Serialize error: {e}"));
                return;
            }
        };
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("TOML", &["toml"])
            .set_file_name("firemark.toml")
            .save_file()
        {
            match std::fs::write(&path, toml_str) {
                Ok(()) => self.set_status(StatusKind::Success, format!("Config exported to {}.", path.display())),
                Err(e) => self.set_status(StatusKind::Error, format!("Failed to write config: {e}")),
            }
        }
    }

    /// 构造 CliArgs 并在后台线程走现有 dispatch 管线生成输出。
    pub(crate) fn generate(&mut self) {
        if self.input.is_empty() {
            self.set_status(StatusKind::Error, "Select an input file first.");
            return;
        }
        if self.main_text.is_empty() {
            self.set_status(StatusKind::Error, "Enter main text first.");
            return;
        }
        if self.task_message.is_some() {
            return;
        }
        let args = CliArgs::parse_from(self.argv());
        let config = match resolve_config(&args) {
            Ok(c) => c,
            Err(e) => {
                self.set_status(StatusKind::Error, format!("Config error: {e}"));
                return;
            }
        };
        let (sender, receiver) = std::sync::mpsc::channel();
        self.task_receiver = Some(receiver);
        self.task_message = Some("Generating watermark...");
        self.set_status(StatusKind::Info, "Generating watermark...");
        std::thread::spawn(move || {
            let result = dispatch(&config, &args)
                .map(|_| None)
                .map_err(|e| e.to_string());
            let _ = sender.send(result);
        });
    }

    /// 填满当前面板宽度的单行文本输入框。
    fn full_width_text_edit(ui: &mut egui::Ui, text: &mut String) {
        let width = ui.available_width();
        ui.add_sized([width, 24.0], egui::TextEdit::singleline(text));
    }
}

/// 下拉框辅助：以 items 列表渲染一个枚举选择控件。
fn combo<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    id: &str,
    selected: &mut T,
    items: &[T],
    name: impl Fn(T) -> String,
) {
    egui::ComboBox::from_id_salt(id)
        .width(ui.available_width())
        .selected_text(name(*selected))
        .show_ui(ui, |ui| {
            for &item in items {
                ui.selectable_value(selected, item, name(item));
            }
        });
}
