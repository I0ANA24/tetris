mod board;
mod tetromino;

use board::{BOARD_WIDTH, Board, draw_board_outline, draw_cell};
use macroquad::prelude::*;
use tetromino::TetrominoKind;

const WINDOW_WIDTH: i32 = 700;
const WINDOW_HEIGHT: i32 = 900;

struct Piece {
    kind: TetrominoKind,
    col: i32,
    row: i32,
}

impl Piece {
    fn new(kind: TetrominoKind) -> Self {
        Piece {
            kind,
            col: (BOARD_WIDTH as i32 - 4) / 2,
            row: 0,
        }
    }

    fn cells(&self) -> [(i32, i32); 4] {
        self.kind.cells().map(|(c, r)| (self.col + c, self.row + r))
    }

    fn draw(&self) {
        for (col, row) in self.cells() {
            draw_cell(col, row, self.kind.color());
        }
        draw_board_outline();
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Tetris".to_owned(),
        window_width: WINDOW_WIDTH,
        window_height: WINDOW_HEIGHT,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let board = Board::new();
    let piece = Piece::new(TetrominoKind::T);

    loop {
        clear_background(DARKGRAY);
        board.draw();
        piece.draw();
        next_frame().await;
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
