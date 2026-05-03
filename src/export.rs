use serde::{Deserialize, Serialize};
use crate::grid::GridParams;

/// Serializable/deserializable mirror of `GridParams` with integer pixel values.
#[derive(Serialize, Deserialize)]
pub struct GridExport {
    pub offset_left: u32,
    pub offset_top:  u32,
    pub cell_w:      u32,
    pub cell_h:      u32,
    pub gap_x:       u32,
    pub gap_y:       u32,
    pub cols:        u32,
    pub rows:        u32,
}

impl From<GridParams> for GridExport {
    fn from(g: GridParams) -> Self {
        Self {
            offset_left: g.offset_left as u32,
            offset_top:  g.offset_top  as u32,
            cell_w:      g.cell_w      as u32,
            cell_h:      g.cell_h      as u32,
            gap_x:       g.gap_x       as u32,
            gap_y:       g.gap_y       as u32,
            cols:        g.cols,
            rows:        g.rows,
        }
    }
}

#[derive(Default, PartialEq, Clone, Copy)]
pub enum ExportFormat {
    #[default]
    Json,
    Toml,
}
