use std::cell::Cell;
use std::time::{Duration, Instant};

#[derive(Debug, Default)]
pub struct ReopenGuard {
    hidden_at: Cell<Option<Instant>>,
}

impl ReopenGuard {
    const WAIT: Duration = Duration::from_millis(400);

    pub fn note_hidden(&self, now: Instant) {
        self.hidden_at.set(Some(now));
    }

    #[must_use]
    pub fn allows_show(&self, now: Instant) -> bool {
        Self::wait_is_over(self.hidden_at.get(), now)
    }

    fn wait_is_over(hidden_at: Option<Instant>, now: Instant) -> bool {
        hidden_at.is_none_or(|moment| now.duration_since(moment) >= Self::WAIT)
    }
}
