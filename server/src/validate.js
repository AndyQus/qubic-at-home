// Eingaben prüfen. Alles, was von außen kommt, ist erst einmal verdächtig.

// Eine öffentliche Qubic-Identität besteht aus 60 Großbuchstaben A–Z.
export const isQubicId = (s) => typeof s === 'string' && /^[A-Z]{60}$/.test(s);

// Ein Seed besteht aus 55 Kleinbuchstaben. Wer so etwas schickt, hat sich vertan:
// Wir lehnen es ab und speichern es nirgends.
export const looksLikeSeed = (s) => typeof s === 'string' && /^[a-z]{55}$/.test(s.trim());

export const cleanText = (s, min, max) => {
  if (typeof s !== 'string') return null;
  const t = s.normalize('NFC').trim().replace(/\s+/g, ' ');
  if (t.length < min || t.length > max) return null;
  // Buchstaben aller Sprachen, Ziffern, Leerzeichen und wenige Zeichen
  return /^[\p{L}\p{N} ._\-@]+$/u.test(t) ? t : null;
};

// Land als ISO-3166-Code aus zwei Großbuchstaben (z. B. DE, AT, US)
export const isCountry = (s) => typeof s === 'string' && /^[A-Z]{2}$/.test(s);

export const isLat = (n) => typeof n === 'number' && Number.isFinite(n) && n >= -90 && n <= 90;
export const isLon = (n) => typeof n === 'number' && Number.isFinite(n) && n >= -180 && n <= 180;

// Standort nur grob (eine Nachkommastelle, etwa 10 km), damit niemand die Wohnung findet.
export const coarse = (n) => Math.round(n * 10) / 10;
