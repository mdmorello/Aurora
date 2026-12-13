import type { SdrDongle, SdrGroupId, SdrSettings } from '../api/client';
import type { Key } from '../i18n';

/**
 * Regole della pagina Chiavetta RTL-SDR: gli stessi limiti che il motore controlla (`remote-api/src/sdr_api.rs`), cosi' un valore sbagliato
 * si vede subito accanto alla voce e non parte nessun salvataggio.
 */
export const SDR_LIMITS = {
  gainMax: 49.6,
  ppm: 200,
  offsetKhz: 1000,
  fixedGainMin: -20,
  fixedGainMax: 40,
  bandLowMax: 3000,
  bandHighMax: 6000,
  bandMinWidth: 200,
} as const;

export const SDR_GROUPS: readonly SdrGroupId[] = ['digital', 'voice', 'other'];

/** Un errore di una voce: la chiave del testo e i suoi valori. */
export interface SdrFieldError {
  key: Key;
  vars?: Record<string, string | number>;
}

export type SdrField = 'gain_db' | 'ppm' | 'offset_hz' | 'digital_gain_db' | `groups.${SdrGroupId}`;

const range = (min: number, max: number): SdrFieldError => ({ key: 'rtl.err.range', vars: { min, max } });

/** Controlla i valori come il motore; vuoto = tutto a posto. */
export function validateSdr(s: SdrSettings): Partial<Record<SdrField, SdrFieldError>> {
  const out: Partial<Record<SdrField, SdrFieldError>> = {};
  const L = SDR_LIMITS;
  if (s.gain_db !== null && !(Number.isFinite(s.gain_db) && s.gain_db >= 0 && s.gain_db <= L.gainMax)) out.gain_db = range(0, L.gainMax);
  if (!(Number.isInteger(s.ppm) && Math.abs(s.ppm) <= L.ppm)) out.ppm = range(-L.ppm, L.ppm);
  if (!(Number.isInteger(s.offset_hz) && Math.abs(s.offset_hz) <= L.offsetKhz * 1000)) out.offset_hz = range(-L.offsetKhz, L.offsetKhz);
  if (!(Number.isFinite(s.digital_gain_db) && s.digital_gain_db >= L.fixedGainMin && s.digital_gain_db <= L.fixedGainMax)) out.digital_gain_db = range(L.fixedGainMin, L.fixedGainMax);
  for (const id of SDR_GROUPS) {
    const g = s.groups[id];
    const ok = Number.isInteger(g.low_hz) && Number.isInteger(g.high_hz) && g.low_hz >= 0 && g.low_hz <= L.bandLowMax && g.high_hz <= L.bandHighMax && g.high_hz >= g.low_hz + L.bandMinWidth;
    if (!ok) out[`groups.${id}`] = { key: 'rtl.err.band' };
  }
  return out;
}

/** Il giudizio sul livello, come quello del motore: `low` (alza il guadagno), `good`, `high` (abbassalo). */
export function levelZone(dbfs: number, clipped: number): 'low' | 'good' | 'high' {
  if (clipped > 0.001 || dbfs > -8) return 'high';
  if (dbfs < -40) return 'low';
  return 'good';
}

/** Dove sta il livello sulla barra (0-100 %), da -60 a 0 dBFS. */
export function levelPercent(dbfs: number): number {
  return Math.max(0, Math.min(100, ((dbfs + 60) / 60) * 100));
}

/** Gruppi, AGC e guadagno fisso tornano quelli di base; il resto (guadagno, ppm, bias-T, chiavetta, spostamento) resta com'e'. */
export function resetModeGroups(s: SdrSettings, defaults: SdrSettings): SdrSettings {
  return { ...s, digital_gain_db: defaults.digital_gain_db, groups: structuredCloneGroups(defaults.groups) };
}

function structuredCloneGroups(g: SdrSettings['groups']): SdrSettings['groups'] {
  return { digital: { ...g.digital }, voice: { ...g.voice }, other: { ...g.other } };
}

/** I numeri di serie usati da piu' di una chiavetta collegata: con quelli la scelta per numero di serie non le distingue. */
export function duplicateSerials(dongles: readonly SdrDongle[]): string[] {
  const seen = new Map<string, number>();
  for (const d of dongles) if (d.serial) seen.set(d.serial, (seen.get(d.serial) ?? 0) + 1);
  return [...seen].filter(([, n]) => n > 1).map(([s]) => s);
}
