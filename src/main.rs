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

    fn draw(&self) {
        let width = BOARD_WIDTH as f32 * CELL_SIZE;
        let height = BOARD_HEIGHT as f32 * CELL_SIZE;

        draw_rectangle(BOARD_X, BOARD_Y, width, height, BLACK);

        for (row, line) in self.cells.iter().enumerate() {
            for (col, cell) in line.iter().enumerate() {
                let x = BOARD_X + col as f32 * CELL_SIZE;
                let y = BOARD_Y + row as f32 * CELL_SIZE;

                if let Some(color) = cell {
                    draw_rectangle(x, y, CELL_SIZE, CELL_SIZE, *color);
                }

                draw_rectangle_lines(x, y, CELL_SIZE, CELL_SIZE, 1.0, DARKGRAY);
            }
        }

        draw_rectangle_lines(BOARD_X, BOARD_Y, width, height, 2.0, WHITE);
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
