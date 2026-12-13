import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import {
  ApiError,
  deleteSdrRecording,
  getSdrRecordings,
  postSdrCalibrate,
  postSdrPlayback,
  postSdrRecord,
  postSdrScanner,
  type SdrCalibration,
  type SdrCleanPart,
  type SdrDongle,
  type SdrGroupId,
  type SdrGroupsOn,
  type SdrRecordingFile,
  type SdrSettings,
  type SdrStatus,
} from '../api/client';
import type { Key, T } from '../i18n';
import { SDR_BANDS, SDR_GROUPS, SDR_LIMITS, SDR_MEMORY_MODES, tcpMbit, type SdrField, type SdrFieldError } from '../lib/rtlsdr';
import { Check } from './common';
import { Actions, Cell, Cells, Field, Group, Help, Message } from './layout';

/**
 * Le voci del secondo giro dell'SDR (beta), tutte spente di fabbrica: piu' chiavette e server rtl_tcp (Dispositivo), pulizia del segnale
 * (Modi e filtri), registrazione e riascolto (Audio e registrazione), taratura dei ppm, «ricevo con l'SDR, trasmetto con la radio», memorie
 * e scansione (Radio e sintonia).
 */

export interface ExtraProps {
  t: T;
  s: SdrSettings;
  set(change: Partial<SdrSettings>): void;
  errors: Partial<Record<SdrField, SdrFieldError>>;
  status: SdrStatus | undefined;
}

const GROUP_KEY: Record<SdrGroupId, Key> = { digital: 'rtl.group.digital', voice: 'rtl.group.voice', other: 'rtl.group.other' };

function num(value: string): number {
  return value.trim() === '' ? Number.NaN : Number(value);
}

function reasonOf(e: unknown): string {
  if (e instanceof ApiError) return e.detail ?? e.code;
  return e instanceof Error ? e.message : String(e);
}

function Err({ error, t }: { error?: SdrFieldError; t: T }) {
  if (!error) return null;
  return <span className="rtl-error">{t(error.key, error.vars)}</span>;
}

/** Il motivo di un rifiuto del motore in parole (il codice resta tra parentesi se non lo conosciamo). */
function refusal(t: T, e: unknown): string {
  const raw = reasonOf(e);
  const code = raw.split(':')[0]?.trim() ?? raw;
  const known = ['sdr_off', 'no_receiver', 'busy', 'playback', 'transmitting', 'rx_split', 'no_memories', 'not_found', 'in_use', 'bad_file', 'no_folder', 'no_input', 'no_samples'];
  return known.includes(code) ? t(`sdrb.why.${code}` as Key) : t('sdrb.why.other', { reason: raw });
}

/* ---------------------------------------------------------------- Dispositivo */

/** Server rtl_tcp: la chiavetta e' su un altro computer della rete. */
export function TcpGroup({ t, s, set, errors, status }: ExtraProps) {
  const r = s.rtl_tcp;
  const put = (change: Partial<SdrSettings['rtl_tcp']>) => set({ rtl_tcp: { ...r, ...change } });
  return (
    <Group title={t('sdrb.grp.tcp')}>
      <Cells min={14}>
        <Check label={t('sdrb.tcp.enable')} hint={t('tip.sdrb.tcp.enable')} checked={r.enabled} onChange={(on) => put({ enabled: on })} />
        <Field label={t('sdrb.tcp.host')} hint={t('tip.sdrb.tcp.host')} off={!r.enabled}>
          <input type="text" aria-label={t('sdrb.tcp.host')} maxLength={SDR_LIMITS.tcpHostMax} placeholder="192.168.1.20" value={r.host} onChange={(e) => put({ host: e.target.value })} />
        </Field>
        <Field label={t('sdrb.tcp.port')} hint={t('tip.sdrb.tcp.port')} off={!r.enabled}>
          <input type="number" aria-label={t('sdrb.tcp.port')} min={1} max={65535} step={1} value={Number.isFinite(r.port) ? r.port : ''} onChange={(e) => put({ port: num(e.target.value) })} />
        </Field>
        <Field label={t('sdrb.name')} hint={t('tip.sdrb.tcp.name')} off={!r.enabled}>
          <input type="text" aria-label={`${t('sdrb.grp.tcp')} · ${t('sdrb.name')}`} maxLength={SDR_LIMITS.nameMax} value={r.name} onChange={(e) => put({ name: e.target.value })} />
        </Field>
      </Cells>
      <Err error={errors.rtl_tcp} t={t} />
      <Message kind={r.enabled ? 'alert' : 'muted'}>{t('sdrb.tcp.warn')}</Message>
      <Message kind="muted">{t('sdrb.tcp.bw', { mbit: tcpMbit(s.sample_rate).toFixed(1) })}</Message>
      {r.enabled && status?.network ? <Message>{t('sdrb.tcp.state', { state: status.state === 'connected' ? t('sdrb.tcp.connected') : status.state === 'retrying' ? t('sdrb.tcp.retrying') : (status.message ?? status.state) })}</Message> : null}
      {r.enabled ? <Message kind="muted">{t('sdrb.tcp.test')}</Message> : null}
    </Group>
  );
}

