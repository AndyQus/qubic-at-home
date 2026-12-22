// Ein Pool-Adapter liefert die vom Pool BESTÄTIGTE Arbeit pro Gerät (Alias).
// Schnittstelle: async fetchWork({ epoch, aliases }) -> [{ alias, solutions }]
// Nur diese Zahlen zählen für Rangliste, Karte und Belohnungen, nie Werte aus der App.
import { demoAdapter } from './demo.js';
import { qubicLiAdapter } from './qubicli.js';

export function createPoolAdapter(name) {
  if (name === 'demo') return demoAdapter();
  if (name === 'qubicli') return qubicLiAdapter();
  throw new Error(`Unbekannter Pool-Adapter: ${name}`);
}
