//! Daily puzzles: points, streaks and answer checks for the server.
//!
//! Ported verbatim from the ZaarHub app add-on pack (`server/rust/src/lib.rs`), so the server
//! and the app share one set of rules. Both are tested against `games_vectors.tsv`.
//!
//! A `day` is whole days since 1970-01-01, counted in Florida time (America/New_York) by the
//! caller — these functions only see the integer day number.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rates {
    pub visit: u32,
    pub first_puzzle: u32,
    pub extra_puzzle: u32,
    /// Most a day can pay for visiting and playing. Streak bonuses come on top.
    pub day_max: u32,
    pub week_streak: u32,
    pub month_streak: u32,
    /// Most a calendar month can pay, bonuses included.
    pub month_max: u32,
}

/// Fixed amounts. Never tie them to speed, rank or chance (Google Play, "Gamified Loyalty Programs").
/// David approved 10/day, ~300/month (day_max 10, month_max 300).
pub const RATES: Rates = Rates {
    visit: 1,
    first_puzzle: 2,
    extra_puzzle: 1,
    day_max: 10,
    week_streak: 5,
    month_streak: 15,
    month_max: 300,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grant {
    Visit,
    FirstPuzzle,
    ExtraPuzzle,
    WeekStreak,
    MonthStreak,
}

/// What one event pays. `day` is what visits and puzzles paid today, without streak bonuses.
/// `month` is everything the puzzles paid this calendar month. Read both totals and write the
/// ledger row in one transaction that holds a lock on the player.
pub fn grant(kind: Grant, day: u32, month: u32, r: &Rates) -> u32 {
    let (rate, bonus) = match kind {
        Grant::Visit => (r.visit, false),
        Grant::FirstPuzzle => (r.first_puzzle, false),
        Grant::ExtraPuzzle => (r.extra_puzzle, false),
        Grant::WeekStreak => (r.week_streak, true),
        Grant::MonthStreak => (r.month_streak, true),
    };
    let month_room = r.month_max.saturating_sub(month);
    let room = if bonus {
        month_room
    } else {
        month_room.min(r.day_max.saturating_sub(day))
    };
    rate.min(room)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Streak {
    pub days: u32,
    pub best: u32,
    pub last: Option<i64>,
    pub freezes: u32,
}

pub const MAX_FREEZES: u32 = 2;
pub const STREAK_BADGES: [u32; 5] = [3, 5, 7, 31, 100];

impl Streak {
    fn missed(&self, today: i64) -> i64 {
        self.last.map_or(0, |last| (today - last - 1).max(0))
    }
    fn alive(&self, today: i64) -> bool {
        self.missed(today) <= i64::from(self.freezes)
    }

    /// Call when a puzzle is finished. Only the first one each day changes anything.
    pub fn play(self, today: i64) -> Streak {
        if self.last.is_some_and(|last| today <= last) {
            return self;
        }
        let kept = self.last.is_some() && self.alive(today);
        let days = if kept { self.days + 1 } else { 1 };
        // `alive` proved that the missed days fit in the freezes.
        let mut freezes = if kept {
            self.freezes - self.missed(today) as u32
        } else {
            self.freezes
        };
        if days.is_multiple_of(7) {
            freezes = (freezes + 1).min(MAX_FREEZES);
        }
        Streak {
            days,
            best: self.best.max(days),
            last: Some(today),
            freezes,
        }
    }

    /// The streak to show now: 0 once more days were missed than freezes can cover.
    pub fn live_days(&self, today: i64) -> u32 {
        if self.alive(today) {
            self.days
        } else {
            0
        }
    }
    pub fn live_freezes(&self, today: i64) -> u32 {
        if self.alive(today) {
            self.freezes - self.missed(today) as u32
        } else {
            self.freezes
        }
    }

    /// When a guest makes an account, the longer live streak wins. Freezes never add up.
    pub fn merge(self, guest: Streak, today: i64) -> Streak {
        let winner = if guest.live_days(today) > self.live_days(today) {
            guest
        } else {
            self
        };
        Streak {
            best: self.best.max(guest.best),
            freezes: self.freezes.max(guest.freezes).min(MAX_FREEZES),
            ..winner
        }
    }
    /// Once per account, when the streak is first saved.
    pub fn welcome_freeze(self) -> Streak {
        Streak {
            freezes: (self.freezes + 1).min(MAX_FREEZES),
            ..self
        }
    }
}

pub fn bonus_open(days: u32, played_today: bool) -> bool {
    played_today && days > 0 && days.is_multiple_of(7)
}

pub const HINT_SECONDS: u32 = 15;
pub fn rank_time(seconds: u32, hints: u32) -> u32 {
    seconds + hints * HINT_SECONDS
}
/// Faster than this still counts for the streak and points, but isn't ranked.
pub fn fastest(game: &str) -> u32 {
    match game {
        "causeway" => 3,
        "palms" => 6,
        "bonus" => 5,
        _ => 8,
    }
}

/// Every puzzle has exactly one answer, so checking one is a plain comparison with the stored answer.
pub fn is_solved(solution: &str, sent: &str) -> bool {
    sent == solution
}

#[derive(Debug, PartialEq, Eq)]
pub struct Hint {
    pub cell: usize,
    pub value: String,
}

/// The next right move. `kind` is the puzzle's "kind". None when nothing is left, or the board
/// can't be read.
pub fn hint(kind: &str, solution: &str, state: &str) -> Option<Hint> {
    if kind == "causeway" {
        let right: Vec<&str> = solution.split(',').collect();
        let same = right
            .iter()
            .zip(state.split(','))
            .take_while(|(a, b)| **a == *b)
            .count();
        let cell = right.get(same)?.parse().ok()?;
        return Some(Hint {
            cell,
            value: right[..=same].join(","),
        });
    }
    if state.len() != solution.len() || !state.is_ascii() {
        return None;
    }
    let (s, t) = (solution.as_bytes(), state.as_bytes());
    // A wrong square is fixed before an empty one is filled.
    let cell = (0..s.len())
        .find(|&i| t[i] != b'.' && t[i] != s[i])
        .or_else(|| (0..s.len()).find(|&i| t[i] != s[i]))?;
    Some(Hint {
        cell,
        value: (s[cell] as char).to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn streak(text: &str) -> Streak {
        let p: Vec<&str> = text.split(',').collect();
        Streak {
            days: p[0].parse().unwrap(),
            best: p[1].parse().unwrap(),
            last: p[2].parse().ok(),
            freezes: p[3].parse().unwrap(),
        }
    }

    /// Lines made by the app's own rules. See the pack's tools/make-vectors.ts.
    #[test]
    fn matches_the_app() {
        let mut lines = 0;
        for line in include_str!("games_vectors.tsv").lines() {
            let f: Vec<&str> = line.split('\t').collect();
            match f[0] {
                "play" => assert_eq!(
                    streak(f[1]).play(f[2].parse().unwrap()),
                    streak(f[3]),
                    "{line}"
                ),
                "live" => {
                    let (s, day) = (streak(f[1]), f[2].parse().unwrap());
                    assert_eq!(
                        format!("{},{}", s.live_days(day), s.live_freezes(day)),
                        f[3],
                        "{line}"
                    );
                }
                "merge" => assert_eq!(
                    streak(f[1]).merge(streak(f[2]), f[3].parse().unwrap()),
                    streak(f[4]),
                    "{line}"
                ),
                "grant" => {
                    let kind = match f[1] {
                        "visit" => Grant::Visit,
                        "firstPuzzle" => Grant::FirstPuzzle,
                        "extraPuzzle" => Grant::ExtraPuzzle,
                        "weekStreak" => Grant::WeekStreak,
                        _ => Grant::MonthStreak,
                    };
                    assert_eq!(
                        grant(kind, f[2].parse().unwrap(), f[3].parse().unwrap(), &RATES)
                            .to_string(),
                        f[4],
                        "{line}"
                    );
                }
                "hint" => {
                    let h = hint(f[1], f[2], f[3])
                        .map_or("none".into(), |h| format!("{}={}", h.cell, h.value));
                    assert_eq!(h, f[4], "{line}");
                }
                other => panic!("unknown line {other}"),
            }
            lines += 1;
        }
        assert!(lines > 300, "only {lines} lines");
    }
}