/** Piu' chiavette insieme: ognuna con le sue bande; Aurora usa quella della banda in cui si trova. */
export function MultiGroup({ t, s, set, errors, status, dongles }: ExtraProps & { dongles: SdrDongle[] }) {
  const m = s.multi;
  const put = (change: Partial<SdrSettings['multi']>) => set({ multi: { ...m, ...change } });
  const setAssign = (i: number, change: Partial<SdrSettings['multi']['assignments'][number]>) => put({ assignments: m.assignments.map((a, j) => (j === i ? { ...a, ...change } : a)) });
  const taken = new Set(m.assignments.flatMap((a) => a.bands));
  const serials = dongles.filter((d) => d.serial).map((d) => d.serial ?? '');
  const free = serials.find((x) => !m.assignments.some((a) => a.serial === x)) ?? '';
  const receivers = status?.receivers ?? [];
  return (
    <Group title={t('sdrb.grp.multi')} span={3}>
      <Cells min={16}>
        <Check label={t('sdrb.multi.enable')} hint={t('tip.sdrb.multi.enable')} checked={m.enabled} onChange={(on) => put({ enabled: on })} />
      </Cells>
      {m.assignments.map((a, i) => {
        const live = receivers.find((r) => r.serial === a.serial);
        return (
          <div key={i} className="sdrb-assign">
            <Cells min={14}>
              <Field label={t('sdrb.multi.serial')} hint={t('tip.sdrb.multi.serial')}>
                <select aria-label={`${t('sdrb.multi.serial')} ${i + 1}`} value={a.serial} onChange={(e) => setAssign(i, { serial: e.target.value })}>
                  <option value="">—</option>
                  {a.serial && !serials.includes(a.serial) ? <option value={a.serial}>{a.serial}</option> : null}
                  {serials.map((x) => (
                    <option key={x} value={x}>
                      {(s.names[x] ? `${s.names[x]} · ` : '') + x}
                    </option>
                  ))}
                </select>
              </Field>
              <Cell label={t('sdrb.multi.state')}>
                {live ? `${live.current ? t('sdrb.multi.current') : t('sdrb.multi.ready')}${live.cpu_pct !== null ? ` · ${t('sdrb.cpu.value', { pct: live.cpu_pct.toFixed(0) })}` : ''}${live.message ? ` · ${live.message}` : ''}` : '—'}
              </Cell>
            </Cells>
            <div className="sdrb-bands" role="group" aria-label={`${t('sdrb.multi.bands')} ${i + 1}`}>
              <span className="muted">
                {t('sdrb.multi.bands')}
                <Help tip={t('tip.sdrb.multi.bands')} />
              </span>
              {SDR_BANDS.map((b) => {
                const mine = a.bands.includes(b);
                return (
                  <label key={b} className={`sdrb-band${!mine && taken.has(b) ? ' sx-field--off' : ''}`}>
                    <input type="checkbox" checked={mine} disabled={!mine && taken.has(b)} onChange={(e) => setAssign(i, { bands: e.target.checked ? [...a.bands, b] : a.bands.filter((x) => x !== b) })} />
                    {b}
                  </label>
                );
              })}
              <button type="button" className="glass chip" onClick={() => put({ assignments: m.assignments.filter((_, j) => j !== i) })}>
                {t('sdrb.multi.remove')}
              </button>
            </div>
          </div>
        );
      })}
      <Actions>
        <button type="button" className="glass chip" disabled={m.assignments.length >= SDR_LIMITS.multiMax} onClick={() => put({ assignments: [...m.assignments, { serial: free, bands: [] }] })}>
          {t('sdrb.multi.add')}
        </button>
      </Actions>
      <Err error={errors.multi} t={t} />
      {s.rtl_tcp.enabled ? <Message kind="alert">{t('sdrb.multi.tcpOff')}</Message> : null}
      <Message kind="muted">{t('sdrb.multi.cost')}</Message>
    </Group>
  );
}

