import { createPublicKey, verify, randomBytes } from 'node:crypto';

// Ed25519-Schlüssel werden als base64url-Rohschlüssel (32 Byte, JWK "x") übertragen.
export function publicKeyFromX(x) {
  if (typeof x !== 'string' || !/^[A-Za-z0-9_-]{43}$/.test(x)) return null;
  try {
    return createPublicKey({ key: { kty: 'OKP', crv: 'Ed25519', x }, format: 'jwk' });
  } catch {
    return null;
  }
}

export function verifySignature(x, message, signatureB64) {
  const key = publicKeyFromX(x);
  if (!key || typeof signatureB64 !== 'string') return false;
  try {
    return verify(null, Buffer.from(message), key, Buffer.from(signatureB64, 'base64'));
  } catch {
    return false;
  }
}

// Was ein Gerät signiert: Methode, Pfad, Zeitstempel und der unveränderte Text der Anfrage.
export const requestMessage = (method, path, ts, body) => `${method}\n${path}\n${ts}\n${body}`;

const ALPHABET = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789'; // ohne leicht verwechselbare Zeichen
export function randomCode(len) {
  const bytes = randomBytes(len);
  let out = '';
  for (const b of bytes) out += ALPHABET[b % ALPHABET.length];
  return out;
}
