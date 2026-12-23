//! Aufteilen der Kerne auf mehrere Empfänger.
//!
//! Jeder Empfänger bekommt einen eigenen qli-Client mit fester Kernzahl; alle rechnen gleichzeitig. So muss der Miner
//! nie für einen Wechsel des Empfängers neu starten (nach jedem Neustart wartet er Minuten bis Stunden, bis der Pool
//! ihm wieder Arbeit gibt). Auch wer den PC nur kurz anschaltet, rechnet sofort für alle Empfänger.
//!
//! Reihenfolge beim Verteilen der freigegebenen Kerne:
//! 1. Entwickler (`dev_cores`, ab 6 freigegebenen Kernen ab Werk 1 Kern, abschaltbar),
//! 2. weitere Empfänger (`alloc`, höchstens 2) mit ihrer Kernzahl,
//! 3. der Rest an den beim Einrichten gewählten Empfänger (meist ich selbst).
//!
//! Reichen die Kerne nicht (z. B. auf einem Rechner mit weniger Kernen als dieser PC), werden zuerst die weiteren
//! Empfänger von hinten gekürzt; der Entwickler-Kern bleibt, solange überhaupt ein Kern frei ist.
//!
//! Die Grafikkarte lässt sich nicht aufteilen: Sie rechnet fest für einen gewählten Empfänger (`gpu_target`).

use serde::{Deserialize, Serialize};

/// Schlüssel des Entwickler-Anteils
pub const DEV_KEY: &str = "developer";
/// Höchstens so viele weitere Empfänger neben dem gewählten (ich + 2 Projekte)
pub const MAX_EXTRA: usize = 2;
/// Ab so vielen freigegebenen Kernen ist der Entwickler-Kern ab Werk an
pub const DEV_AUTO_MIN_THREADS: u32 = 6;
/// Länge des Projekt-Kürzels im Protokoll
pub const SHORT_LEN: usize = 5;
/// Höchstens so viele Miner für die Kerne gleichzeitig (gewählter Empfänger, 2 weitere, Entwickler)
pub const MAX_CPU_SLOTS: usize = MAX_EXTRA + 2;

/// Ein weiterer Empfänger mit fester Kernzahl: `target` ist "self" (eigene Adresse) oder die ID eines Projekts.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CoreShare {
    pub target: String,
    pub cores: u32,
}

/// Aufteilung im alten Format (Prozent der Rechenzeit, bis Version 0.1.x). Wird nur noch gelesen, um alte
/// Einstellungen zu übernehmen, und für ältere App-Versionen auf anderen Rechnern mitgeschrieben.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Share {
    pub target: String,
    pub percent: u32,
}

/// Prüft die weiteren Empfänger: höchstens 2, keiner doppelt, nicht der gewählte Empfänger, nicht der Entwickler,
/// "self" nur mit eigener Adresse, jeder mindestens 1 Kern.
pub fn valid_alloc(alloc: &[CoreShare], primary: Option<&str>, has_address: bool) -> bool {
    if alloc.len() > MAX_EXTRA {
        return false;
    }
    let mut seen = std::collections::BTreeSet::new();
    alloc.iter().all(|a| {
        a.cores >= 1
            && !a.target.is_empty()
            && a.target != DEV_KEY
            && Some(a.target.as_str()) != primary
            && (a.target != "self" || has_address)
            && seen.insert(a.target.as_str())
    })
}

/// Kürzt die weiteren Empfänger so, dass Entwickler und weitere Empfänger zusammen höchstens `threads` Kerne haben.
/// Gekürzt wird von hinten; ein Empfänger mit 0 Kernen fällt weg.
pub fn fit_alloc(alloc: &mut Vec<CoreShare>, dev_cores: u32, threads: u32) {
    let mut free = threads.saturating_sub(dev_cores.min(threads));
    let mut out = Vec::new();
    for a in alloc.drain(..) {
        let c = a.cores.min(free);
        free -= c;
        if c > 0 {
            out.push(CoreShare { target: a.target, cores: c });
        }
    }
    *alloc = out;
}

/// Wie viele Kerne jeder Empfänger bekommt, in fester Reihenfolge: gewählter Empfänger, weitere, Entwickler.
/// Empfänger ohne Kern fehlen. `threads` = gerade freigegebene Kerne (0: Kerne ruhen).
pub fn allocate(threads: u32, primary: &str, alloc: &[CoreShare], dev_cores: u32) -> Vec<(String, u32)> {
    let dev = dev_cores.min(threads);
    let mut extra = alloc.to_vec();
    fit_alloc(&mut extra, dev, threads);
    let used: u32 = dev + extra.iter().map(|a| a.cores).sum::<u32>();
    let mut out = Vec::new();
    if threads > used {
        out.push((primary.to_string(), threads - used));
    }
    out.extend(extra.into_iter().map(|a| (a.target, a.cores)));
    if dev > 0 {
        out.push((DEV_KEY.to_string(), dev));
    }
    out
}

