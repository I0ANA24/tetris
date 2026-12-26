mod tetromino;

use macroquad::prelude::*;
use tetromino::TetrominoKind;

const WINDOW_WIDTH: i32 = 700;
const WINDOW_HEIGHT: i32 = 900;

const BOARD_WIDTH: usize = 10;
const BOARD_HEIGHT: usize = 20;

const CELL_SIZE: f32 = 30.0;
const BOARD_X: f32 = 50.0;
const BOARD_Y: f32 = 60.0;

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

fn draw_cell(col: i32, row: i32, color: Color) {
    let x = BOARD_X + col as f32 * CELL_SIZE;
    let y = BOARD_Y + row as f32 * CELL_SIZE;
    draw_rectangle(x, y, CELL_SIZE, CELL_SIZE, color);
    draw_rectangle_lines(x, y, CELL_SIZE, CELL_SIZE, 1.0, DARKGRAY);
}

fn draw_board_outline() {
    let width = BOARD_WIDTH as f32 * CELL_SIZE;
    let height = BOARD_HEIGHT as f32 * CELL_SIZE;
    draw_rectangle_lines(BOARD_X, BOARD_Y, width, height, 2.0, WHITE);
}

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
        for (row, line) in self.cells.iter().enumerate() {
            for (col, cell) in line.iter().enumerate() {
                draw_cell(col as i32, row as i32, cell.unwrap_or(BLACK));
            }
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