/* ---------------------------------------------------------------- Modi e filtri */

function GroupsPick({ t, label, groups, onChange, noDigital = false }: { t: T; label: string; groups: SdrGroupsOn; onChange(g: SdrGroupsOn): void; noDigital?: boolean }) {
  return (
    <span className="sdrb-bands" role="group" aria-label={label}>
      {SDR_GROUPS.map((id) => (
        <label key={id} className={`sdrb-band${noDigital && id === 'digital' ? ' sx-field--off' : ''}`}>
          <input type="checkbox" aria-label={`${label} · ${t(GROUP_KEY[id])}`} checked={groups[id]} disabled={noDigital && id === 'digital' && !groups[id]} onChange={(e) => onChange({ ...groups, [id]: e.target.checked })} />
          {t(GROUP_KEY[id])}
        </label>
      ))}
    </span>
  );
}

function CleanRow({ t, label, tip, part, onChange, error }: { t: T; label: string; tip: string; part: SdrCleanPart; onChange(p: SdrCleanPart): void; error?: SdrFieldError }) {
  return (
    <>
      <Cells min={14}>
        <Check label={label} hint={tip} checked={part.enabled} onChange={(on) => onChange({ ...part, enabled: on })} />
        <Field label={t('sdrb.clean.level')} hint={t('tip.sdrb.clean.level')} off={!part.enabled}>
          <input type="range" min={0} max={100} step={1} disabled={!part.enabled} aria-label={`${label} · ${t('sdrb.clean.level')}`} value={Number.isFinite(part.level) ? part.level : 50} onChange={(e) => onChange({ ...part, level: num(e.target.value) })} />
          <span className="rtl-value">{Math.round(part.level)}%</span>
        </Field>
        <Cell label={t('sdrb.clean.groups')} hint={t('tip.sdrb.clean.groups')}>
          <GroupsPick t={t} label={label} groups={part.groups} onChange={(groups) => onChange({ ...part, groups })} />
        </Cell>
      </Cells>
      <Err error={error} t={t} />
    </>
  );
}

