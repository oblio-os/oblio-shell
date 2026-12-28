use std::time::{Duration, Instant};

use crate::motion::Animations;

/// The time that a card has left. It can stand still.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    total: Duration,
    /// How much was left when it last started or stopped.
    left: Duration,
    /// Since when it runs. Nothing while it stands still.
    since: Option<Instant>,
}

impl Clock {
    pub fn new(total: Duration, now: Instant) -> Self {
        Self { total, left: total, since: Some(now) }
    }

    pub fn left(&self, now: Instant) -> Duration {
        let gone = self.since.map_or(Duration::ZERO, |since| now.saturating_duration_since(since));
        self.left.saturating_sub(gone)
    }

    /// What's left of it, from 1 to 0.
    pub fn part(&self, now: Instant, animations: Animations) -> f32 {
        let gone = animations.in_steps(self.total - self.left(now));
        1.0 - gone.as_secs_f32() / self.total.as_secs_f32()
    }

    pub fn runs(&mut self, runs: bool, now: Instant) {
        if runs != self.since.is_some() {
            (self.left, self.since) = (self.left(now), runs.then_some(now));
        }
    }

    /// When its line is one of `steps` shorter. Nothing while it stands still.
    pub fn next(&self, now: Instant, steps: u32, animations: Animations) -> Option<Instant> {
        self.since?;
        let left = self.left(now);
        Some(now + animations.next(self.total - left, self.total / steps.max(1)).min(left))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMOOTH: Animations = Animations(true);

    #[test]
    fn it_runs_out_but_not_while_it_stands_still() {
        let start = Instant::now();
        let at = |time| start + Duration::from_millis(time);
        let mut clock = Clock::new(Duration::from_secs(4), start);
        assert_eq!((clock.part(start, SMOOTH), clock.part(at(1000), SMOOTH)), (1.0, clock.part(at(1005), SMOOTH)));
        assert!((clock.part(at(1000), SMOOTH) - 0.75).abs() < 0.01);
        clock.runs(false, at(1000));
        clock.runs(false, at(2000));
        assert_eq!(
            (clock.part(at(60_000), SMOOTH), clock.next(at(60_000), 100, SMOOTH)),
            (clock.part(at(1000), SMOOTH), None)
        );
        clock.runs(true, at(60_000));
        assert_eq!(clock.left(at(62_000)), Duration::from_secs(1));
        assert_eq!((clock.left(at(90_000)), clock.next(at(90_000), 100, SMOOTH)), (Duration::ZERO, Some(at(90_000))));
    }

    #[test]
    fn without_animations_it_gets_shorter_once_a_second() {
        let start = Instant::now();
        let at = |time| start + Duration::from_millis(time);
        let jumps = Animations(false);
        let clock = |millis| Clock::new(Duration::from_millis(millis), start);
        let parts = [0, 999, 1000, 1999, 3999].map(|time| clock(4000).part(at(time), jumps));
        assert_eq!(parts, [1.0, 1.0, 0.75, 0.75, 0.25]);
        // Whenever we look, the next time is the next whole second, or the end.
        let next = [0, 300, 1000, 1700, 2100].map(|time| clock(2500).next(at(time), 100, jumps));
        assert_eq!(next, [1000, 1000, 2000, 2000, 2500].map(|time| Some(at(time))));
    }
}
