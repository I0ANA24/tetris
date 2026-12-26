use macroquad::prelude::*;

const WINDOW_WIDTH: i32 = 600;
const WINDOW_HEIGHT: i32 = 700;

const BOARD_WIDTH: usize = 10;
const BOARD_HEIGHT: usize = 20;

const CELL_SIZE: f32 = 30.0;
const BOARD_X: f32 = 40.0;
const BOARD_Y: f32 = 50.0;

struct Board {
    cells: [[Option<Color>; BOARD_WIDTH]; BOARD_HEIGHT],
}

impl Board {
    fn new() -> Self {
        Board {
            cells: [[None; BOARD_WIDTH]; BOARD_HEIGHT],
        }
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
    loop {
        clear_background(DARKGRAY);
        next_frame().await;
    }
}
