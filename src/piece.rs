use macroquad::color::Color;

use crate::board::{BOARD_WIDTH, draw_board_outline, draw_cell};
use crate::tetromino::TetrominoKind;

#[derive(Clone, Copy)]
pub struct Piece {
    kind: TetrominoKind,
    col: i32,
    row: i32,
}

impl Piece {
    pub fn new(kind: TetrominoKind) -> Self {
        Piece {
            kind,
            col: (BOARD_WIDTH as i32 - 4) / 2,
            row: 0,
        }
    }

    pub fn color(&self) -> Color {
        self.kind.color()
    }

    pub fn cells(&self) -> [(i32, i32); 4] {
        self.kind.cells().map(|(c, r)| (self.col + c, self.row + r))
    }

    pub fn move_down(&mut self) {
        self.row += 1;
    }

    pub fn move_left(&mut self) {
        self.col -= 1;
    }

    pub fn move_right(&mut self) {
        self.col += 1;
    }

    pub fn draw(&self) {
        for (col, row) in self.cells() {
            draw_cell(col, row, self.color());
        }
        draw_board_outline();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_piece_spawns_at_top_center() {
        let piece = Piece::new(TetrominoKind::O);
        assert_eq!(piece.cells(), [(3, 0), (4, 0), (3, 1), (4, 1)]);
    }

    #[test]
    fn move_down_shifts_every_cell_one_row() {
        let mut piece = Piece::new(TetrominoKind::O);
        piece.move_down();
        assert_eq!(piece.cells(), [(3, 1), (4, 1), (3, 2), (4, 2)]);
    }

    #[test]
    fn move_left_shifts_every_cell_one_column() {
        let mut piece = Piece::new(TetrominoKind::O);
        piece.move_left();
        assert_eq!(piece.cells(), [(2, 0), (3, 0), (2, 1), (3, 1)]);
    }

    #[test]
    fn move_right_shifts_every_cell_one_column() {
        let mut piece = Piece::new(TetrominoKind::O);
        piece.move_right();
        assert_eq!(piece.cells(), [(4, 0), (5, 0), (4, 1), (5, 1)]);
    }
}
