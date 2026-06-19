use std::time::{Duration, Instant};

use core_graphics::geometry::CGPoint;

use crate::types::RecoveryConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryTrigger {
    ForegroundAppChanged,
    FocusChanged,
    MouseLeftPasswordField,
}

#[derive(Debug)]
pub struct RecoveryTracker {
    deadline: Option<Instant>,
    interval: Duration,
    duration: Duration,
    last_tick: Option<Instant>,
    password_origin: Option<CGPoint>,
    mouse_leave_threshold: f64,
}

impl RecoveryTracker {
    pub fn new(config: &RecoveryConfig) -> Self {
        Self {
            deadline: None,
            interval: Duration::from_millis(config.retry_interval_ms.max(450)),
            duration: Duration::from_millis(config.retry_duration_ms.max(300)),
            last_tick: None,
            password_origin: None,
            mouse_leave_threshold: 64.0,
        }
    }

    pub fn update_config(&mut self, config: &RecoveryConfig) {
        self.interval = Duration::from_millis(config.retry_interval_ms.max(450));
        self.duration = Duration::from_millis(config.retry_duration_ms.max(300));
    }

    pub fn trigger(&mut self, _reason: RecoveryTrigger, now: Instant) {
        self.deadline = Some(now + self.duration);
        self.last_tick = None;
    }

    pub fn remember_password_mouse_origin(&mut self, point: CGPoint) {
        self.password_origin = Some(point);
    }

    pub fn clear_password_mouse_origin(&mut self) {
        self.password_origin = None;
    }

    pub fn should_trigger_mouse_leave(&mut self, point: CGPoint, now: Instant) -> bool {
        let Some(origin) = self.password_origin else {
            return false;
        };

        let dx = point.x - origin.x;
        let dy = point.y - origin.y;
        let distance = (dx * dx + dy * dy).sqrt();
        if distance < self.mouse_leave_threshold {
            return false;
        }

        self.clear_password_mouse_origin();
        self.trigger(RecoveryTrigger::MouseLeftPasswordField, now);
        true
    }

    pub fn should_tick(&mut self, now: Instant) -> bool {
        let Some(deadline) = self.deadline else {
            return false;
        };

        if now > deadline {
            self.deadline = None;
            self.last_tick = None;
            return false;
        }

        if self
            .last_tick
            .is_some_and(|last_tick| now.duration_since(last_tick) < self.interval)
        {
            return false;
        }

        self.last_tick = Some(now);
        true
    }

    #[cfg(test)]
    pub fn is_active(&self, now: Instant) -> bool {
        self.deadline.is_some_and(|deadline| now <= deadline)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> RecoveryConfig {
        RecoveryConfig {
            retry_interval_ms: 150,
            retry_duration_ms: 2_000,
        }
    }

    #[test]
    fn recovery_window_expires() {
        let now = Instant::now();
        let mut tracker = RecoveryTracker::new(&config());

        tracker.trigger(RecoveryTrigger::FocusChanged, now);

        assert!(tracker.is_active(now + Duration::from_millis(500)));
        assert!(!tracker.is_active(now + Duration::from_millis(2_100)));
    }

    #[test]
    fn mouse_leave_password_field_triggers_recovery() {
        let now = Instant::now();
        let mut tracker = RecoveryTracker::new(&config());

        tracker.remember_password_mouse_origin(CGPoint::new(10.0, 10.0));

        assert!(!tracker.should_trigger_mouse_leave(CGPoint::new(20.0, 10.0), now));
        assert!(tracker.should_trigger_mouse_leave(CGPoint::new(80.0, 10.0), now));
        assert!(tracker.is_active(now));
    }
}
