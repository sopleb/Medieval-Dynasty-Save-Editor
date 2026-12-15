import type { SaveSource } from './api/types';

export const fmt = (n: number) => Number(n).toLocaleString('en-US');

export function when(ms: number) {
  if (!ms) return '—';
  return new Date(ms).toLocaleString('en-GB', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
}

export function ago(ms: number) {
  const s = Math.max(0, (Date.now() - ms) / 1000);
  if (s < 60) return 'just now';
  if (s < 3600) return `${Math.floor(s / 60)} min ago`;
  if (s < 86400) return `${Math.floor(s / 3600)} h ago`;
  const d = Math.floor(s / 86400);
  return `${d} day${d === 1 ? '' : 's'} ago`;
}

export function bytes(n: number) {
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
  return `${(n / 1024 / 1024).toFixed(2)} MB`;
}

export const SOURCE_LABEL: Record<SaveSource, string> = {
  local: 'Local',
  proton: 'Proton',
  manual: 'Opened manually'
};

/** `IronAxe` → `Iron axe`, `Potion_Heal1` → `Potion heal 1` (same rule as the backend). */
export function pretty(id: string) {
  let out = '';
  let prev = '';
  for (const c of id) {
    if (c === '_') {
      out += ' ';
      prev = ' ';
      continue;
    }
    const upper = c !== c.toLowerCase();
    const digit = c >= '0' && c <= '9';
    const pLower = prev !== '' && prev !== ' ' && prev === prev.toLowerCase() && prev !== prev.toUpperCase();
    const pDigit = prev >= '0' && prev <= '9';
    if (prev && prev !== ' ' && ((upper && pLower) || (digit && !pDigit))) out += ' ';
    out += out === '' ? c : c.toLowerCase();
    prev = c;
  }
  return out;
}

/** Stored units per item, as the backend's `unit_of`: coins are kept in tenths. */
export const unitOf = (id: string) => (id.trim() === 'Coin' ? 10 : 1);

export function clamp(v: number, lo: number, hi: number) {
  return Math.min(hi, Math.max(lo, v));
}

export const SEASONS = ['Spring', 'Summer', 'Autumn', 'Winter'];
