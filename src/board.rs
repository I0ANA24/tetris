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

    fn is_cell_free(&self, col: i32, row: i32) -> bool {
        if !(0..BOARD_WIDTH as i32).contains(&col) || !(0..BOARD_HEIGHT as i32).contains(&row) {
            return false;
        }

        self.cells[row as usize][col as usize].is_none()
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

#[cfg(test)]
mod tests {
    use super::*;

    const LAST_COL: i32 = BOARD_WIDTH as i32 - 1;
    const LAST_ROW: i32 = BOARD_HEIGHT as i32 - 1;

    #[test]
    fn cells_inside_an_empty_board_are_free() {
        let board = Board::new();
        assert!(board.is_cell_free(0, 0));
        assert!(board.is_cell_free(LAST_COL, LAST_ROW));
    }

    #[test]
    fn cells_outside_the_board_are_not_free() {
        let board = Board::new();
        assert!(!board.is_cell_free(-1, 0));
        assert!(!board.is_cell_free(LAST_COL + 1, 0));
        assert!(!board.is_cell_free(0, -1));
        assert!(!board.is_cell_free(0, LAST_ROW + 1));
    }

    #[test]
    fn occupied_cell_is_not_free() {
        let mut board = Board::new();
        board.cells[5][3] = Some(RED);
        assert!(!board.is_cell_free(3, 5));
    }
}