/// Prozente aus Kernen, im alten Format (für ältere App-Versionen auf anderen Rechnern). Jeder Teil hat dort
/// mindestens 10 %, zusammen genau 100 % und höchstens 3 Empfänger; der Entwickler-Anteil steht nicht darin.
pub fn legacy_shares(primary: &str, alloc: &[CoreShare], threads: u32, dev_cores: u32) -> Vec<Share> {
    let parts: Vec<(String, u32)> = allocate(threads.max(1), primary, alloc, dev_cores).into_iter().filter(|(k, _)| k != DEV_KEY).collect();
    let total: u32 = parts.iter().map(|p| p.1).sum();
    if parts.len() <= 1 || total == 0 {
        return vec![Share { target: primary.to_string(), percent: 100 }];
    }
    let mut v: Vec<Share> = parts.iter().map(|(k, c)| Share { target: k.clone(), percent: (c * 100 / total).max(10) }).collect();
    // Rundung und Mindestwert ausgleichen: Differenz beim größten Teil
    let sum: i64 = v.iter().map(|s| s.percent as i64).sum();
    if let Some(big) = v.iter_mut().max_by_key(|s| s.percent) {
        big.percent = (big.percent as i64 + 100 - sum).max(10) as u32;
    }
    v
}

/// Kerne aus Prozenten (alte Einstellungen bis 0.1.x): der gewählte Empfänger bekommt den Rest, jeder weitere
/// mindestens 1 Kern, solange Kerne frei sind.
pub fn from_legacy(shares: &[Share], primary: Option<&str>, threads: u32, dev_cores: u32) -> Vec<CoreShare> {
    let free = threads.saturating_sub(dev_cores);
    let mut alloc: Vec<CoreShare> = shares
        .iter()
        .filter(|s| Some(s.target.as_str()) != primary && s.target != DEV_KEY)
        .take(MAX_EXTRA)
        .map(|s| CoreShare { target: s.target.clone(), cores: ((free * s.percent + 50) / 100).max(1) })
        .collect();
    // Der gewählte Empfänger soll nicht leer ausgehen, wenn er vorher einen Anteil hatte
    let primary_had = shares.iter().any(|s| Some(s.target.as_str()) == primary);
    let limit = if primary_had && free > alloc.len() as u32 { free - 1 } else { free };
    fit_alloc(&mut alloc, 0, limit);
    alloc
}

/// Kürzel, die die App selbst vergibt (für mich, Entwickler); ein Projekt darf sie nicht tragen
pub const RESERVED_SHORTS: [&str; 4] = ["ICH", "YOU", "ENT", "DEV"];

/// Kürzel eines Projekts fürs Protokoll. Vorrang hat das feste Kürzel aus der signierten Projektliste (`short`,
/// 1–5 Großbuchstaben oder Ziffern), wenn es gültig, nicht reserviert und noch frei ist. Sonst wird es aus dem Namen
/// gebildet (siehe `short_name`).
pub fn project_short(fixed: Option<&str>, name: &str, taken: &[String]) -> String {
    if let Some(f) = fixed {
        let ok = (1..=SHORT_LEN).contains(&f.len()) && f.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
        if ok && !RESERVED_SHORTS.contains(&f) && !taken.iter().any(|t| t == f) {
            return f.to_string();
        }
    }
    short_name(name, taken)
}