/** Pulizia del segnale: soppressore dei disturbi impulsivi, riduzione del fruscio, filtro notch (a mano o automatico). */
export function CleanGroup({ t, s, set, errors }: ExtraProps) {
  const c = s.clean;
  const n = c.notch;
  const putNotch = (change: Partial<SdrSettings['clean']['notch']>) => set({ clean: { ...c, notch: { ...n, ...change } } });
  return (
    <Group title={t('sdrb.grp.clean')} span={3}>
      <CleanRow t={t} label={t('sdrb.clean.nb')} tip={t('tip.sdrb.clean.nb')} part={c.nb} onChange={(nb) => set({ clean: { ...c, nb } })} error={errors['clean.nb']} />
      <CleanRow t={t} label={t('sdrb.clean.nr')} tip={t('tip.sdrb.clean.nr')} part={c.nr} onChange={(nr) => set({ clean: { ...c, nr } })} error={errors['clean.nr']} />
      <Cells min={14}>
        <Check label={t('sdrb.clean.notch')} hint={t('tip.sdrb.clean.notch')} checked={n.enabled} onChange={(on) => putNotch({ enabled: on })} />
        <Check label={t('sdrb.clean.auto')} hint={t('tip.sdrb.clean.auto')} checked={n.auto} onChange={(on) => putNotch(on ? { auto: true, groups: { ...n.groups, digital: false } } : { auto: false })} />
        <Field label={t('sdrb.clean.freq')} hint={t('tip.sdrb.clean.freq')} off={!n.enabled || n.auto}>
          <input type="number" aria-label={t('sdrb.clean.freq')} min={SDR_LIMITS.notchFreq[0]} max={SDR_LIMITS.notchFreq[1]} step={10} disabled={!n.enabled || n.auto} value={Number.isFinite(n.freq_hz) ? n.freq_hz : ''} onChange={(e) => putNotch({ freq_hz: num(e.target.value) })} />
        </Field>
        <Field label={t('sdrb.clean.width')} hint={t('tip.sdrb.clean.width')} off={!n.enabled || n.auto}>
          <input type="number" aria-label={t('sdrb.clean.width')} min={SDR_LIMITS.notchWidth[0]} max={SDR_LIMITS.notchWidth[1]} step={10} disabled={!n.enabled || n.auto} value={Number.isFinite(n.width_hz) ? n.width_hz : ''} onChange={(e) => putNotch({ width_hz: num(e.target.value) })} />
        </Field>
        <Field label={t('sdrb.clean.level')} hint={t('tip.sdrb.clean.level')} off={!n.enabled || !n.auto}>
          <input type="range" min={0} max={100} step={1} disabled={!n.enabled || !n.auto} aria-label={`${t('sdrb.clean.auto')} · ${t('sdrb.clean.level')}`} value={Number.isFinite(n.level) ? n.level : 50} onChange={(e) => putNotch({ level: num(e.target.value) })} />
          <span className="rtl-value">{Math.round(n.level)}%</span>
        </Field>
        <Cell label={t('sdrb.clean.groups')} hint={t('tip.sdrb.clean.groups')}>
          <GroupsPick t={t} label={t('sdrb.clean.notch')} groups={n.groups} noDigital={n.auto} onChange={(groups) => putNotch({ groups })} />
        </Cell>
      </Cells>
      <Err error={errors['clean.notch']} t={t} />
      <Message kind="muted">{t('sdrb.clean.note')}</Message>
    </Group>
  );
}

/* ---------------------------------------------------------------- Audio e registrazione */

function size(bytes: number): string {
  return bytes >= 1e9 ? `${(bytes / 1e9).toFixed(2)} GB` : `${(bytes / 1e6).toFixed(1)} MB`;
}

