//! Zählt die Lösungen dieses PCs je Epoche.
//! Der qli-Client meldet nur einen Zähler seit seinem eigenen Start („SOLS: a/b (R:c)“, neuere Clients „SHARES: a/b (R:c)“), der bei jedem
//! Neustart wieder bei null beginnt. Hier wird daraus eine Summe für die ganze Epoche, die auch
//! Neustarts von Miner und App übersteht (Datei `epoch_tally.json` im Datenordner).

use serde::{Deserialize, Serialize};
use std::path::Path;

const FILE: &str = "epoch_tally.json";

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct EpochTally {
    /// Epoche, zu der die Zahlen gehören (None = noch unbekannt)
    pub epoch: Option<u32>,
    /// Lösungen in dieser Epoche (erste Zahl aus „SOLS: a/b“)
    pub solutions: u64,
    /// Abgelehnte Lösungen in dieser Epoche („R:c“)
    pub rejected: u64,
    /// Sekunden, in denen dieser PC in dieser Epoche wirklich gerechnet hat (Warten auf Arbeit vom Pool zählt nicht)
    pub seconds: u64,
}

impl EpochTally {
    pub fn load(dir: &Path) -> Self {
        std::fs::read_to_string(dir.join(FILE)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) {
        let _ = std::fs::write(dir.join(FILE), serde_json::to_vec_pretty(self).unwrap_or_default());
    }

    /// Stellt auf `epoch` um, wenn sie neuer ist (dann beginnt die Zählung von vorn).
    /// Ältere Angaben werden ignoriert. Ergebnis: true, wenn `epoch` jetzt die aktuelle Epoche ist.
    pub fn switch(&mut self, epoch: u32) -> bool {
        match self.epoch {
            Some(e) if e == epoch => true,
            Some(e) if e > epoch => false,
            _ => {
                *self = EpochTally { epoch: Some(epoch), ..Default::default() };
                true
            }
        }
    }

    /// Rechenzeit gutschreiben (nur wenn die Epoche bekannt ist).
    pub fn add_seconds(&mut self, s: u64) {
        if self.epoch.is_some() {
            self.seconds += s;
        }
    }
}

const DAY_FILE: &str = "day_tally.json";

/// Laufzeit des Miners an einem Tag (Ortszeit) und davon die Zeit, in der er wirklich gerechnet hat. Der Rest ist
/// Warten auf Arbeit vom Pool. Pausen zählen in keiner der beiden Zahlen.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct DayTally {
    /// Tag, z. B. "2026-12-24"
    pub date: String,
    pub running_seconds: u64,
    pub working_seconds: u64,
}

