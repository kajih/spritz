use eframe::egui;
use egui::{Painter, Rect, Vec2};

// ─── Grid color ──────────────────────────────────────────────────────────────

#[derive(Default, Clone, Copy, PartialEq)]
pub enum GridColor {
    #[default]
    Red,
    Green,
    Blue,
}

impl GridColor {
    pub fn next(self) -> Self {
        match self {
            Self::Red   => Self::Green,
            Self::Green => Self::Blue,
            Self::Blue  => Self::Red,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Red   => "Red",
            Self::Green => "Green",
            Self::Blue  => "Blue",
        }
    }

    pub fn to_color32(self) -> egui::Color32 {
        match self {
            Self::Red   => egui::Color32::from_rgba_unmultiplied(255,   0,   0, 220),
            Self::Green => egui::Color32::from_rgba_unmultiplied(  0, 255,   0, 220),
            Self::Blue  => egui::Color32::from_rgba_unmultiplied(  0,   0, 255, 220),
        }
    }
}

// ─── Grid parameters ─────────────────────────────────────────────────────────

/// Sprite-sheet grid definition. All values are in image pixels.
#[derive(Clone, Copy)]
pub struct GridParams {
    /// Pixels from the left edge of the image to the first column.
    pub offset_left: f32,
    /// Pixels from the top edge of the image to the first row.
    pub offset_top: f32,
    /// Width of each sprite cell.
    pub cell_w: f32,
    /// Height of each sprite cell.
    pub cell_h: f32,
    /// Horizontal gap between cells (e.g. padding between sprites).
    pub gap_x: f32,
    /// Vertical gap between cells.
    pub gap_y: f32,
    /// Number of columns to draw/export.
    pub cols: u32,
    /// Number of rows to draw/export.
    pub rows: u32,
}

impl Default for GridParams {
    fn default() -> Self {
        Self {
            offset_left: 0.0,
            offset_top:  0.0,
            cell_w:      0.0,
            cell_h:      0.0,
            gap_x:       0.0,
            gap_y:       0.0,
            cols:        1,
            rows:        1,
        }
    }
}

impl GridParams {
    /// Draws the sprite-cell grid onto `painter`, clipped to `img_rect`.
    /// `img_rect` is the screen-space rect where the image was rendered;
    /// `img_size` is the original image size in pixels.
    pub fn draw(&self, painter: &Painter, img_rect: Rect, img_size: Vec2, color: egui::Color32) {
        if self.cell_w <= 0.0 || self.cell_h <= 0.0 {
            return;
        }

        let scale_x = img_rect.width()  / img_size.x;
        let scale_y = img_rect.height() / img_size.y;
        let stride_x = self.cell_w + self.gap_x;
        let stride_y = self.cell_h + self.gap_y;

        let stroke = egui::Stroke::new(1.0, color);
        // Clip to the image boundary so the grid never bleeds outside it.
        let painter = painter.with_clip_rect(img_rect);

        let mut row = 0;
        let mut py = self.offset_top;
        while py < img_size.y && row < self.rows {
            let mut col = 0;
            let mut px = self.offset_left;
            while px < img_size.x && col < self.cols {
                let cell_rect = Rect::from_min_size(
                    egui::pos2(img_rect.left() + px * scale_x, img_rect.top() + py * scale_y),
                    egui::vec2(self.cell_w * scale_x, self.cell_h * scale_y),
                );
                painter.rect_stroke(cell_rect, 0.0, stroke, egui::StrokeKind::Middle);
                col += 1;
                px += stride_x;
            }
            row += 1;
            py += stride_y;
        }
    }
}
