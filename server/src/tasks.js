// Welche Aufgabe rechnet das Netzwerk gerade? Die App zeigt nur, was hier steht.
// Ändert Qubic die Aufgabe, wird nur diese Datei angepasst (neuer Eintrag in TASKS),
// die Apps brauchen kein Update.
//
// Datenquelle: report.qubic.tools (/v1/mining und /v1/btc), live von einem Qubic-Node gelesen.

const TASKS = {
  'btc-direction': {
    title_de: 'Bitcoin-Richtung, Stunde für Stunde',
    title_en: 'Bitcoin direction, hour by hour',
    explain_de:
      'Die Miner bauen kleine neuronale Netze, die die Richtung des Bitcoin-Kurses vorhersagen: steigt er in der nächsten Stunde oder fällt er? ' +
      'Ein Netz wird angenommen, wenn es weniger Fehler macht als sein Vorgänger (Ameisenkolonie). Bewertet wird über ein Jahr Stundenwerte; die echten Kurse liefert das Preis-Oracle von Qubic. ' +
      'Jeder Computor tippt mit seinem besten Netz vor jeder Stunde; das Netzwerk zählt die Treffer selbst.',
    explain_en:
      'Miners build small neural networks that predict the direction of the Bitcoin price: will it rise or fall in the next hour? ' +
      'A network is accepted if it makes fewer errors than its parent (ant colony). It is graded over one year of hourly values; Qubic\'s price oracle supplies the real prices. ' +
      'Each computor submits a call with its best network before every hour; the network counts the hits itself.',
  },
};

const dir = (c) => (c === 1 ? 'up' : c === 0 ? 'down' : null);

// Wandelt die Rohdaten von report.qubic.tools in eine einfache, sprachunabhängige Form.
export function normalizeTask(mining, btc) {
  const isBtc = !!mining?.prediction && mining?.task?.source === 'live-feed';
  const type = isBtc ? 'btc-direction' : 'unknown';
  const meta = TASKS[type];
  const t = mining?.task ?? {};
  const c = mining?.colony ?? {};
  // Stundennummer -> Uhrzeit (UTC): base_at gehört zu base_hour
  const startsAt = (h) => (Number.isFinite(t.base_at) && Number.isFinite(t.base_hour) ? t.base_at + (h - t.base_hour) * 3600 : null);
  const callOf = (x) => (x ? { hour: x.hour, startsAt: startsAt(x.hour), direction: dir(x.call), madeAt: x.made_at } : null);
  return {
    type,
    known: !!meta,
    title: meta ? { de: meta.title_de, en: meta.title_en } : { de: 'Aktuelle Aufgabe des Netzwerks', en: 'Current network task' },
    explain: meta ? { de: meta.explain_de, en: meta.explain_en } : { de: 'Für diese Aufgabe gibt es noch keine Beschreibung.', en: 'No description for this task yet.' },
    epoch: mining?.epoch?.epoch ?? null,
    // Netzwerk insgesamt: die App stellt diese Werte neben die Zahlen des eigenen PCs.
    network: {
      solutions: Number.isFinite(c.solution_count) ? c.solution_count : null,
      perMinute: Number.isFinite(c.delta_per_min) ? c.delta_per_min : null,
    },
    // Weitere Kennzahlen. "key" erlaubt der App, Werte zu erkennen, die sie schon im Vergleich zeigt;
    // "hint" ist die Erklärung hinter dem Info-Symbol der Kachel.
    highlights: [
      { key: 'solutions', label: { de: 'Angenommene Netze (Epoche)', en: 'Accepted networks (epoch)' }, value: c.solution_count ?? null },
      { key: 'per_minute', label: { de: 'Neue Netze pro Minute', en: 'New networks per minute' }, value: c.delta_per_min ?? null },
      { key: 'threshold', label: { de: 'Höchstens Fehler (von 8.760)', en: 'Max. errors (of 8,760)' }, value: c.threshold ?? null,
        hint: {
          de: 'Ein Netz wird über 8.760 Stundenwerte bewertet (ein Jahr). Tippt es öfter falsch als diese Grenze, nimmt das Netzwerk es nicht an. Je niedriger die Zahl, desto besser sind die Netze schon.',
          en: 'A network is graded over 8,760 hourly values (one year). If it calls wrong more often than this limit, the network rejects it. The lower the number, the better the networks already are.',
        } },
      { key: 'live_hours', label: { de: 'Live-Stunden dieser Epoche', en: 'Live hours this epoch' }, value: t.shift_limit != null ? `${t.shift_limit} / ${t.shift_cap ?? 168}` : null,
        hint: {
          de: 'Wie viele echte, neue Bitcoin-Stunden in dieser Epoche schon in die Bewertung eingeflossen sind. Eine Epoche hat 168 Stunden (eine Woche).',
          en: 'How many real, new Bitcoin hours have already gone into grading this epoch. An epoch has 168 hours (one week).',
        } },
    ],
    colonyCall: isBtc && btc?.call ? { running: callOf(btc.call.running), next: callOf(btc.call.upcoming ?? btc.call) } : null,
    verified: t.hash_verified === true,
    source: 'report.qubic.tools',
  };
}
