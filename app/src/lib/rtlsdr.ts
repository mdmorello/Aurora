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
  attackMs: [1, 500],
  releaseMs: [20, 10_000],
  cwPitch: [300, 1200],
  cwWidth: [100, 1500],
  squelchDb: [-100, 0],
  nameMax: 40,
  namesMax: 16,
  fixedGainMin: -20,
  fixedGainMax: 40,
  bandLowMax: 3000,
  bandHighMax: 6000,
  bandMinWidth: 200,
} as const;

export const SDR_GROUPS: readonly SdrGroupId[] = ['digital', 'voice', 'other'];

/** Le frequenze di campionamento ammesse (multipli di 240 kHz nei limiti del pilota); sopra 2,4 Msps molte chiavette perdono campioni. */
export const SDR_SAMPLE_RATES = [960_000, 1_440_000, 1_920_000, 2_400_000, 2_880_000] as const;
export const SDR_SAFE_RATE_MAX = 2_400_000;
export const SDR_DEEMPHASIS = [0, 50, 75] as const;

/** Lo spostamento piu' grande ammesso (Hz) con questa frequenza di campionamento, come nel motore. */
export function offsetLimitHz(rate: number, wideFm: boolean): number {
  const margin = wideFm ? 110_000 : 20_000;
  return Math.max(0, Math.min(SDR_LIMITS.offsetKhz * 1000, Math.floor(rate / 2) - margin));
}

/** Le sezioni della voce SDR (beta) delle Impostazioni: una pagina ciascuna. */
export type SdrSection = 'activation' | 'device' | 'reception' | 'modes' | 'audio' | 'tuning';

/** «Ripristina valori di base» di una sezione: tornano solo le voci di quella sezione (l'interruttore generale resta com'e'). */
export function resetSection(s: SdrSettings, d: SdrSettings, section: SdrSection): SdrSettings {
  const copy = <T,>(v: T): T => JSON.parse(JSON.stringify(v)) as T;
  switch (section) {
    case 'activation':
      return { ...s, autostart: d.autostart };
    case 'device':
      return { ...s, serial: d.serial, names: copy(d.names), sample_rate: d.sample_rate, direct_sampling: d.direct_sampling, bias_tee: d.bias_tee };
    case 'reception':
      return { ...s, gain_db: d.gain_db, digital_gain_db: d.digital_gain_db, agc_times: copy(d.agc_times) };
    case 'modes':
      return { ...s, groups: copy(d.groups), cw: copy(d.cw), squelch: copy(d.squelch), fm: copy(d.fm) };
    case 'audio':
      return { ...s, monitor: copy(d.monitor) };
    case 'tuning':
      return { ...s, ppm: d.ppm, offset_hz: d.offset_hz };
  }
}

/** Un errore di una voce: la chiave del testo e i suoi valori. */
export interface SdrFieldError {
  key: Key;
  vars?: Record<string, string | number>;
}

export type SdrField = 'gain_db' | 'ppm' | 'offset_hz' | 'digital_gain_db' | `groups.${SdrGroupId}` | 'names' | 'agc_times' | 'cw' | 'squelch' | 'monitor';

const range = (min: number, max: number): SdrFieldError => ({ key: 'rtl.err.range', vars: { min, max } });

/** Controlla i valori come il motore; vuoto = tutto a posto. */
export function validateSdr(s: SdrSettings): Partial<Record<SdrField, SdrFieldError>> {
  const out: Partial<Record<SdrField, SdrFieldError>> = {};
  const L = SDR_LIMITS;
  if (s.gain_db !== null && !(Number.isFinite(s.gain_db) && s.gain_db >= 0 && s.gain_db <= L.gainMax)) out.gain_db = range(0, L.gainMax);
  if (!(Number.isInteger(s.ppm) && Math.abs(s.ppm) <= L.ppm)) out.ppm = range(-L.ppm, L.ppm);
  const offMax = offsetLimitHz(s.sample_rate ?? 2_400_000, s.fm?.wide ?? false);
  if (!(Number.isInteger(s.offset_hz) && Math.abs(s.offset_hz) <= offMax)) out.offset_hz = range(-Math.floor(offMax / 1000), Math.floor(offMax / 1000));
  const inRange = (v: number, [lo, hi]: readonly [number, number]) => Number.isFinite(v) && v >= lo && v <= hi;
  if (s.agc_times) {
    for (const t of [s.agc_times.slow, s.agc_times.fast]) {
      if (!inRange(t.attack_ms, L.attackMs) || !inRange(t.release_ms, L.releaseMs) || t.release_ms < t.attack_ms) out.agc_times = { key: 'sdrb.err.agcTimes' };
    }
  }
  if (s.cw) {
    const c = s.cw;
    const ok = Number.isInteger(c.pitch_hz) && Number.isInteger(c.width_hz) && inRange(c.pitch_hz, L.cwPitch) && inRange(c.width_hz, L.cwWidth) && c.pitch_hz >= Math.floor(c.width_hz / 2) + 50;
    if (!ok) out.cw = { key: 'sdrb.err.cw' };
  }
  if (s.squelch && !inRange(s.squelch.level_db, L.squelchDb)) out.squelch = range(L.squelchDb[0], L.squelchDb[1]);
  if (s.monitor && !inRange(s.monitor.level, [0, 1])) out.monitor = range(0, 100);
  if (s.names && (Object.keys(s.names).length > L.namesMax || Object.values(s.names).some((n) => n.length > L.nameMax || [...n].some((ch) => ch.charCodeAt(0) < 32)))) out.names = { key: 'sdrb.err.name', vars: { max: L.nameMax } };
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