/** Registrazione dell'IQ o dell'audio, elenco dei file di Aurora con riascolto e cancellazione (con conferma). */
export function RecordingGroup({ t, s, set, errors, status }: ExtraProps) {
  const client = useQueryClient();
  const r = s.recording;
  const put = (change: Partial<SdrSettings['recording']>) => set({ recording: { ...r, ...change } });
  const [note, setNote] = useState<string | null>(null);
  const [confirm, setConfirm] = useState<string | null>(null);
  const files = useQuery({ queryKey: ['sdr-recordings'], queryFn: getSdrRecordings, retry: false, refetchInterval: status?.recording ? 3000 : false });
  const after = (st?: SdrStatus) => {
    if (st) client.setQueryData(['sdr-status'], st);
    void client.invalidateQueries({ queryKey: ['sdr-recordings'] });
  };
  const rec = useMutation({ mutationFn: ({ kind, run }: { kind: 'iq' | 'audio'; run: boolean }) => postSdrRecord(kind, run), onSuccess: (st) => { setNote(null); after(st); }, onError: (e) => setNote(refusal(t, e)) });
  const play = useMutation({ mutationFn: postSdrPlayback, onSuccess: (st) => { setNote(null); after(st); }, onError: (e) => setNote(refusal(t, e)) });
  const del = useMutation({ mutationFn: deleteSdrRecording, onSuccess: () => { setConfirm(null); setNote(null); after(); }, onError: (e) => setNote(refusal(t, e)) });
  const cur = status?.recording ?? null;
  const connected = status?.state === 'connected';
  const list: SdrRecordingFile[] = files.data ?? [];
  return (
    <Group title={t('sdrb.grp.recording')} span={3}>
      <Cells min={14}>
        <Field label={t('sdrb.rec.folder')} hint={t('tip.sdrb.rec.folder')} stack>
          <input type="text" aria-label={t('sdrb.rec.folder')} placeholder={t('sdrb.rec.folderDefault')} value={r.folder ?? ''} onChange={(e) => put({ folder: e.target.value.trim() === '' ? null : e.target.value })} />
        </Field>
        <Field label={t('sdrb.rec.format')} hint={t('tip.sdrb.rec.format')}>
          <select aria-label={t('sdrb.rec.format')} value={r.iq_format} onChange={(e) => put({ iq_format: e.target.value as 'cu8' | 'cf32' })}>
            <option value="cu8">cu8 (8 bit)</option>
            <option value="cf32">cf32 (32 bit float)</option>
          </select>
        </Field>
        <Field label={t('sdrb.rec.maxMb')} hint={t('tip.sdrb.rec.max')}>
          <input type="number" aria-label={t('sdrb.rec.maxMb')} min={SDR_LIMITS.recMb[0]} max={SDR_LIMITS.recMb[1]} step={1} value={Number.isFinite(r.max_mb) ? r.max_mb : ''} onChange={(e) => put({ max_mb: num(e.target.value) })} />
        </Field>
        <Field label={t('sdrb.rec.maxSec')} hint={t('tip.sdrb.rec.max')}>
          <input type="number" aria-label={t('sdrb.rec.maxSec')} min={SDR_LIMITS.recSeconds[0]} max={SDR_LIMITS.recSeconds[1]} step={1} value={Number.isFinite(r.max_seconds) ? r.max_seconds : ''} onChange={(e) => put({ max_seconds: num(e.target.value) })} />
        </Field>
      </Cells>
      <Err error={errors.recording} t={t} />
      <Message kind="muted">{t('sdrb.rec.size', { mb: ((s.sample_rate * (r.iq_format === 'cu8' ? 2 : 8) * 60) / 1e6).toFixed(0) })}</Message>
      <Actions>
        {(['iq', 'audio'] as const).map((kind) => {
          const running = cur?.kind === kind;
          return (
            <button key={kind} type="button" className="glass chip" disabled={rec.isPending || (!running && (!connected || !!status?.playback && kind === 'iq'))} onClick={() => rec.mutate({ kind, run: !running })}>
              {running ? t('sdrb.rec.stop') : t(kind === 'iq' ? 'sdrb.rec.iq' : 'sdrb.rec.audio')}
            </button>
          );
        })}
        <Help tip={t('tip.sdrb.rec.start')} />
      </Actions>
      {cur ? <Message>{t('sdrb.rec.running', { file: cur.file, size: size(cur.bytes), s: cur.seconds.toFixed(0) })}</Message> : null}
      {cur && cur.dropped > 0 ? <Message kind="alert">{t('sdrb.rec.dropped', { n: cur.dropped })}</Message> : null}
      {status?.recording_error ? <Message kind="alert">{t('sdrb.rec.error', { reason: status.recording_error })}</Message> : null}
      {status?.playback ? (
        <Message>
          {t('sdrb.rec.playing', { file: status.playback })}{' '}
          <button type="button" className="glass chip" onClick={() => play.mutate(null)}>
            {t('sdrb.rec.playStop')}
          </button>
        </Message>
      ) : null}
      <h4 className="sdrb-sub">
        {t('sdrb.rec.list')}
        <Help tip={t('tip.sdrb.rec.list')} />
      </h4>
      {files.isError ? <Message kind="alert">{refusal(t, files.error)}</Message> : null}
      {list.length === 0 && !files.isError ? <Message kind="muted">{t('sdrb.rec.none')}</Message> : null}
      {list.length > 0 ? (
        <ul className="rtl-dongles">
          {list.map((f) => (
            <li key={f.name} className="sdrb-dongle">
              <span>
                {f.name} · <span className="muted">{f.kind === 'iq' ? `IQ ${f.format}` : 'WAV'} · {(f.dial_hz / 1e6).toFixed(3)} MHz {f.mode} · {size(f.bytes)} · {f.seconds.toFixed(0)} s</span>
              </span>
              <span className="sdrb-row-actions">
                {f.kind === 'iq' ? (
                  <button type="button" className="glass chip" disabled={play.isPending || status?.playback === f.name || cur?.kind === 'iq'} onClick={() => play.mutate(f.name)}>
                    {t('sdrb.rec.play')}
                  </button>
                ) : null}
                {confirm === f.name ? (
                  <>
                    <span className="rtl-error">{t('sdrb.rec.confirm')}</span>
                    <button type="button" className="glass chip" onClick={() => del.mutate(f.name)}>
                      {t('sdrb.rec.yes')}
                    </button>
                    <button type="button" className="glass chip" onClick={() => setConfirm(null)}>
                      {t('sdrb.rec.no')}
                    </button>
                  </>
                ) : (
                  <button type="button" className="glass chip" disabled={status?.playback === f.name || cur?.file === f.name} onClick={() => setConfirm(f.name)}>
                    {t('sdrb.rec.delete')}
                  </button>
                )}
              </span>
            </li>
          ))}
        </ul>
      ) : null}
      {note ? <Message kind="alert">{note}</Message> : null}
    </Group>
  );
}