/// Kurzname eines Projekts fürs Protokoll: bis zu fünf Buchstaben oder Ziffern, groß. Ist das Kürzel schon vergeben
/// (zwei Projekte mit gleichem Anfang), ersetzt eine Ziffer das letzte Zeichen: `SOLAR`, `SOLA2`.
pub fn short_name(name: &str, taken: &[String]) -> String {
    let base: String = name.chars().filter(|c| c.is_alphanumeric()).take(SHORT_LEN).collect::<String>().to_uppercase();
    let base = if base.is_empty() { "PRJ".to_string() } else { base };
    if !taken.contains(&base) {
        return base;
    }
    let stem: String = base.chars().take(base.chars().count().saturating_sub(1).max(1)).collect();
    (2..10).map(|n| format!("{stem}{n}")).find(|c| !taken.contains(c)).unwrap_or(base)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cs(t: &str, c: u32) -> CoreShare {
        CoreShare { target: t.into(), cores: c }
    }

    #[test]
    fn rules_for_alloc() {
        assert!(valid_alloc(&[], Some("self"), true));
        assert!(valid_alloc(&[cs("a", 2), cs("b", 1)], Some("self"), true));
        assert!(!valid_alloc(&[cs("a", 1), cs("b", 1), cs("c", 1)], Some("self"), true), "höchstens 2 weitere");
        assert!(!valid_alloc(&[cs("a", 1), cs("a", 1)], Some("self"), true), "doppelt");
        assert!(!valid_alloc(&[cs("self", 1)], Some("self"), true), "nicht der gewählte Empfänger");
        assert!(!valid_alloc(&[cs("self", 1)], Some("p"), false), "self nur mit Adresse");
        assert!(valid_alloc(&[cs("self", 1)], Some("p"), true));
        assert!(!valid_alloc(&[cs(DEV_KEY, 1)], Some("self"), true));
        assert!(!valid_alloc(&[cs("a", 0)], Some("self"), true));
    }

    #[test]
    fn developer_first_then_projects_then_rest_to_me() {
        let alloc = [cs("a", 2), cs("b", 2)];
        assert_eq!(allocate(12, "self", &alloc, 1), vec![("self".into(), 7), ("a".into(), 2), ("b".into(), 2), (DEV_KEY.into(), 1)]);
        // alles an Projekte vergeben: ich bekomme nichts, der Entwickler-Kern bleibt
        assert_eq!(allocate(5, "self", &[cs("a", 3), cs("b", 1)], 1), vec![("a".into(), 3), ("b".into(), 1), (DEV_KEY.into(), 1)]);
        // zu wenig Kerne (z. B. kleiner Server): Projekte von hinten gekürzt
        assert_eq!(allocate(3, "self", &alloc, 1), vec![("a".into(), 2), (DEV_KEY.into(), 1)]);
        assert_eq!(allocate(1, "self", &alloc, 1), vec![(DEV_KEY.into(), 1)]);
        assert!(allocate(0, "self", &alloc, 1).is_empty(), "Kerne ruhen");
        assert_eq!(allocate(4, "self", &[], 0), vec![("self".into(), 4)]);
    }

    #[test]
    fn legacy_percentages_both_ways() {
        let old = [Share { target: "self".into(), percent: 70 }, Share { target: "p".into(), percent: 30 }];
        let alloc = from_legacy(&old, Some("self"), 10, 1);
        assert_eq!(alloc, vec![cs("p", 3)], "30 % von 9 Kernen");
        assert_eq!(from_legacy(&[Share { target: "self".into(), percent: 100 }], Some("self"), 8, 0), vec![]);
        // Projekt mit 90 %: ich behalte trotzdem einen Kern
        let old = [Share { target: "self".into(), percent: 10 }, Share { target: "p".into(), percent: 90 }];
        assert_eq!(from_legacy(&old, Some("self"), 4, 0), vec![cs("p", 3)]);

        let back = legacy_shares("self", &[cs("p", 3)], 10, 1);
        assert_eq!(back.iter().map(|s| s.percent).sum::<u32>(), 100);
        assert_eq!(back[1], Share { target: "p".into(), percent: 33 });
        let small = legacy_shares("self", &[cs("p", 1)], 16, 1);
        assert!(small.iter().all(|s| s.percent >= 10) && small.iter().map(|s| s.percent).sum::<u32>() == 100);
        assert_eq!(legacy_shares("self", &[], 8, 1), vec![Share { target: "self".into(), percent: 100 }]);
    }

    #[test]
    fn short_names_are_five_letters_and_unique() {
        assert_eq!(short_name("Solaris", &[]), "SOLAR");
        assert_eq!(short_name("Solar Lab", &["SOLAR".into()]), "SOLA2");
        assert_eq!(short_name("Nexus", &[]), "NEXUS");
        assert_eq!(short_name("Qubic Core", &[]), "QUBIC");
        assert_eq!(short_name("Q", &[]), "Q");
        assert_eq!(short_name("Q", &["Q".into()]), "Q2");
        assert_eq!(short_name("  ", &[]), "PRJ");
        assert_eq!(short_name("ä-Team", &[]), "ÄTEAM");
    }

    #[test]
    fn fixed_short_from_project_list_wins() {
        assert_eq!(project_short(Some("CORE"), "Qubic Core-Entwicklerteam", &[]), "CORE");
        assert_eq!(project_short(Some("CHURC"), "Qubic Church", &["CORE".into()]), "CHURC");
        // ohne, ungültig, reserviert oder schon vergeben: aus dem Namen
        assert_eq!(project_short(None, "Qubic Church", &[]), "QUBIC");
        assert_eq!(project_short(Some("core"), "Qubic Church", &[]), "QUBIC");
        assert_eq!(project_short(Some("TOOLONG"), "Qubic Church", &[]), "QUBIC");
        assert_eq!(project_short(Some("ICH"), "Qubic Church", &[]), "QUBIC");
        assert_eq!(project_short(Some("CORE"), "Qubic Church", &["CORE".into()]), "QUBIC");
    }
}
