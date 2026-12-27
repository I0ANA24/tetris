use macroquad::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TetrominoKind {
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

    pub fn cells(self) -> [(i32, i32); 4] {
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

    pub fn color(self) -> Color {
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

    pub fn box_size(self) -> i32 {
        match self {
            TetrominoKind::I => 4,
            TetrominoKind::O => 2,
            _ => 3,
        }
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
}
