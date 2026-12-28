use crate::piece::Piece;
use macroquad::prelude::*;

pub const BOARD_WIDTH: usize = 10;
pub const BOARD_HEIGHT: usize = 20;

pub const CELL_SIZE: f32 = 30.0;
pub const BOARD_X: f32 = 50.0;
pub const BOARD_Y: f32 = 60.0;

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

    pub fn is_valid_position(&self, piece: &Piece) -> bool {
        let piece_cells = piece.cells();

        for (col, row) in piece_cells {
            if !self.is_cell_free(col, row) {
                return false;
            }
        }

        true
    }

    pub fn is_row_full(&self, row: usize) -> bool {
        self.cells[row].iter().all(|cell| cell.is_some())
    }

    pub fn clear_full_rows(&mut self) -> usize {
        let mut cleared_rows = 0;

        for row in 0..BOARD_HEIGHT {
            if self.is_row_full(row) {
                let mut current_row = row;

                while current_row > 0 {
                    self.cells[current_row] = self.cells[current_row - 1];
                    current_row -= 1;
                }

                self.cells[0] = [None; BOARD_WIDTH];
                cleared_rows += 1;
            }
        }

        cleared_rows
    }

    pub fn lock_piece(&mut self, piece: &Piece) {
        for (col, row) in piece.cells() {
            self.cells[row as usize][col as usize] = Some(piece.color());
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
    draw_cell_at(x, y, color);
}

pub fn draw_cell_at(x: f32, y: f32, color: Color) {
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
    use crate::tetromino::TetrominoKind;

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

    #[test]
    fn new_piece_is_in_a_valid_position() {
        let board = Board::new();
        let piece = Piece::new(TetrominoKind::O);
        assert!(board.is_valid_position(&piece));
    }

    #[test]
    fn piece_below_the_floor_is_not_valid() {
        let board = Board::new();
        let mut piece = Piece::new(TetrominoKind::O);

        for _ in 0..BOARD_HEIGHT - 2 {
            piece.move_down();
        }
        assert!(board.is_valid_position(&piece));

        piece.move_down();
        assert!(!board.is_valid_position(&piece));
    }

    #[test]
    fn piece_over_an_occupied_cell_is_not_valid() {
        let mut board = Board::new();
        let piece = Piece::new(TetrominoKind::O);
        board.cells[1][4] = Some(RED);
        assert!(!board.is_valid_position(&piece));
    }

    #[test]
    fn locked_piece_colors_its_cells() {
        let mut board = Board::new();
        let piece = Piece::new(TetrominoKind::O);
        board.lock_piece(&piece);

        for (col, row) in [(3, 0), (4, 0), (3, 1), (4, 1)] {
            assert_eq!(board.cells[row][col], Some(piece.color()));
        }
    }

    #[test]
    fn locking_a_piece_leaves_other_cells_free() {
        let mut board = Board::new();
        board.lock_piece(&Piece::new(TetrominoKind::O));
        assert!(board.is_cell_free(2, 0));
        assert!(board.is_cell_free(3, 2));
    }

    #[test]
    fn row_with_a_gap_is_not_cleared() {
        let mut board = Board::new();
        board.cells[19] = [Some(RED); BOARD_WIDTH];
        board.cells[19][4] = None;

        assert_eq!(board.clear_full_rows(), 0);
        assert_eq!(board.cells[19][0], Some(RED));
    }

    #[test]
    fn clearing_rows_shifts_the_rows_above_down() {
        let mut board = Board::new();
        board.cells[16][5] = Some(GREEN);
        board.cells[17] = [Some(RED); BOARD_WIDTH];
        board.cells[18][3] = Some(BLUE);
        board.cells[19] = [Some(RED); BOARD_WIDTH];

        assert_eq!(board.clear_full_rows(), 2);

        let mut expected = Board::new();
        expected.cells[18][5] = Some(GREEN);
        expected.cells[19][3] = Some(BLUE);
        assert_eq!(board.cells, expected.cells);
    }
}
