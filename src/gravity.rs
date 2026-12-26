const FALL_INTERVAL_SECONDS: f32 = 0.5;

pub struct GravityTimer {
    elapsed_seconds: f32,
}

impl GravityTimer {
    pub fn new() -> Self {
        GravityTimer {
            elapsed_seconds: 0.0,
        }
    }

    pub fn tick(&mut self, frame_seconds: f32) -> bool {
        self.elapsed_seconds += frame_seconds;

        if self.elapsed_seconds >= FALL_INTERVAL_SECONDS {
            self.elapsed_seconds -= FALL_INTERVAL_SECONDS;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_only_after_the_full_interval() {
        let mut timer = GravityTimer::new();
        assert!(!timer.tick(0.25));
        assert!(timer.tick(0.25));
    }

    #[test]
    fn keeps_leftover_time_for_the_next_fall() {
        let mut timer = GravityTimer::new();
        assert!(timer.tick(0.75));
        assert!(timer.tick(0.25));
    }
}
