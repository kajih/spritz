use eframe::egui;
use egui::{ColorImage, Rect, TextureHandle, Vec2};

use crate::export::{ExportFormat, GridExport};
use crate::grid::{GridColor, GridParams};

// ─── App state ───────────────────────────────────────────────────────────────

/// Top-level application state.
#[derive(Default)]
pub struct App {
    /// GPU texture of the currently loaded image, if any.
    texture: Option<TextureHandle>,
    /// Original pixel dimensions of the loaded image, used for aspect-ratio scaling.
    image_size: Option<Vec2>,
    /// Raw RGBA pixel data of the loaded image, kept for cell export.
    image_data: Option<image::RgbaImage>,
    /// Sprite-sheet grid overlay settings.
    grid: GridParams,
    /// Current grid overlay color.
    grid_color: GridColor,
    /// Whether the export window is currently open.
    show_export_window: bool,
    /// Format selected in the export window.
    export_format: ExportFormat,
}

// ─── App methods ─────────────────────────────────────────────────────────────

impl App {
    /// Opens a native file dialog and loads the selected image into GPU memory.
    pub fn load_image(&mut self, ctx: &egui::Context) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg", "bmp", "gif", "tiff", "webp"])
            .pick_file()
        else {
            return;
        };

        let Ok(img) = image::open(&path) else { return };

        let img = img.to_rgba8();
        let (w, h) = img.dimensions();
        let color_image =
            ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw());

        self.image_size = Some(Vec2::new(w as f32, h as f32));
        self.texture    = Some(ctx.load_texture("loaded_image", color_image, Default::default()));
        self.image_data = Some(img);
    }

    /// Opens a file dialog, reads a JSON or TOML grid config, and applies it.
    pub fn import_grid(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Grid config", &["json", "toml"])
            .pick_file()
        else {
            return;
        };

        let Ok(content) = std::fs::read_to_string(&path) else { return };

        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let data: Option<GridExport> = match ext {
            "json" => serde_json::from_str(&content).ok(),
            "toml" => toml::from_str(&content).ok(),
            _      => None,
        };

        if let Some(d) = data {
            self.grid = GridParams {
                offset_left: d.offset_left as f32,
                offset_top:  d.offset_top  as f32,
                cell_w:      d.cell_w      as f32,
                cell_h:      d.cell_h      as f32,
                gap_x:       d.gap_x       as f32,
                gap_y:       d.gap_y       as f32,
                cols:        d.cols,
                rows:        d.rows,
            };
        }
    }

    /// Serializes the current grid parameters and writes them to a user-chosen file.
    pub fn export_grid(&self) {
        let data = GridExport::from(self.grid);

        let (content, ext) = match self.export_format {
            ExportFormat::Json => (serde_json::to_string_pretty(&data).unwrap_or_default(), "json"),
            ExportFormat::Toml => (toml::to_string(&data).unwrap_or_default(),              "toml"),
        };

        let Some(path) = rfd::FileDialog::new()
            .add_filter(&ext.to_uppercase(), &[ext])
            .set_file_name(format!("grid.{ext}"))
            .save_file()
        else {
            return;
        };

        let _ = std::fs::write(path, content);
    }

    /// Extracts every cell defined by the grid and saves them packed into a single PNG.
    /// The output image is (cell_w × cols) by (cell_h × rows), gap-free.
    pub fn export_cells(&self) {
        let (Some(src), Some(_)) = (&self.image_data, self.image_size) else { return };
        let g = &self.grid;
        if g.cell_w <= 0.0 || g.cell_h <= 0.0 {
            return;
        }

        let cell_w = g.cell_w as u32;
        let cell_h = g.cell_h as u32;
        let mut output = image::RgbaImage::new(cell_w * g.cols, cell_h * g.rows);

        for row in 0..g.rows {
            for col in 0..g.cols {
                let src_x = (g.offset_left + col as f32 * (g.cell_w + g.gap_x)) as u32;
                let src_y = (g.offset_top  + row as f32 * (g.cell_h + g.gap_y)) as u32;
                let dst_x = col * cell_w;
                let dst_y = row * cell_h;

                for py in 0..cell_h {
                    for px in 0..cell_w {
                        let sx = src_x + px;
                        let sy = src_y + py;
                        if sx < src.width() && sy < src.height() {
                            output.put_pixel(dst_x + px, dst_y + py, *src.get_pixel(sx, sy));
                        }
                    }
                }
            }
        }

        let Some(path) = rfd::FileDialog::new()
            .add_filter("PNG", &["png"])
            .set_file_name("cells.png")
            .save_file()
        else {
            return;
        };

        let _ = output.save(path);
    }

    /// Returns the screen-space rect where the image should be rendered,
    /// centered inside `available` while preserving the image's aspect ratio.
    pub fn image_rect(available: Rect, img_size: Vec2) -> Rect {
        let scale = (available.width()  / img_size.x)
            .min(available.height() / img_size.y)
            .min(1.0);
        Rect::from_center_size(available.center(), img_size * scale)
    }
}

