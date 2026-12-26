use crate::board::{BOARD_WIDTH, draw_board_outline, draw_cell};
use crate::tetromino::TetrominoKind;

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

    fn cells(&self) -> [(i32, i32); 4] {
        self.kind.cells().map(|(c, r)| (self.col + c, self.row + r))
    }

    pub fn draw(&self) {
        for (col, row) in self.cells() {
            draw_cell(col, row, self.kind.color());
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
}
