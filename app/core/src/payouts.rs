//! Protokoll der Eingänge auf der eigenen Adresse, mit Kurs in USD und EUR zum Zeitpunkt.
//! Erkennung: Die Qubic-RPC liefert die Summe aller jemals eingegangenen Beträge (incomingAmount).
//! Steigt sie, wird die Differenz als Eingang gespeichert. Hinweis: Das umfasst auch andere
//! Überweisungen an diese Adresse, nicht nur Pool-Auszahlungen.

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Payout {
    /// Unix-Sekunden (UTC), wann der Eingang erkannt wurde
    pub at: i64,
    /// Menge in QUBIC (ganze Einheiten)
    pub amount: u128,
    pub tick: u64,
    pub usd_per_qubic: Option<f64>,
    pub eur_per_qubic: Option<f64>,
    pub price_source: Option<String>,
    /// Kurs war beim Erkennen nicht verfügbar und muss nachgetragen werden
    pub price_missing: bool,
}

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct Ledger {
    pub address: Option<String>,
    /// zuletzt gesehene Summe aller Eingänge
    pub baseline: Option<u128>,
    pub entries: Vec<Payout>,
}

impl Ledger {
    pub fn load(dir: &Path) -> Ledger {
        std::fs::read_to_string(dir.join("payouts.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        let tmp = dir.join("payouts.json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(tmp, dir.join("payouts.json"))
    }

    /// Verarbeitet einen neuen Stand. Gibt die Menge eines neuen Eingangs zurück, falls es einen gab.
    /// Beim ersten Mal (oder nach Adresswechsel) wird nur der Ausgangsstand gemerkt.
    pub fn observe(&mut self, address: &str, incoming_total: u128) -> Option<u128> {
        if self.address.as_deref() != Some(address) {
            self.address = Some(address.to_string());
            self.baseline = Some(incoming_total);
            return None;
        }
        let base = self.baseline.unwrap_or(incoming_total);
        self.baseline = Some(incoming_total.max(base));
        (incoming_total > base).then(|| incoming_total - base)
    }

    pub fn year_total_eur(&self, year: i32) -> f64 {
        self.entries
            .iter()
            .filter(|e| chrono::DateTime::from_timestamp(e.at, 0).is_some_and(|d| d.format("%Y").to_string() == year.to_string()))
            .filter_map(|e| e.eur_per_qubic.map(|p| p * e.amount as f64))
            .sum()
    }

    /// CSV mit Semikolon (öffnet sich in deutschem Excel richtig), Dezimalpunkt.
    pub fn to_csv(&self) -> String {
        let mut out = String::from("datum_utc;menge_qubic;tick;kurs_usd;kurs_eur;wert_usd;wert_eur;kursquelle;kurs_fehlt\n");
        for e in &self.entries {
            let date = chrono::DateTime::from_timestamp(e.at, 0).map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string()).unwrap_or_default();
            let f = |v: Option<f64>| v.map(|x| format!("{x:.12}")).unwrap_or_default();
            let val = |p: Option<f64>| p.map(|x| format!("{:.4}", x * e.amount as f64)).unwrap_or_default();
            out.push_str(&format!(
                "{date};{};{};{};{};{};{};{};{}\n",
                e.amount, e.tick, f(e.usd_per_qubic), f(e.eur_per_qubic), val(e.usd_per_qubic), val(e.eur_per_qubic),
                e.price_source.clone().unwrap_or_default().replace(';', ","), if e.price_missing { "ja" } else { "nein" }
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_new_incoming_amounts() {
        let mut l = Ledger::default();
        let a = "A".repeat(60);
        assert_eq!(l.observe(&a, 1_000), None, "erster Stand ist nur Ausgangswert");
        assert_eq!(l.observe(&a, 1_000), None);
        assert_eq!(l.observe(&a, 1_500), Some(500));
        assert_eq!(l.observe(&a, 1_400), None, "kleiner werdende Summe wird ignoriert");
        let b = "B".repeat(60);
        assert_eq!(l.observe(&b, 9_999), None, "neue Adresse beginnt neu");
    }

    #[test]
    fn csv_has_header_and_values() {
        let l = Ledger {
            address: None,
            baseline: None,
            entries: vec![Payout { at: 1_797_600_000, amount: 4_000_000, tick: 1, usd_per_qubic: Some(2.5e-7), eur_per_qubic: Some(2.3e-7), price_source: Some("report.qubic.tools; EZB".into()), price_missing: false }],
        };
        let csv = l.to_csv();
        assert!(csv.starts_with("datum_utc;"));
        assert!(csv.contains(";1.0000;"), "Wert in USD = 4.000.000 × 2,5e-7 = 1,00");
        assert!(csv.contains("report.qubic.tools, EZB"), "Semikolon in der Quelle wird ersetzt");
    }
}
