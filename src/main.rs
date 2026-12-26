mod board;
mod gravity;
mod piece;
mod tetromino;

use board::Board;
use gravity::GravityTimer;
use macroquad::prelude::*;
use piece::Piece;
use tetromino::TetrominoKind;

const WINDOW_WIDTH: i32 = 700;
const WINDOW_HEIGHT: i32 = 900;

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
    let mut board = Board::new();
    let mut piece = Piece::new(TetrominoKind::T);
    let mut timer = GravityTimer::new();

    loop {
        if timer.tick(get_frame_time()) {
            let mut moved_piece = piece;
            moved_piece.move_down();

            if board.is_valid_position(&moved_piece) {
                piece = moved_piece;
            } else {
                board.lock_piece(&piece);
                piece = Piece::new(TetrominoKind::S);
            }
        }

        clear_background(DARKGRAY);
        board.draw();
        piece.draw();
        next_frame().await;
    }
}
