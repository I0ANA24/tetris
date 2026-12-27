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
}
