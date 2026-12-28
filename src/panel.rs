use macroquad::prelude::*;

use crate::board::{BOARD_WIDTH, BOARD_X, BOARD_Y, CELL_SIZE, draw_cell_at};
use crate::tetromino::TetrominoKind;

const GAP_FROM_BOARD: f32 = 50.0;
const PANEL_X: f32 = BOARD_X + BOARD_WIDTH as f32 * CELL_SIZE + GAP_FROM_BOARD;
const PANEL_Y: f32 = BOARD_Y;
const PANEL_WIDTH: f32 = 6.0 * CELL_SIZE;
const PANEL_HEIGHT: f32 = 6.0 * CELL_SIZE;

const PADDING: f32 = 15.0;
const TITLE_HEIGHT: f32 = 45.0;
const TITLE_FONT_SIZE: f32 = 32.0;

pub fn draw_next_panel(next_kind: TetrominoKind) {
    draw_rectangle(PANEL_X, PANEL_Y, PANEL_WIDTH, PANEL_HEIGHT, BLACK);
    draw_rectangle_lines(PANEL_X, PANEL_Y, PANEL_WIDTH, PANEL_HEIGHT, 2.0, WHITE);
    draw_text(
        "NEXT",
        PANEL_X + PADDING,
        PANEL_Y + 30.0,
        TITLE_FONT_SIZE,
        WHITE,
    );

    let piece_x = PANEL_X + PADDING;
    let piece_y = PANEL_Y + TITLE_HEIGHT;

    for (col, row) in next_kind.cells() {
        let x = piece_x + col as f32 * CELL_SIZE;
        let y = piece_y + row as f32 * CELL_SIZE;
        draw_cell_at(x, y, next_kind.color());
    }
}
