use macroquad::color::Color;

use crate::board::{BOARD_WIDTH, Board, draw_board_outline, draw_cell};
use crate::tetromino::TetrominoKind;

#[derive(Clone, Copy)]
pub struct Piece {
    kind: TetrominoKind,
    col: i32,
    row: i32,
    rotation: u8,
}

impl Piece {
    pub fn new(kind: TetrominoKind) -> Self {
        Piece {
            kind,
            col: (BOARD_WIDTH as i32 - 4) / 2,
            row: 0,
            rotation: 0,
        }
    }

    pub fn color(&self) -> Color {
        self.kind.color()
    }

    pub fn cells(&self) -> [(i32, i32); 4] {
        let box_size = self.kind.box_size();
        let mut rotated_cells = self.kind.cells();

        for _ in 0..self.rotation {
            rotated_cells = rotated_cells.map(|(col, row)| (box_size - 1 - row, col));
        }

        rotated_cells.map(|(col, row)| (self.col + col, self.row + row))
    }

    pub fn rotate_clockwise(&mut self) {
        self.rotation = (self.rotation + 1) % 4;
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

    pub fn try_move(&mut self, movement: fn(&mut Piece), board: &Board) -> bool {
        let mut moved_piece = *self;
        movement(&mut moved_piece);

        if board.is_valid_position(&moved_piece) {
            *self = moved_piece;
            true
        } else {
            false
        }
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

    #[test]
    fn try_move_is_rejected_at_the_left_wall() {
        let board = Board::new();
        let mut piece = Piece::new(TetrominoKind::O);

        for _ in 0..3 {
            assert!(piece.try_move(Piece::move_left, &board));
        }

        let cells_at_wall = piece.cells();
        assert!(!piece.try_move(Piece::move_left, &board));
        assert_eq!(piece.cells(), cells_at_wall);
    }

    #[test]
    fn t_rotates_clockwise_through_all_orientations() {
        let mut piece = Piece::new(TetrominoKind::T);
        let orientations = [
            [(4, 0), (4, 1), (4, 2), (5, 1)], // points right
            [(3, 1), (4, 1), (4, 2), (5, 1)], // points down
            [(3, 1), (4, 0), (4, 1), (4, 2)], // points left
            [(3, 1), (4, 0), (4, 1), (5, 1)], // points up again
        ];

        for expected_cells in orientations {
            piece.rotate_clockwise();
            let mut cells = piece.cells();
            cells.sort(); // the order of the cells doesn't matter
            assert_eq!(cells, expected_cells);
        }
    }

    #[test]
    fn i_and_o_rotate_inside_their_own_box() {
        let expected = [
            (TetrominoKind::I, [(5, 0), (5, 1), (5, 2), (5, 3)]),
            (TetrominoKind::O, [(3, 0), (3, 1), (4, 0), (4, 1)]),
        ];

        for (kind, expected_cells) in expected {
            let mut piece = Piece::new(kind);
            piece.rotate_clockwise();
            let mut cells = piece.cells();
            cells.sort();
            assert_eq!(cells, expected_cells, "{:?}", kind);
        }
    }

    #[test]
    fn rotation_is_rejected_at_the_left_wall() {
        let board = Board::new();
        let mut piece = Piece::new(TetrominoKind::I);
        assert!(piece.try_move(Piece::rotate_clockwise, &board));
        while piece.try_move(Piece::move_left, &board) {}

        let cells_at_wall = piece.cells();
        assert!(!piece.try_move(Piece::rotate_clockwise, &board));
        assert_eq!(piece.cells(), cells_at_wall);
    }
}
