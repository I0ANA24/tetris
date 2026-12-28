use macroquad::prelude::*;

use crate::bag::PieceBag;
use crate::board::Board;
use crate::gravity::GravityTimer;
use crate::panel::{draw_next_panel, draw_score_panel};
use crate::piece::Piece;
use crate::score::Score;
use crate::tetromino::TetrominoKind;

const SOFT_DROP_MULTIPLIER: f32 = 10.0;

pub struct Game {
    board: Board,
    bag: PieceBag,
    piece: Piece,
    next_kind: TetrominoKind,
    timer: GravityTimer,
    score: Score,
}

impl Game {
    pub fn new() -> Self {
        let mut bag = PieceBag::new();
        let piece = Piece::new(bag.take_next());
        let next_kind = bag.take_next();

        Game {
            board: Board::new(),
            bag,
            piece,
            next_kind,
            timer: GravityTimer::new(),
            score: Score::new(),
        }
    }

    pub fn update(&mut self) {
        self.handle_movement_input();
        self.apply_gravity(get_frame_time() * fall_speed_multiplier());
    }

    pub fn draw(&self) {
        self.board.draw();
        self.piece.draw();
        draw_next_panel(self.next_kind);
        draw_score_panel(&self.score);
    }

    fn handle_movement_input(&mut self) {
        if is_key_pressed(KeyCode::A) || is_key_pressed(KeyCode::Left) {
            self.piece.try_move(Piece::move_left, &self.board);
        }

        if is_key_pressed(KeyCode::D) || is_key_pressed(KeyCode::Right) {
            self.piece.try_move(Piece::move_right, &self.board);
        }

        if is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Up) {
            self.piece.try_move(Piece::rotate_clockwise, &self.board);
        }
    }

    fn apply_gravity(&mut self, fall_seconds: f32) {
        if self.timer.tick(fall_seconds) && !self.piece.try_move(Piece::move_down, &self.board) {
            self.lock_and_spawn_next();
        }
    }

    fn lock_and_spawn_next(&mut self) {
        self.board.lock_piece(&self.piece);

        let cleared_rows = self.board.clear_full_rows();
        self.score.add_cleared_rows(cleared_rows);

        self.piece = Piece::new(self.next_kind);
        self.next_kind = self.bag.take_next();
    }
}

fn fall_speed_multiplier() -> f32 {
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        SOFT_DROP_MULTIPLIER
    } else {
        1.0
    }
}
