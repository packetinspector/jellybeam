//! Per-account D-pad pattern lock (docs/33): the stored salted hash, its wrong-attempt backoff; the three exports live in `object.rs`. Never logs or returns a pattern or hash.

use sha2::{Digest, Sha256};

use crate::types::{LockAttempt, LockStep};

/// docs/33 §1: a pattern is 4 to 12 presses.
const STEPS: std::ops::RangeInclusive<usize> = 4..=12;
/// docs/33 §3: no wait is ever longer than this, so a clock moved back cannot lock an account out.
const WAIT_CAP_MS: u64 = 300_000;

/// docs/33 §2: what `sessions.json` keeps of a pattern: a salted SHA-256 plus the backoff state.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct AccountLock {
    salt: String,
    hash: String,
    misses: u32,
    wait_until_ms: u64,
    /// docs/33 §3: an entry is open and not yet right; the next entry's first check counts it as a miss.
    #[serde(default)]
    open: bool,
}

impl AccountLock {
    /// A fresh lock for `steps`; `None` when the pattern is not 4 to 12 presses.
    pub(crate) fn new(steps: &[LockStep], salt: String) -> Option<Self> {
        STEPS.contains(&steps.len()).then(|| Self {
            hash: hash(&salt, steps),
            salt,
            misses: 0,
            wait_until_ms: 0,
            open: false,
        })
    }

    /// docs/33 §3: the pad checks every press from the 4th. The 4-press check starts an entry: it
    /// first counts the last entry as a miss if that one never came right, then waits out any wait;
    /// longer checks are free but only inside an open entry, so none comes without a counted start.
    /// A right pattern clears everything. `now_ms` is wall-clock milliseconds.
    pub(crate) fn attempt(&mut self, steps: &[LockStep], now_ms: u64) -> LockAttempt {
        self.wait_until_ms = self.wait_until_ms.min(now_ms.saturating_add(WAIT_CAP_MS));
        if steps.len() <= *STEPS.start() {
            if std::mem::take(&mut self.open) {
                self.miss(now_ms);
            }
            if now_ms < self.wait_until_ms {
                return LockAttempt::Waiting {
                    wait_ms: self.wait_until_ms - now_ms,
                };
            }
        } else if !self.open {
            return LockAttempt::Rejected { wait_ms: 0 };
        }
        if hash(&self.salt, steps) == self.hash {
            *self = Self {
                misses: 0,
                wait_until_ms: 0,
                open: false,
                ..self.clone()
            };
            return LockAttempt::Accepted;
        }
        self.open = true;
        LockAttempt::Rejected { wait_ms: 0 }
    }

    /// docs/33 §3: one more miss and its wait: none for the first four, then 30 s, 1, 2 and 5 min.
    fn miss(&mut self, now_ms: u64) {
        self.misses = self.misses.saturating_add(1);
        let wait_ms = match self.misses {
            0..=4 => 0,
            5 => 30_000,
            6 => 60_000,
            7 => 120_000,
            _ => WAIT_CAP_MS,
        };
        self.wait_until_ms = now_ms.saturating_add(wait_ms);
    }
}

/// `SHA-256(salt ‖ "jellybeam-lock-v1" ‖ one byte per press)` as lowercase hex.
fn hash(salt: &str, steps: &[LockStep]) -> String {
    let mut digest = Sha256::new();
    digest.update(salt.as_bytes());
    digest.update(b"jellybeam-lock-v1");
    digest.update(steps.iter().map(|&step| step as u8).collect::<Vec<_>>());
    format!("{:x}", digest.finalize())
}

/// A 4-press pattern the tests in this crate lock accounts with.
#[cfg(test)]
pub(crate) const PATTERN: [LockStep; 4] =
    [LockStep::Up, LockStep::Up, LockStep::Down, LockStep::Left];

#[cfg(test)]
mod tests {
    use super::*;
    use LockStep::{Down, Left, Right, Up};

    fn locked() -> AccountLock {
        AccountLock::new(&PATTERN, "salt-a".to_string()).expect("4 presses is a pattern")
    }

    #[test]
    fn the_same_pattern_hashes_differently_under_another_salt() {
        let other = AccountLock::new(&PATTERN, "salt-b".to_string()).expect("pattern");
        assert_ne!(locked().hash, other.hash);
        assert_eq!(locked().hash, locked().hash);
    }

    #[test]
    fn only_the_exact_steps_are_accepted() {
        let wrong: [&[LockStep]; 4] = [
            &[Up, Up, Down, Right],
            &[Up, Up, Down],
            &[Left, Down, Up, Up],
            &[],
        ];
        for steps in wrong {
            assert!(
                matches!(locked().attempt(steps, 1_000), LockAttempt::Rejected { .. }),
                "{steps:?} must be rejected"
            );
        }
        let mut lock = locked();
        lock.attempt(&[Up, Up, Down, Right], 1_000);
        assert!(matches!(
            lock.attempt(&[Up, Up, Down, Right, Left], 1_000),
            LockAttempt::Rejected { .. }
        ));
        assert_eq!(locked().attempt(&PATTERN, 1_000), LockAttempt::Accepted);
    }

