pub struct Score {
    points: u32,
    total_cleared_rows: usize,
}

impl Score {
    pub fn new() -> Self {
        Score {
            points: 0,
            total_cleared_rows: 0,
        }
    }

    pub fn add_cleared_rows(&mut self, cleared_rows: usize) {
        self.points += points_for_cleared_rows(cleared_rows);
        self.total_cleared_rows += cleared_rows;
    }

    pub fn points(&self) -> u32 {
        self.points
    }

    pub fn total_cleared_rows(&self) -> usize {
        self.total_cleared_rows
    }
}

fn points_for_cleared_rows(cleared_rows: usize) -> u32 {
    match cleared_rows {
        1 => 100,
        2 => 300,
        3 => 500,
        4 => 800,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clearing_more_rows_at_once_gives_more_points() {
        assert_eq!(points_for_cleared_rows(1), 100);
        assert_eq!(points_for_cleared_rows(2), 300);
        assert_eq!(points_for_cleared_rows(3), 500);
        assert_eq!(points_for_cleared_rows(4), 800);
    }

    #[test]
    fn clearing_no_rows_gives_no_points() {
        assert_eq!(points_for_cleared_rows(0), 0);
    }

    #[test]
    fn new_score_starts_at_zero() {
        assert_eq!(Score::new().points(), 0);
    }

    #[test]
    fn points_add_up_over_several_clears() {
        let mut score = Score::new();
        score.add_cleared_rows(1);
        score.add_cleared_rows(0);
        score.add_cleared_rows(4);
        assert_eq!(score.points(), 900);
    }

    #[test]
    fn cleared_rows_add_up_over_several_clears() {
        let mut score = Score::new();
        score.add_cleared_rows(1);
        score.add_cleared_rows(0);
        score.add_cleared_rows(4);
        assert_eq!(score.total_cleared_rows(), 5);
    }
}
