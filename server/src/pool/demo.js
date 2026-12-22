import { createHash } from 'node:crypto';

// NUR FÜR DEN TEST ZU HAUSE: erzeugt erfundene, aber gleichbleibende Zahlen für
// alle angemeldeten Geräte, damit Rangliste und Karte etwas zeigen.
// Jede Antwort der API trägt dann "demo": true.
export function demoAdapter() {
  return {
    name: 'demo',
    demo: true,
    async fetchWork({ epoch, aliases }) {
      const hour = Math.floor(Date.now() / 3_600_000);
      return aliases.map((alias) => {
        const h = createHash('sha256').update(`${alias}:${epoch}`).digest();
        const perHour = 2 + (h[0] % 20);
        const hoursIntoEpoch = hour % 168;
        return { alias, solutions: perHour * (hoursIntoEpoch + 1) };
      });
    },
  };
}
