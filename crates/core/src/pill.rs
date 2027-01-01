//! The pill: one small element that shows the one thing that matters now.
//! Pure state machine: which source wins, when it goes away, what the bar draws.

/// What the pill can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    Idle,
    Music,
    Download,
    Screenshot,
    Volume,
    Message,
    Code,
    Event,
    Timer,
    Mic,
    Camera,
}

impl Source {
    /// Higher number wins when two sources are active at once.
    pub fn priority(self) -> u8 {
        match self {
            Source::Idle => 0,
            Source::Music => 10,
            Source::Download => 20,
            Source::Screenshot => 30,
            Source::Volume => 40,
            Source::Message => 50,
            Source::Code => 60,
            Source::Event => 70,
            Source::Timer => 80,
            Source::Mic => 90,
            Source::Camera => 100,
        }
    }

    /// How long a one-off show stays after it was raised, in milliseconds.
    /// Zero means "stays until cleared" (timers, events, music, devices in use).
    pub fn ttl_ms(self) -> u64 {
        match self {
            Source::Volume => 2_000,
            Source::Message => 6_000,
            Source::Screenshot => 8_000,
            Source::Download => 8_000,
            Source::Code => 30_000,
            _ => 0,
        }
    }
}

/// One active thing the pill may show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub source: Source,
    /// Short text for the pill (for example "Timer 09:58", "VOL 40%").
    pub label: String,
    /// When it was raised or last refreshed (milliseconds, monotonic clock).
    pub since: u64,
}

/// The pill's list of active items.
#[derive(Clone, Debug, Default)]
pub struct Pill {
    items: Vec<Item>,
}

impl Pill {
    pub fn new() -> Self {
        Pill { items: Vec::new() }
    }

    /// Raise a source. A source that is already active is refreshed (new label
    /// and time) instead of duplicated.
    pub fn show(&mut self, source: Source, now_ms: u64, label: impl Into<String>) {
        if source == Source::Idle {
            return;
        }
        let label = label.into();
        if let Some(it) = self.items.iter_mut().find(|it| it.source == source) {
            it.label = label;
            it.since = now_ms;
        } else {
            self.items.push(Item { source, label, since: now_ms });
        }
    }

    pub fn clear(&mut self, source: Source) {
        self.items.retain(|it| it.source != source);
    }

    pub fn clear_all(&mut self) {
        self.items.clear();
    }

    /// Drop items whose time is over at `now_ms`.
    pub fn prune(&mut self, now_ms: u64) {
        self.items.retain(|it| {
            let ttl = it.source.ttl_ms();
            ttl == 0 || now_ms.saturating_sub(it.since) < ttl
        });
    }

    /// The item that wins now: highest priority, then newest. `None` means idle.
    pub fn active(&self, now_ms: u64) -> Option<&Item> {
        self.items
            .iter()
            .filter(|it| {
                let ttl = it.source.ttl_ms();
                ttl == 0 || now_ms.saturating_sub(it.since) < ttl
            })
            .max_by(|a, b| {
                a.source
                    .priority()
                    .cmp(&b.source.priority())
                    .then(a.since.cmp(&b.since))
            })
    }

    /// Next future time something expires, if any. Used to set a timer so the
    /// pill clears itself without polling. Already-expired items give `None`.
    pub fn next_expiry(&self, now_ms: u64) -> Option<u64> {
        self.items
            .iter()
            .filter_map(|it| {
                let ttl = it.source.ttl_ms();
                if ttl == 0 {
                    None
                } else {
                    let end = it.since + ttl;
                    if end > now_ms {
                        Some(end)
                    } else {
                        None
                    }
                }
            })
            .min()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_pill_is_idle() {
        let mut p = Pill::new();
        assert!(p.is_empty());
        assert_eq!(p.active(1000), None);
        p.show(Source::Idle, 1000, "never shown");
        assert!(p.is_empty(), "idle is not an item");
    }

    #[test]
    fn higher_priority_wins() {
        let mut p = Pill::new();
        p.show(Source::Music, 1000, "song");
        p.show(Source::Volume, 1000, "VOL 40%");
        assert_eq!(p.active(1000).unwrap().source, Source::Volume);
        p.show(Source::Timer, 1000, "Timer 10:00");
        assert_eq!(p.active(1000).unwrap().source, Source::Timer);
        p.show(Source::Camera, 1000, "Camera on");
        assert_eq!(p.active(1000).unwrap().source, Source::Camera);
    }

    #[test]
    fn same_priority_newest_wins() {
        let mut p = Pill::new();
        p.show(Source::Message, 1000, "a");
        assert_eq!(p.active(1000).unwrap().label, "a");
    }

    #[test]
    fn timed_sources_expire_and_sticky_ones_stay() {
        let mut p = Pill::new();
        p.show(Source::Volume, 1000, "VOL 50%");
        p.show(Source::Music, 1000, "song");
        assert_eq!(p.active(2_999).unwrap().source, Source::Volume);
        assert_eq!(p.active(3_000).unwrap().source, Source::Music, "volume gone after 2 s");
        // Music has no ttl: still active a day later.
        assert_eq!(p.active(1000 + 86_400_000).unwrap().source, Source::Music);
    }

    #[test]
    fn when_the_top_expires_the_next_one_shows() {
        let mut p = Pill::new();
        p.show(Source::Message, 0, "hello");
        p.show(Source::Volume, 1000, "VOL 30%");
        // Volume ends at 3000, message ends at 6000.
        assert_eq!(p.active(3500).unwrap().source, Source::Message);
        assert_eq!(p.active(6000), None, "both over");
        p.prune(6000);
        assert!(p.is_empty());
    }

    #[test]
    fn refresh_resets_the_clock_and_updates_the_label() {
        let mut p = Pill::new();
        p.show(Source::Timer, 0, "Timer 09:59");
        p.show(Source::Timer, 1000, "Timer 09:58");
        assert_eq!(p.len(), 1, "no duplicate");
        let it = p.active(1000).unwrap();
        assert_eq!(it.label, "Timer 09:58");
        assert_eq!(it.since, 1000);
    }

    #[test]
    fn clear_and_clear_all() {
        let mut p = Pill::new();
        p.show(Source::Timer, 0, "t");
        p.show(Source::Music, 0, "m");
        p.clear(Source::Timer);
        assert_eq!(p.active(0).unwrap().source, Source::Music);
        p.clear_all();
        assert!(p.is_empty());
    }

    #[test]
    fn next_expiry_points_at_the_soonest_end() {
        let mut p = Pill::new();
        p.show(Source::Timer, 0, "t"); // no expiry
        assert_eq!(p.next_expiry(0), None);
        p.show(Source::Volume, 1000, "v"); // ends 3000
        p.show(Source::Message, 1500, "m"); // ends 7500
        assert_eq!(p.next_expiry(1600), Some(3000));
        assert_eq!(p.next_expiry(3500), Some(7500), "volume is over, message still waits");
        assert_eq!(p.next_expiry(9000), None, "nothing left to wait for");
    }
}