    #[test]
    fn a_wrong_entry_counts_once_when_the_next_one_starts() {
        let mut lock = locked();
        for press in 4..=12 {
            lock.attempt(&vec![Down; press], 1_000);
        }
        assert_eq!(lock.misses, 0, "an entry costs nothing until it is over");
        lock.attempt(&[Down; 4], 1_000);
        assert_eq!(lock.misses, 1, "the next start counts it once");
    }

    #[test]
    fn a_longer_check_without_its_start_checks_nothing() {
        let long = [Up, Up, Down, Left, Right, Right];
        let mut lock = AccountLock::new(&long, "s".to_string()).expect("6 presses");
        assert_eq!(
            lock.attempt(&long, 1_000),
            LockAttempt::Rejected { wait_ms: 0 }
        );
        assert_eq!(
            lock.attempt(&long[..4], 1_000),
            LockAttempt::Rejected { wait_ms: 0 }
        );
        assert_eq!(
            lock.attempt(&long[..5], 1_000),
            LockAttempt::Rejected { wait_ms: 0 }
        );
        assert_eq!(lock.attempt(&long, 1_000), LockAttempt::Accepted);
    }

    #[test]
    fn a_long_pattern_still_opens_after_its_waits() {
        let long = [Up, Up, Down, Left, Right, Right];
        let mut lock = AccountLock::new(&long, "s".to_string()).expect("6 presses");
        for _ in 0..5 {
            lock.attempt(&[Down; 4], 1_000);
        }
        assert_eq!(
            lock.attempt(&long[..4], 1_000),
            LockAttempt::Waiting { wait_ms: 30_000 }
        );
        assert_eq!(
            lock.attempt(&long[..4], 31_000),
            LockAttempt::Rejected { wait_ms: 0 }
        );
        assert_eq!(
            lock.attempt(&long[..5], 31_000),
            LockAttempt::Rejected { wait_ms: 0 }
        );
        assert_eq!(lock.attempt(&long, 31_000), LockAttempt::Accepted);
        assert_eq!((lock.misses, lock.wait_until_ms, lock.open), (0, 0, false));
    }

    #[test]
    fn an_open_entry_survives_a_restart() {
        let mut lock = locked();
        lock.attempt(&[Down; 4], 1_000);
        let saved: AccountLock =
            serde_json::from_str(&serde_json::to_string(&lock).expect("json")).expect("load");
        assert!(saved.open);
        let older: AccountLock = serde_json::from_str(
            r#"{"salt":"s","hash":"h","misses":0,"wait_until_ms":0,"steps":4}"#,
        )
        .expect("lock from an earlier build");
        assert!(!older.open);
    }

    #[test]
    fn a_pattern_is_four_to_twelve_presses() {
        for (len, ok) in [(3, false), (4, true), (12, true), (13, false)] {
            let steps = vec![Right; len];
            assert_eq!(
                AccountLock::new(&steps, "s".to_string()).is_some(),
                ok,
                "{len} presses"
            );
        }
    }

    #[test]
    fn misses_wait_zero_four_times_then_thirty_sixty_hundred_twenty_and_three_hundred_seconds() {
        let mut lock = locked();
        let mut now = 1_000_000;
        lock.attempt(&[Down; 4], now);
        for (miss, wait_ms) in [0, 0, 0, 0, 30_000, 60_000, 120_000, 300_000, 300_000]
            .into_iter()
            .enumerate()
        {
            let expected = if wait_ms == 0 {
                LockAttempt::Rejected { wait_ms: 0 }
            } else {
                LockAttempt::Waiting { wait_ms }
            };
            assert_eq!(lock.attempt(&[Down; 4], now), expected, "miss {}", miss + 1);
            if wait_ms > 0 {
                assert_eq!(
                    lock.attempt(&PATTERN, now + wait_ms - 1),
                    LockAttempt::Waiting { wait_ms: 1 },
                    "the right pattern waits too, miss {}",
                    miss + 1
                );
                now += wait_ms;
                lock.attempt(&[Down; 4], now);
            }
        }
    }

    #[test]
    fn a_wait_set_by_a_clock_that_has_since_moved_back_is_cut_to_five_minutes() {
        let mut lock = locked();
        lock.misses = 8;
        lock.wait_until_ms = 90_000_000;
        assert_eq!(
            lock.attempt(&PATTERN, 1_000),
            LockAttempt::Waiting { wait_ms: 300_000 }
        );
        assert_eq!(lock.attempt(&PATTERN, 301_000), LockAttempt::Accepted);
    }

    #[test]
    fn a_right_pattern_clears_the_misses_and_the_wait() {
        let mut lock = locked();
        (lock.misses, lock.wait_until_ms, lock.open) = (5, 31_000, true);
        assert_eq!(
            lock.attempt(&PATTERN, 1_000),
            LockAttempt::Waiting { wait_ms: 60_000 },
            "the open entry counts first, as miss 6"
        );
        assert_eq!(lock.attempt(&PATTERN, 61_000), LockAttempt::Accepted);
        assert_eq!((lock.misses, lock.wait_until_ms, lock.open), (0, 0, false));
    }
}
