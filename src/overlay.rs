use macroquad::prelude::*;

use crate::board::{BOARD_HEIGHT, BOARD_WIDTH, BOARD_X, BOARD_Y, CELL_SIZE};

const OVERLAY_COLOR: Color = Color::new(0.0, 0.0, 0.0, 0.7);
const MESSAGE_FONT_SIZE: u16 = 48;

pub fn draw_overlay(message: &str) {
    let board_width = BOARD_WIDTH as f32 * CELL_SIZE;
    let board_height = BOARD_HEIGHT as f32 * CELL_SIZE;
    draw_rectangle(BOARD_X, BOARD_Y, board_width, board_height, OVERLAY_COLOR);

    let text_size = measure_text(message, None, MESSAGE_FONT_SIZE, 1.0);
    let text_x = BOARD_X + (board_width - text_size.width) / 2.0;
    let text_y = BOARD_Y + (board_height - text_size.height) / 2.0 + text_size.offset_y;
    draw_text(message, text_x, text_y, MESSAGE_FONT_SIZE as f32, WHITE);
}
