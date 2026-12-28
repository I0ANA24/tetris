mod bag;
mod board;
mod game;
mod gravity;
mod overlay;
mod panel;
mod piece;
mod score;
mod tetromino;

use game::Game;
use macroquad::prelude::*;

const WINDOW_WIDTH: i32 = 800;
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
    rand::srand(macroquad::miniquad::date::now() as u64);

    let mut game = Game::new();

    loop {
        game.update();

        clear_background(DARKGRAY);
        game.draw();
        next_frame().await;
    }
}
