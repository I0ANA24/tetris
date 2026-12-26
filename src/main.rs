use macroquad::prelude::*;

const WINDOW_WIDTH: i32 = 700;
const WINDOW_HEIGHT: i32 = 900;

const BOARD_WIDTH: usize = 10;
const BOARD_HEIGHT: usize = 20;

const CELL_SIZE: f32 = 30.0;
const BOARD_X: f32 = 50.0;
const BOARD_Y: f32 = 60.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TetrominoKind {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

impl TetrominoKind {
    // TODO: remove once used in feature/random-next-piece
    #[allow(dead_code)]
    const ALL: [TetrominoKind; 7] = [
        TetrominoKind::I,
        TetrominoKind::O,
        TetrominoKind::T,
        TetrominoKind::S,
        TetrominoKind::Z,
        TetrominoKind::J,
        TetrominoKind::L,
    ];

    fn cells(self) -> [(i32, i32); 4] {
        match self {
            // █ █ █ █
            TetrominoKind::I => [(0, 1), (1, 1), (2, 1), (3, 1)],
            // █ █
            // █ █
            TetrominoKind::O => [(0, 0), (1, 0), (0, 1), (1, 1)],
            // . █ .
            // █ █ █
            TetrominoKind::T => [(1, 0), (0, 1), (1, 1), (2, 1)],
            // . █ █
            // █ █ .
            TetrominoKind::S => [(1, 0), (2, 0), (0, 1), (1, 1)],
            // █ █ .
            // . █ █
            TetrominoKind::Z => [(0, 0), (1, 0), (1, 1), (2, 1)],
            // █ . .
            // █ █ █
            TetrominoKind::J => [(0, 0), (0, 1), (1, 1), (2, 1)],
            // . . █
            // █ █ █
            TetrominoKind::L => [(2, 0), (0, 1), (1, 1), (2, 1)],
        }
    }

    fn color(self) -> Color {
        match self {
            TetrominoKind::I => SKYBLUE,
            TetrominoKind::O => YELLOW,
            TetrominoKind::T => PURPLE,
            TetrominoKind::S => GREEN,
            TetrominoKind::Z => RED,
            TetrominoKind::J => BLUE,
            TetrominoKind::L => ORANGE,
        }
    }
}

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
    fn every_kind_has_four_distinct_cells() {
        for kind in TetrominoKind::ALL {
            let cells = kind.cells();
            for (i, a) in cells.iter().enumerate() {
                for b in &cells[i + 1..] {
                    assert_ne!(a, b, "{:?} has a duplicate cell", kind);
                }
            }
        }
    }

    #[test]
    fn cells_fit_in_a_4x4_box() {
        for kind in TetrominoKind::ALL {
            for (col, row) in kind.cells() {
                assert!(
                    (0..4).contains(&col) && (0..4).contains(&row),
                    "{:?} has cell ({}, {}) outside the 4x4 box",
                    kind,
                    col,
                    row
                );
            }
        }
    }

    #[test]
    fn every_kind_has_a_unique_color() {
        for (i, a) in TetrominoKind::ALL.iter().enumerate() {
            for b in &TetrominoKind::ALL[i + 1..] {
                assert_ne!(a.color(), b.color(), "{:?} and {:?} share a color", a, b);
            }
        }
    }

    #[test]
    fn new_piece_spawns_at_top_center() {
        let piece = Piece::new(TetrominoKind::O);
        assert_eq!(piece.cells(), [(3, 0), (4, 0), (3, 1), (4, 1)]);
    }
}