impl DayTally {
    pub fn load(dir: &Path) -> Self {
        std::fs::read_to_string(dir.join(DAY_FILE)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) {
        let _ = std::fs::write(dir.join(DAY_FILE), serde_json::to_vec_pretty(self).unwrap_or_default());
    }

    /// Schreibt `seconds` gut; ein neuer Tag beginnt bei null.
    pub fn add(&mut self, today: &str, running: bool, working: bool, seconds: u64) {
        if self.date != today {
            *self = DayTally { date: today.to_string(), ..Default::default() };
        }
        if running {
            self.running_seconds += seconds;
            if working {
                self.working_seconds += seconds;
            }
        }
    }
}

/// Merkt sich je Miner-Lauf den letzten Zählerstand und schreibt nur den Zuwachs gut.
#[derive(Default)]
pub struct RunCounter {
    last: Option<[u32; 3]>,
}

impl RunCounter {
    /// Neue Zeile mit Zählerstand `sols` (und, falls in der Zeile, der Epoche).
    /// `fallback_epoch` gilt, wenn die Zeile keine Epoche nennt. Ergebnis: true, wenn sich die Summe geändert hat.
    pub fn observe(&mut self, tally: &mut EpochTally, epoch: Option<u32>, sols: [u32; 3]) -> bool {
        let prev = self.last.replace(sols);
        let Some(e) = epoch.or(tally.epoch) else { return false };
        if !tally.switch(e) {
            return false; // Zeile gehört zu einer älteren Epoche
        }
        // Ein kleinerer Stand als zuvor heißt: Der Client hat seinen Zähler neu begonnen.
        let delta = |i: usize| match prev {
            Some(p) if sols[i] >= p[i] => sols[i] - p[i],
            _ => sols[i],
        } as u64;
        let (s, r) = (delta(0), delta(2));
        tally.solutions += s;
        tally.rejected += r;
        s > 0 || r > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_up_across_miner_restarts() {
        let mut t = EpochTally::default();
        let mut run = RunCounter::default();
        run.observe(&mut t, Some(244), [1, 1, 0]);
        run.observe(&mut t, Some(244), [1, 1, 0]); // gleicher Stand: nichts dazu
        run.observe(&mut t, Some(244), [3, 4, 1]);
        assert_eq!((t.solutions, t.rejected), (3, 1));
        // Neuer Miner-Lauf beginnt wieder bei null
        let mut run = RunCounter::default();
        run.observe(&mut t, Some(244), [2, 2, 0]);
        assert_eq!((t.epoch, t.solutions, t.rejected), (Some(244), 5, 1));
    }

    #[test]
    fn counter_reset_inside_a_run_is_recognised() {
        let mut t = EpochTally::default();
        let mut run = RunCounter::default();
        run.observe(&mut t, Some(244), [5, 5, 0]);
        run.observe(&mut t, Some(244), [1, 1, 0]);
        assert_eq!(t.solutions, 6);
    }

    #[test]
    fn new_epoch_starts_from_zero_and_old_lines_are_ignored() {
        let mut t = EpochTally { epoch: Some(244), solutions: 9, rejected: 1, seconds: 3600 };
        let mut run = RunCounter::default();
        run.observe(&mut t, Some(245), [1, 1, 0]);
        assert_eq!(t, EpochTally { epoch: Some(245), solutions: 1, rejected: 0, seconds: 0 });
        run.observe(&mut t, Some(244), [2, 2, 0]);
        assert_eq!(t.solutions, 1);
    }

    #[test]
    fn without_epoch_in_line_the_known_epoch_is_used() {
        let mut t = EpochTally::default();
        let mut run = RunCounter::default();
        assert!(!run.observe(&mut t, None, [1, 1, 0])); // Epoche noch unbekannt: nicht zählbar
        t.switch(244);
        run.observe(&mut t, None, [3, 3, 0]);
        assert_eq!(t.solutions, 2);
    }

    #[test]
    fn seconds_only_with_known_epoch() {
        let mut t = EpochTally::default();
        t.add_seconds(5);
        assert_eq!(t.seconds, 0);
        t.switch(244);
        t.add_seconds(5);
        assert_eq!(t.seconds, 5);
    }

    #[test]
    fn day_counts_running_and_working_time() {
        let mut d = DayTally::default();
        d.add("2026-12-24", true, false, 60);
        d.add("2026-12-24", true, true, 30);
        d.add("2026-12-24", false, false, 500); // Pause
        assert_eq!(d, DayTally { date: "2026-12-24".into(), running_seconds: 90, working_seconds: 30 });
        d.add("2026-12-25", true, true, 5);
        assert_eq!(d, DayTally { date: "2026-12-25".into(), running_seconds: 5, working_seconds: 5 });
    }

    #[test]
    fn survives_saving() {
        let dir = std::env::temp_dir().join(format!("ah-tally-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let d = DayTally { date: "2026-12-24".into(), running_seconds: 90, working_seconds: 30 };
        d.save(&dir);
        assert_eq!(DayTally::load(&dir), d);
        let t = EpochTally { epoch: Some(244), solutions: 7, rejected: 0, seconds: 120 };
        t.save(&dir);
        assert_eq!(EpochTally::load(&dir), t);
    }
}
