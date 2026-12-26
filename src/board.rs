use macroquad::prelude::*;

pub const BOARD_WIDTH: usize = 10;
const BOARD_HEIGHT: usize = 20;

const CELL_SIZE: f32 = 30.0;
const BOARD_X: f32 = 50.0;
const BOARD_Y: f32 = 60.0;

pub struct Board {
    cells: [[Option<Color>; BOARD_WIDTH]; BOARD_HEIGHT],
}

impl Board {
    pub fn new() -> Self {
        Board {
            cells: [[None; BOARD_WIDTH]; BOARD_HEIGHT],
        }
    }

    pub fn draw(&self) {
        for (row, line) in self.cells.iter().enumerate() {
            for (col, cell) in line.iter().enumerate() {
                draw_cell(col as i32, row as i32, cell.unwrap_or(BLACK));
            }
        }

        draw_board_outline();
    }
}

pub fn draw_cell(col: i32, row: i32, color: Color) {
    let x = BOARD_X + col as f32 * CELL_SIZE;
    let y = BOARD_Y + row as f32 * CELL_SIZE;
    draw_rectangle(x, y, CELL_SIZE, CELL_SIZE, color);
    draw_rectangle_lines(x, y, CELL_SIZE, CELL_SIZE, 1.0, DARKGRAY);
}

pub fn draw_board_outline() {
    let width = BOARD_WIDTH as f32 * CELL_SIZE;
    let height = BOARD_HEIGHT as f32 * CELL_SIZE;
    draw_rectangle_lines(BOARD_X, BOARD_Y, width, height, 2.0, WHITE);
}
