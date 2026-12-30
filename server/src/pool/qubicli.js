// Adapter für den qubic.li-Pool.
// OFFEN: qubic.li hat eine öffentliche Leistungsansicht pro Qubic-ID
// (https://app.qubic.li/public), aber keine dokumentierte Schnittstelle pro Alias.
// Sobald qubic.li eine Schnittstelle nennt, wird sie hier eingetragen.
// Bis dahin liefert der Adapter nichts, statt Zahlen zu raten.
export function qubicLiAdapter() {
  let warned = false;
  return {
    name: 'qubicli',
    demo: false,
    ready: false, // liefert noch keine Daten: Webseite und App zeigen dann einen Hinweis statt Zahlen
    async fetchWork() {
      if (!warned) {
        console.warn('[pool] qubic.li: Schnittstelle pro Alias noch nicht bekannt – bei qubic.li anfragen.');
        warned = true;
      }
      return [];
    },
  };
}
