mod bag;
mod board;
mod gravity;
mod panel;
mod piece;
mod score;
mod tetromino;

use bag::PieceBag;
use board::Board;
use gravity::GravityTimer;
use macroquad::prelude::*;
use panel::draw_next_panel;
use piece::Piece;
use score::Score;

const WINDOW_WIDTH: i32 = 800;
const WINDOW_HEIGHT: i32 = 900;
const SOFT_DROP_MULTIPLIER: f32 = 10.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "Tetris".to_owned(),
        window_width: WINDOW_WIDTH,
        window_height: WINDOW_HEIGHT,
        window_resizable: false,
        ..Default::default()
    }
}

fn handle_input(piece: &mut Piece, board: &Board) {
    if is_key_pressed(KeyCode::A) || is_key_pressed(KeyCode::Left) {
        piece.try_move(Piece::move_left, board);
    }

    if is_key_pressed(KeyCode::D) || is_key_pressed(KeyCode::Right) {
        piece.try_move(Piece::move_right, board);
    }

    if is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Up) {
        piece.try_move(Piece::rotate_clockwise, board);
    }
}

fn fall_speed_multiplier() -> f32 {
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        SOFT_DROP_MULTIPLIER
    } else {
        1.0
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    rand::srand(macroquad::miniquad::date::now() as u64);

    let mut board = Board::new();
    let mut bag = PieceBag::new();
    let mut piece = Piece::new(bag.take_next());
    let mut next_kind = bag.take_next();
    let mut timer = GravityTimer::new();
    let mut score = Score::new();

    loop {
        handle_input(&mut piece, &board);

        let fall_seconds = get_frame_time() * fall_speed_multiplier();
        if timer.tick(fall_seconds) && !piece.try_move(Piece::move_down, &board) {
            board.lock_piece(&piece);

            let cleared_rows = board.clear_full_rows();
            score.add_cleared_rows(cleared_rows);
            if cleared_rows > 0 {
                println!(
                    "Score: {}, lines: {}",
                    score.points(),
                    score.total_cleared_rows()
                );
            }

            piece = Piece::new(next_kind);
            next_kind = bag.take_next();
        }

        clear_background(DARKGRAY);
        board.draw();
        piece.draw();
        draw_next_panel(next_kind);
        next_frame().await;
    }
}