/* ---------------------------------------------------------------- Radio e sintonia */

/** Taratura guidata dei ppm: misura una portante nota, propone la correzione, la applica e la si puo' annullare. */
export function CalibrationGroup({ t, s, set, status }: ExtraProps) {
  const [refKhz, setRefKhz] = useState('10000');
  const [result, setResult] = useState<SdrCalibration | null>(null);
  const [undo, setUndo] = useState<number | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const measure = useMutation({
    mutationFn: (hz: number) => postSdrCalibrate(hz, 3),
    onSuccess: (r) => {
      setResult(r);
      setNote(null);
    },
    onError: (e) => {
      setResult(null);
      setNote(refusal(t, e));
    },
  });
  const hz = Math.round(num(refKhz) * 1000);
  const okRef = Number.isFinite(hz) && hz >= 100_000 && hz <= 1_766_000_000;
  return (
    <Group title={t('sdrb.grp.calib')}>
      <Message kind="muted">{t('sdrb.calib.how')}</Message>
      <Cells min={14}>
        <Field label={t('sdrb.calib.ref')} hint={t('tip.sdrb.calib.ref')}>
          <input type="number" aria-label={t('sdrb.calib.ref')} min={100} max={1_766_000} step={0.001} value={refKhz} onChange={(e) => setRefKhz(e.target.value)} />
          <span className="muted">kHz</span>
        </Field>
      </Cells>
      <Actions>
        <button type="button" className="glass chip" disabled={!okRef || measure.isPending || status?.state !== 'connected'} onClick={() => measure.mutate(hz)}>
          {measure.isPending ? t('sdrb.calib.running') : t('sdrb.calib.measure')}
        </button>
        <Help tip={t('tip.sdrb.calib.measure')} />
      </Actions>
      {result && result.found ? (
        <>
          <Message>{t('sdrb.calib.result', { err: result.error_ppm.toFixed(2), snr: result.snr_db.toFixed(0), ppm: result.suggested_ppm })}</Message>
          <Actions>
            <button
              type="button"
              className="glass chip"
              disabled={result.suggested_ppm === s.ppm}
              onClick={() => {
                setUndo(s.ppm);
                set({ ppm: result.suggested_ppm });
              }}
            >
              {t('sdrb.calib.apply', { ppm: result.suggested_ppm })}
            </button>
          </Actions>
        </>
      ) : null}
      {result && !result.found ? <Message kind="alert">{t('sdrb.calib.notFound')}</Message> : null}
      {undo !== null && undo !== s.ppm ? (
        <Actions>
          <button
            type="button"
            className="glass chip"
            onClick={() => {
              set({ ppm: undo });
              setUndo(null);
            }}
          >
            {t('sdrb.calib.undo', { ppm: undo })}
          </button>
        </Actions>
      ) : null}
      {note ? <Message kind="alert">{note}</Message> : null}
    </Group>
  );
}

