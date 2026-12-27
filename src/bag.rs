use macroquad::rand::gen_range;

use crate::tetromino::TetrominoKind;

pub struct PieceBag {
    kinds: Vec<TetrominoKind>,
}

impl PieceBag {
    pub fn new() -> Self {
        PieceBag { kinds: Vec::new() }
    }

    pub fn take_next(&mut self) -> TetrominoKind {
        if self.kinds.is_empty() {
            self.refill();
        }

        let index = gen_range(0, self.kinds.len());
        self.kinds.swap_remove(index)
    }

    fn refill(&mut self) {
        self.kinds = TetrominoKind::ALL.to_vec();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_seven_pieces_contain_each_kind_once() {
        let mut bag = PieceBag::new();

        for _ in 0..3 {
            let mut taken_kinds = Vec::new();
            for _ in 0..TetrominoKind::ALL.len() {
                taken_kinds.push(bag.take_next());
            }

            for kind in TetrominoKind::ALL {
                assert!(taken_kinds.contains(&kind), "{:?} is missing", kind);
            }
        }
    }
}
