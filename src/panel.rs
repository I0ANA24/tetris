use macroquad::prelude::*;

use crate::board::{BOARD_WIDTH, BOARD_X, BOARD_Y, CELL_SIZE, draw_cell_at};
use crate::score::Score;
use crate::tetromino::TetrominoKind;

const GAP_FROM_BOARD: f32 = 50.0;
const PANEL_X: f32 = BOARD_X + BOARD_WIDTH as f32 * CELL_SIZE + GAP_FROM_BOARD;
const NEXT_PANEL_Y: f32 = BOARD_Y;
const PANEL_WIDTH: f32 = 6.0 * CELL_SIZE;
const NEXT_PANEL_HEIGHT: f32 = 6.0 * CELL_SIZE;

const PADDING: f32 = 15.0;
const TITLE_HEIGHT: f32 = 45.0;
const TITLE_FONT_SIZE: f32 = 32.0;

const GAP_BETWEEN_PANELS: f32 = 20.0;
const SCORE_PANEL_Y: f32 = NEXT_PANEL_Y + NEXT_PANEL_HEIGHT + GAP_BETWEEN_PANELS;
const SCORE_PANEL_HEIGHT: f32 = 4.0 * CELL_SIZE;

const TEXT_FONT_SIZE: f32 = 24.0;
const TEXT_LINE_HEIGHT: f32 = 30.0;

pub fn draw_next_panel(next_kind: TetrominoKind) {
    draw_panel_frame("NEXT", NEXT_PANEL_Y, NEXT_PANEL_HEIGHT);

    let cells = next_kind.cells();
    let piece_x = PANEL_X + centered_start(cells.map(|(col, _)| col), PANEL_WIDTH);
    let piece_y = NEXT_PANEL_Y
        + TITLE_HEIGHT
        + centered_start(cells.map(|(_, row)| row), NEXT_PANEL_HEIGHT - TITLE_HEIGHT);

    for (col, row) in cells {
        let x = piece_x + col as f32 * CELL_SIZE;
        let y = piece_y + row as f32 * CELL_SIZE;
        draw_cell_at(x, y, next_kind.color());
    }
}

pub fn draw_score_panel(score: &Score) {
    draw_panel_frame("SCORE", SCORE_PANEL_Y, SCORE_PANEL_HEIGHT);

    let text_x = PANEL_X + PADDING;
    let points_y = SCORE_PANEL_Y + TITLE_HEIGHT + 20.0;
    let lines_y = points_y + TEXT_LINE_HEIGHT;

    let points_text = format!("Points: {}", score.points());
    let lines_text = format!("Lines: {}", score.total_cleared_rows());

    draw_text(&points_text, text_x, points_y, TEXT_FONT_SIZE, WHITE);
    draw_text(&lines_text, text_x, lines_y, TEXT_FONT_SIZE, WHITE);
}

fn draw_panel_frame(title: &str, y: f32, height: f32) {
    draw_rectangle(PANEL_X, y, PANEL_WIDTH, height, BLACK);
    draw_rectangle_lines(PANEL_X, y, PANEL_WIDTH, height, 2.0, WHITE);
    draw_text(title, PANEL_X + PADDING, y + 30.0, TITLE_FONT_SIZE, WHITE);
}

fn centered_start(cell_indices: [i32; 4], area_size: f32) -> f32 {
    let first = cell_indices.into_iter().min().unwrap_or(0);
    let last = cell_indices.into_iter().max().unwrap_or(0);
    let piece_size = (last - first + 1) as f32 * CELL_SIZE;

    (area_size - piece_size) / 2.0 - first as f32 * CELL_SIZE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_of_different_widths_are_centered() {
        assert_eq!(centered_start([0, 1, 0, 1], 180.0), 60.0); // O columns
        assert_eq!(centered_start([0, 1, 2, 3], 180.0), 30.0); // I columns
    }

    #[test]
    fn empty_space_before_the_piece_is_ignored() {
        assert_eq!(centered_start([1, 1, 1, 1], 90.0), 0.0); // I rows
    }
}