// ─── UI helpers ──────────────────────────────────────────────────────────────

fn section_heading(ui: &mut egui::Ui, label: &str) {
    ui.add_space(8.0);
    ui.label(egui::RichText::new(label).strong());
    ui.separator();
}

fn spinner_f32(ui: &mut egui::Ui, value: &mut f32, min: f32) {
    ui.horizontal(|ui| {
        if ui.small_button("−").clicked() { *value = (*value - 1.0).max(min); }
        ui.add(egui::DragValue::new(value).range(min..=f32::MAX).max_decimals(0).speed(1.0));
        if ui.small_button("+").clicked() { *value += 1.0; }
    });
}

fn spinner_u32(ui: &mut egui::Ui, value: &mut u32, min: u32) {
    ui.horizontal(|ui| {
        if ui.small_button("−").clicked() { *value = value.saturating_sub(1).max(min); }
        ui.add(egui::DragValue::new(value).range(min..=u32::MAX));
        if ui.small_button("+").clicked() { *value = value.saturating_add(1); }
    });
}

// ─── eframe::App impl ────────────────────────────────────────────────────────

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // --- Left control panel ---
        egui::SidePanel::left("controls")
            .resizable(true)
            .default_width(180.0)
            .min_width(150.0)
            .show(ctx, |ui| {
                ui.add_space(6.0);
                if ui.button("Open image…").clicked() {
                    self.load_image(ctx);
                }

                section_heading(ui, "Position");
                egui::Grid::new("grid_position").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                    ui.label("Left");  spinner_f32(ui, &mut self.grid.offset_left, 0.0); ui.end_row();
                    ui.label("Top");   spinner_f32(ui, &mut self.grid.offset_top,  0.0); ui.end_row();
                });

                section_heading(ui, "Cell size");
                egui::Grid::new("grid_cell").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                    ui.label("Width");  spinner_f32(ui, &mut self.grid.cell_w, 10.0); ui.end_row();
                    ui.label("Height"); spinner_f32(ui, &mut self.grid.cell_h, 10.0); ui.end_row();
                });

                section_heading(ui, "Frames");
                egui::Grid::new("grid_frames").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                    ui.label("Columns"); spinner_u32(ui, &mut self.grid.cols, 1); ui.end_row();
                    ui.label("Rows");    spinner_u32(ui, &mut self.grid.rows, 1); ui.end_row();
                });

                section_heading(ui, "Gap");
                egui::Grid::new("grid_gap").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                    ui.label("Horizontal"); spinner_f32(ui, &mut self.grid.gap_x, 0.0); ui.end_row();
                    ui.label("Vertical");   spinner_f32(ui, &mut self.grid.gap_y, 0.0); ui.end_row();
                });

                section_heading(ui, "Display");
                if ui.button(format!("Grid color: {}", self.grid_color.label())).clicked() {
                    self.grid_color = self.grid_color.next();
                }

                section_heading(ui, "Config");
                ui.horizontal(|ui| {
                    if ui.button("Import…").clicked() { self.import_grid(); }
                    if ui.button("Export…").clicked() { self.show_export_window = true; }
                });

                section_heading(ui, "Cells");
                if ui.button("Export cells…").clicked() {
                    self.export_cells();
                }
            });

        // --- Export window ---
        // Copy mutable fields out first to avoid borrowing self inside the closure.
        let mut show = self.show_export_window;
        let mut fmt  = self.export_format;
        let mut export_now = false;

        egui::Window::new("Export")
            .open(&mut show)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.label("Format:");
                ui.radio_value(&mut fmt, ExportFormat::Json, "JSON");
                ui.radio_value(&mut fmt, ExportFormat::Toml, "TOML");
                ui.add_space(8.0);
                if ui.button("Save…").clicked() { export_now = true; }
            });

        self.show_export_window = show;
        self.export_format      = fmt;
        if export_now {
            self.export_grid();
            self.show_export_window = false;
        }

        // --- Image canvas ---
        // Copy grid params and color before borrowing self.texture in the match below.
        let grid       = self.grid;
        let grid_color = self.grid_color.to_color32();
        egui::CentralPanel::default().show(ctx, |ui| {
            match (&self.texture, self.image_size) {
                (Some(tex), Some(size)) => {
                    // Calculate the exact screen rect for the image so the grid
                    // origin tracks the image correctly on every resize.
                    let img_rect = App::image_rect(ui.available_rect_before_wrap(), size);
                    ui.put(img_rect, egui::Image::new((tex.id(), img_rect.size())));
                    grid.draw(ui.painter(), img_rect, size, grid_color);
                }
                _ => {
                    ui.centered_and_justified(|ui| {
                        ui.label("Click \"Open image…\" to load an image.");
                    });
                }
            }
        });
    }
}
