use macroquad::prelude::*;

use crate::bag::PieceBag;
use crate::board::Board;
use crate::gravity::GravityTimer;
use crate::overlay::draw_overlay;
use crate::panel::{draw_next_panel, draw_score_panel};
use crate::piece::Piece;
use crate::score::Score;
use crate::tetromino::TetrominoKind;

const SOFT_DROP_MULTIPLIER: f32 = 10.0;

#[derive(Debug, PartialEq)]
enum GameState {
    Playing,
    Paused,
    GameOver,
}

pub struct Game {
    board: Board,
    bag: PieceBag,
    piece: Piece,
    next_kind: TetrominoKind,
    timer: GravityTimer,
    score: Score,
    state: GameState,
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
            state: GameState::Playing,
        }
    }

    pub fn update(&mut self) {
        if is_key_pressed(KeyCode::P) {
            self.toggle_pause();
        }

        if self.state == GameState::GameOver && is_key_pressed(KeyCode::R) {
            *self = Game::new();
        }

        self.update_piece();
    }

    fn update_piece(&mut self) {
        match self.state {
            GameState::Playing => {
                self.handle_movement_input();
                self.apply_gravity(get_frame_time() * fall_speed_multiplier());
            }
            GameState::Paused => {}
            GameState::GameOver => {}
        }
    }

    fn toggle_pause(&mut self) {
        self.state = match self.state {
            GameState::Playing => GameState::Paused,
            GameState::Paused => GameState::Playing,
            GameState::GameOver => GameState::GameOver,
        };
    }

    pub fn draw(&self) {
        self.board.draw();
        self.piece.draw();
        draw_next_panel(self.next_kind);
        draw_score_panel(&self.score);

        match self.state {
            GameState::Playing => {}
            GameState::Paused => draw_overlay("PAUSED"),
            GameState::GameOver => draw_overlay("GAME OVER"),
        }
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

        if !self.board.is_valid_position(&self.piece) {
            self.state = GameState::GameOver;
        }
    }
}

fn fall_speed_multiplier() -> f32 {
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        SOFT_DROP_MULTIPLIER
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn piece_does_not_move_unless_playing() {
        for state in [GameState::Paused, GameState::GameOver] {
            let mut game = Game::new();
            game.state = state;
            let cells_before = game.piece.cells();

            game.update_piece();

            assert_eq!(game.piece.cells(), cells_before);
        }
    }

    #[test]
    fn toggle_pause_switches_between_playing_and_paused() {
        let mut game = Game::new();

        game.toggle_pause();
        assert_eq!(game.state, GameState::Paused);

        game.toggle_pause();
        assert_eq!(game.state, GameState::Playing);
    }

    #[test]
    fn toggle_pause_does_nothing_when_the_game_is_over() {
        let mut game = Game::new();
        game.state = GameState::GameOver;

        game.toggle_pause();

        assert_eq!(game.state, GameState::GameOver);
    }

    #[test]
    fn game_is_over_when_the_new_piece_does_not_fit() {
        let mut game = Game::new();

        game.lock_and_spawn_next(); // locks the first piece where it spawned

        assert_eq!(game.state, GameState::GameOver);
    }

    #[test]
    fn game_continues_when_the_new_piece_fits() {
        let mut game = Game::new();
        while game.piece.try_move(Piece::move_down, &game.board) {}

        game.lock_and_spawn_next();

        assert_eq!(game.state, GameState::Playing);
    }
}
