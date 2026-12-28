use std::time::{Duration, Instant};

/// How long something takes to come or go. Everything that moves together arrives together.
pub const COMES: Duration = Duration::from_millis(180);
pub const GOES: Duration = Duration::from_millis(220);
/// How long something takes to light up when the mouse gets on it.
const LIGHTS_UP: Duration = Duration::from_millis(150);

/// While something moves, there's a new picture this often. More of them cost more, and you don't see it.
const STEP: Duration = Duration::from_millis(16);
/// Without animations, what shows the time jumps this often.
const JUMP: Duration = Duration::from_secs(1);

/// Whether things may move: `animations` in the settings. Everything here asks for it, so nothing that moves can forget it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Animations(pub bool);

impl Default for Animations {
    fn default() -> Self {
        Self(true)
    }
}

impl Animations {
    fn step(self) -> Duration {
        if self.0 { STEP } else { JUMP }
    }

    /// Something that comes or goes takes this long.
    fn takes(self, time: Duration) -> Duration {
        if self.0 { time } else { Duration::ZERO }
    }

    /// A lot can happen between two steps, and each time we look again. This way it still looks the same until the next step.
    pub fn in_steps(self, time: Duration) -> Duration {
        self.step() * (time.as_nanos() / self.step().as_nanos()) as u32
    }

    /// For something that shows how much time is gone: how long until it looks different. `every` is how often you'd see that.
    pub fn next(self, gone: Duration, every: Duration) -> Duration {
        if self.0 { every.max(STEP) } else { JUMP - (gone - self.in_steps(gone)) }
    }
}

/// Something on its way: fast at first, and then slower.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    start: Instant,
    takes: Duration,
}

impl Motion {
    pub fn new(start: Instant, takes: Duration, animations: Animations) -> Self {
        Self { start, takes: animations.takes(takes) }
    }

    /// How far it is, from 0 to 1.
    pub fn part(&self, now: Instant) -> f32 {
        if self.is_there(now) {
            return 1.0;
        }
        let gone = Animations(true).in_steps(now.saturating_duration_since(self.start)).as_secs_f32()
            / self.takes.as_secs_f32();
        1.0 - (1.0 - gone.clamp(0.0, 1.0)).powi(3)
    }

    pub fn is_there(&self, now: Instant) -> bool {
        now >= self.start + self.takes
    }

    /// When to look again, until it's there.
    pub fn next(&self, now: Instant) -> Option<Instant> {
        (!self.is_there(now)).then(|| now + STEP)
    }
}

/// What lights up under the mouse. It fades in, and the one that the mouse left fades out. `K` says which one it is.
pub struct Glow<K> {
    on: Option<K>,
    /// The ones that aren't done yet: how lit they were, and since when they change.
    changes: Vec<(K, f32, Instant)>,
}

impl<K> Default for Glow<K> {
    fn default() -> Self {
        Self { on: None, changes: Vec::new() }
    }
}

impl<K: Copy + PartialEq> Glow<K> {
    /// The mouse is on this one now.
    pub fn is_on(&mut self, on: Option<K>, now: Instant, animations: Animations) {
        let takes = animations.takes(LIGHTS_UP);
        self.changes.retain(|(_, _, since)| now < *since + takes);
        if on == self.on {
            return;
        }
        for which in [self.on, on].into_iter().flatten() {
            let lit = self.lit(which, now);
            self.changes.retain(|(other, ..)| *other != which);
            self.changes.push((which, lit, now));
        }
        self.changes.retain(|_| !takes.is_zero());
        self.on = on;
    }

    /// From 0 to 1.
    pub fn lit(&self, which: K, now: Instant) -> f32 {
        let end = if self.on == Some(which) { 1.0 } else { 0.0 };
        let Some((_, start, since)) = self.changes.iter().find(|(other, ..)| *other == which) else { return end };
        let gone =
            Animations(true).in_steps(now.saturating_duration_since(*since)).as_secs_f32() / LIGHTS_UP.as_secs_f32();
        if now >= *since + LIGHTS_UP { end } else { start + (end - start) * gone }
    }

    /// When to look again. Nothing when it rests.
    pub fn next(&self, now: Instant) -> Option<Instant> {
        self.changes.iter().any(|(_, _, since)| now < *since + LIGHTS_UP).then(|| now + STEP)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_starts_fast_arrives_in_time_and_then_rests() {
        let start = Instant::now();
        let motion = Motion::new(start, Duration::from_millis(200), Animations(true));
        let at = |time| start + Duration::from_millis(time);
        assert_eq!([0, 200, 900].map(|time| motion.part(at(time))), [0.0, 1.0, 1.0]);
        assert!(motion.part(at(100)) > 0.8);
        assert_eq!(motion.part(at(50)), motion.part(at(60)));
        assert_eq!([199, 200].map(|time| motion.next(at(time)).is_some()), [true, false]);
    }

    #[test]
    fn it_lights_up_slowly_and_goes_back_from_where_it_was() {
        let start = Instant::now();
        let at = |time| start + Duration::from_millis(time);
        let mut glow = Glow::default();
        glow.is_on(Some('a'), at(0), Animations(true));
        assert_eq!((glow.lit('a', at(0)), glow.lit('a', at(150)), glow.lit('b', at(150))), (0.0, 1.0, 0.0));
        let half = glow.lit('a', at(80));
        assert!((half - 0.53).abs() < 0.01, "{half}");
        glow.is_on(Some('b'), at(80), Animations(true));
        assert_eq!((glow.lit('a', at(80)), glow.lit('b', at(80))), (half, 0.0));
        assert!(glow.lit('a', at(150)) < half && glow.lit('b', at(150)) > 0.0);
        assert_eq!((glow.lit('a', at(230)), glow.lit('b', at(230))), (0.0, 1.0));
        assert_eq!((glow.next(at(229)).is_some(), glow.next(at(230))), (true, None));
    }

    #[test]
    fn without_animations_everything_is_there_at_once() {
        let start = Instant::now();
        let at = |time| start + Duration::from_millis(time);
        let motion = Motion::new(start, GOES, Animations(false));
        assert_eq!((motion.part(start), motion.is_there(start), motion.next(start)), (1.0, true, None));
        let mut glow = Glow::default();
        glow.is_on(Some('a'), at(0), Animations(false));
        assert_eq!((glow.lit('a', at(0)), glow.next(at(0))), (1.0, None));
        glow.is_on(Some('b'), at(0), Animations(false));
        assert_eq!((glow.lit('a', at(0)), glow.lit('b', at(0))), (0.0, 1.0));
        // Switched off while something still fades.
        glow.is_on(None, at(10), Animations(true));
        assert!(glow.lit('b', at(50)) > 0.0);
        glow.is_on(None, at(50), Animations(false));
        assert_eq!((glow.lit('b', at(50)), glow.next(at(50))), (0.0, None));
    }
}