/** Ricevo con l'SDR, trasmetto con la radio: l'SDR segue la radio (con uno spostamento), in trasmissione tace. */
export function SplitGroup({ t, s, set, errors, status }: ExtraProps) {
  const r = s.rx_split;
  const put = (change: Partial<SdrSettings['rx_split']>) => set({ rx_split: { ...r, ...change } });
  return (
    <Group title={t('sdrb.grp.split')}>
      <Cells min={14}>
        <Check label={t('sdrb.split.enable')} hint={t('tip.sdrb.split.enable')} checked={r.enabled} onChange={(on) => put({ enabled: on })} />
        <Field label={t('sdrb.split.shift')} hint={t('tip.sdrb.split.shift')} off={!r.enabled}>
          <input type="number" aria-label={t('sdrb.split.shift')} step={1} disabled={!r.enabled} value={Number.isFinite(r.shift_hz) ? r.shift_hz : ''} onChange={(e) => put({ shift_hz: num(e.target.value) })} />
          <span className="muted">Hz</span>
        </Field>
        <Check label={t('sdrb.split.mute')} hint={t('tip.sdrb.split.mute')} checked={r.mute_tx} onChange={(on) => put({ mute_tx: on })} />
      </Cells>
      <Err error={errors.rx_split} t={t} />
      <Message kind={r.enabled ? 'alert' : 'muted'}>{t('sdrb.split.warn')}</Message>
      <Message kind="muted">{t('sdrb.split.note')}</Message>
      {status?.tx_muted ? <Message>{t('sdrb.split.muted')}</Message> : null}
    </Group>
  );
}

