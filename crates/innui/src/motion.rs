use std::time::Duration;

use gpui::{Animation, SpringAnimation, SpringConfig};
use web_time::Instant;

pub const QUICK: Duration = Duration::from_millis(300);

pub fn bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> impl Fn(f32) -> f32 {
    let curve = |a: f32, b: f32, t: f32| {
        3.0 * a * t * (1.0 - t).powi(2) + 3.0 * b * t * t * (1.0 - t) + t.powi(3)
    };
    move |x| {
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..24 {
            let mid = (lo + hi) / 2.0;
            if curve(x1, x2, mid) < x {
                lo = mid
            } else {
                hi = mid
            }
        }
        curve(y1, y2, (lo + hi) / 2.0)
    }
}

pub fn ease() -> Animation {
    Animation::new(QUICK).with_easing(bezier(0.4, 0.0, 0.2, 1.0))
}

pub fn spring_quick() -> Animation {
    Animation::new(Duration::from_millis(200)).with_easing(bezier(0.2, 0.8, 0.2, 1.0))
}

pub fn spring() -> Animation {
    Animation::new(QUICK).with_easing(bezier(0.2, 0.8, 0.2, 1.0))
}

#[derive(Default, Clone, Copy)]
pub struct Change<T> {
    value: Option<T>,
    pub generation: usize,
}

impl<T: PartialEq + Copy> Change<T> {
    pub fn track(&mut self, value: T) -> Option<T> {
        let before = self.value.replace(value);
        if before.is_some_and(|before| before != value) {
            self.generation += 1;
        }
        before
    }

    pub fn moved(&self) -> bool {
        self.generation > 0
    }
}

/// A slow breathing fade for things that are still loading, like CSS `animate-pulse`.
pub fn pulse() -> Animation {
    Animation::new(Duration::from_secs(2)).repeat().with_easing(gpui::pulsating_between(0.45, 1.0))
}

/// Settles in about 300ms without overshooting, like the web desktop's 300ms transitions.
pub fn smooth() -> SpringAnimation {
    SpringAnimation::new(SpringConfig::new(400.0, 40.0, 1.0))
}

/// Quicker, for small things like menus and toggles.
pub fn snappy() -> SpringAnimation {
    SpringAnimation::new(SpringConfig::new(900.0, 60.0, 1.0))
}

/// Eases a set of values toward a target, restarting from wherever they are when the
/// target changes, like a CSS transition.
#[derive(Clone, Copy)]
pub struct Tween<const N: usize> {
    from: [f32; N],
    to: [f32; N],
    start: Instant,
    duration: Duration,
}

impl<const N: usize> Tween<N> {
    pub fn new(value: [f32; N]) -> Self {
        Self { from: value, to: value, start: Instant::now(), duration: Duration::ZERO }
    }

    pub fn from(from: [f32; N], to: [f32; N], now: Instant, duration: Duration) -> Self {
        Self { from, to, start: now, duration }
    }

    fn progress(&self, now: Instant) -> f32 {
        if self.duration.is_zero() {
            return 1.0;
        }
        let t = (now.saturating_duration_since(self.start).as_secs_f32() / self.duration.as_secs_f32()).min(1.0);
        bezier(0.2, 0.8, 0.2, 1.0)(t)
    }

    pub fn value(&self, now: Instant) -> [f32; N] {
        let p = self.progress(now);
        std::array::from_fn(|i| self.from[i] + (self.to[i] - self.from[i]) * p)
    }

    pub fn target(&self) -> [f32; N] {
        self.to
    }

    pub fn moving(&self, now: Instant) -> bool {
        self.progress(now) < 1.0
    }

    pub fn retarget(&mut self, to: [f32; N], now: Instant, duration: Duration) {
        if to != self.to {
            *self = Self::from(self.value(now), to, now, duration);
        }
    }

    pub fn jump(&mut self, to: [f32; N]) {
        *self = Self::new(to);
    }
}