/** Memorie (nome, frequenza, modo) e scansione con sosta e arresto sul segnale. */
export function MemoriesGroup({ t, s, set, errors, status }: ExtraProps) {
  const client = useQueryClient();
  const [note, setNote] = useState<string | null>(null);
  const act = useMutation({
    mutationFn: ({ action, index }: { action: 'start' | 'stop' | 'tune' | 'follow'; index?: number }) => postSdrScanner(action, index),
    onSuccess: (st) => {
      setNote(null);
      client.setQueryData(['sdr-status'], st);
    },
    onError: (e) => setNote(refusal(t, e)),
  });
  const mems = s.memories;
  const sc = s.scanner;
  const putMem = (i: number, change: Partial<SdrSettings['memories'][number]>) => set({ memories: mems.map((m, j) => (j === i ? { ...m, ...change } : m)) });
  const putScan = (change: Partial<SdrSettings['scanner']>) => set({ scanner: { ...sc, ...change } });
  const tuning = status?.tuning ?? 'station';
  const scanning = tuning === 'scan';
  const here = status && status.dial_hz > 0 ? status.dial_hz : 14_074_000;
  const blocked = s.rx_split.enabled || !!status?.playback;
  const modeNow = (status?.mode ?? '').toUpperCase();
  const hereMode = (SDR_MEMORY_MODES as readonly string[]).includes(modeNow) ? modeNow : 'USB';
  return (
    <Group title={t('sdrb.grp.memories')} span={3}>
      <Message kind="muted">{t(tuning === 'station' ? 'sdrb.mem.following' : scanning ? (status?.scan_on_signal ? 'sdrb.scan.signal' : 'sdrb.scan.on') : tuning === 'memory' ? 'sdrb.mem.onMemory' : 'sdrb.mem.other')}</Message>
      {mems.length === 0 ? <Message kind="muted">{t('sdrb.mem.none')}</Message> : null}
      {mems.map((m, i) => (
        <div key={i} className={`sdrb-assign${status?.memory === i && tuning !== 'station' ? ' sdrb-assign--on' : ''}`}>
          <Cells min={12}>
            <Field label={t('sdrb.name')}>
              <input type="text" aria-label={`${t('sdrb.name')} ${i + 1}`} maxLength={SDR_LIMITS.nameMax} value={m.name} onChange={(e) => putMem(i, { name: e.target.value })} />
            </Field>
            <Field label={t('sdrb.mem.freq')} hint={t('tip.sdrb.mem.freq')}>
              <input type="number" aria-label={`${t('sdrb.mem.freq')} ${i + 1}`} step={0.001} value={Number.isFinite(m.freq_hz) ? m.freq_hz / 1000 : ''} onChange={(e) => putMem(i, { freq_hz: Math.round(num(e.target.value) * 1000) })} />
              <span className="muted">kHz</span>
            </Field>
            <Field label={t('sdrb.mem.mode')}>
              <select aria-label={`${t('sdrb.mem.mode')} ${i + 1}`} value={m.mode.toUpperCase()} onChange={(e) => putMem(i, { mode: e.target.value })}>
                {SDR_MEMORY_MODES.map((x) => (
                  <option key={x} value={x}>
                    {x}
                  </option>
                ))}
              </select>
            </Field>
            <Cell>
              <span className="sdrb-row-actions">
                <button type="button" className="glass chip" disabled={blocked || act.isPending || status?.state !== 'connected'} onClick={() => act.mutate({ action: 'tune', index: i })}>
                  {t('sdrb.mem.tune')}
                </button>
                <button type="button" className="glass chip" disabled={scanning} onClick={() => set({ memories: mems.filter((_, j) => j !== i) })}>
                  {t('sdrb.multi.remove')}
                </button>
              </span>
            </Cell>
          </Cells>
        </div>
      ))}
      <Err error={errors.memories} t={t} />
      <Actions>
        <button type="button" className="glass chip" disabled={mems.length >= SDR_LIMITS.memoriesMax} onClick={() => set({ memories: [...mems, { name: '', freq_hz: here, mode: hereMode }] })}>
          {t('sdrb.mem.add')}
        </button>
        <button type="button" className="glass chip" disabled={tuning === 'station' || act.isPending} onClick={() => act.mutate({ action: 'follow' })}>
          {t('sdrb.mem.follow')}
        </button>
        <button type="button" className="glass chip" disabled={blocked || mems.length === 0 || act.isPending || (!scanning && status?.state !== 'connected')} onClick={() => act.mutate({ action: scanning ? 'stop' : 'start' })}>
          {scanning ? t('sdrb.scan.stop') : t('sdrb.scan.start')}
        </button>
        <Help tip={t('tip.sdrb.scan.start')} />
      </Actions>
      <Cells min={14}>
        <Field label={t('sdrb.scan.dwell')} hint={t('tip.sdrb.scan.dwell')}>
          <input type="number" aria-label={t('sdrb.scan.dwell')} min={SDR_LIMITS.scanDwellMs[0] / 1000} max={SDR_LIMITS.scanDwellMs[1] / 1000} step={0.5} value={Number.isFinite(sc.dwell_ms) ? sc.dwell_ms / 1000 : ''} onChange={(e) => putScan({ dwell_ms: Math.round(num(e.target.value) * 1000) })} />
          <span className="muted">s</span>
        </Field>
        <Check label={t('sdrb.scan.squelch')} hint={t('tip.sdrb.scan.squelch')} checked={sc.squelch_stop} onChange={(on) => putScan({ squelch_stop: on })} />
        <Field label={t('sdrb.squelch.level')} hint={t('tip.sdrb.scan.level')} off={!sc.squelch_stop}>
          <input type="range" min={SDR_LIMITS.squelchDb[0]} max={SDR_LIMITS.squelchDb[1]} step={1} disabled={!sc.squelch_stop} aria-label={`${t('sdrb.scan.squelch')} · ${t('sdrb.squelch.level')}`} value={Number.isFinite(sc.squelch_db) ? sc.squelch_db : -50} onChange={(e) => putScan({ squelch_db: num(e.target.value) })} />
          <span className="rtl-value">{t('rtl.level.value', { db: sc.squelch_db.toFixed(0) })}</span>
        </Field>
        <Field label={t('sdrb.scan.hold')} hint={t('tip.sdrb.scan.hold')} off={!sc.squelch_stop}>
          <input type="number" aria-label={t('sdrb.scan.hold')} min={0} max={SDR_LIMITS.scanHoldMs[1] / 1000} step={0.5} disabled={!sc.squelch_stop} value={Number.isFinite(sc.hold_ms) ? sc.hold_ms / 1000 : ''} onChange={(e) => putScan({ hold_ms: Math.round(num(e.target.value) * 1000) })} />
          <span className="muted">s</span>
        </Field>
        {status?.channel_dbfs !== null && status?.channel_dbfs !== undefined ? <Cell label={t('sdrb.scan.now')}>{t('rtl.level.value', { db: status.channel_dbfs.toFixed(0) })}</Cell> : null}
      </Cells>
      <Err error={errors.scanner} t={t} />
      {s.rx_split.enabled ? <Message kind="muted">{t('sdrb.scan.splitOff')}</Message> : null}
      <Message kind="muted">{t('sdrb.scan.note')}</Message>
      {note ? <Message kind="alert">{note}</Message> : null}
    </Group>
  );
}
