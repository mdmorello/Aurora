import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { ApiError, getSdrSettings, getSdrStatus, postSdrTest, putSdrSettings, type SdrAgc, type SdrCheck, type SdrGroupId, type SdrSettings, type SdrSettingsResult, type SdrStatus, type SdrTestReport } from '../api/client';
import { useT, type Key, type T } from '../i18n';
import { isWindowsOs, useEngineOs } from '../i18n/os';
import { selectSettingsTab } from '../lib/settingsWindow';
import { duplicateSerials, levelPercent, levelZone, resetModeGroups, SDR_GROUPS, SDR_LIMITS, validateSdr, type SdrField, type SdrFieldError } from '../lib/rtlsdr';
import { Check } from './common';
import { Actions, Cell, Cells, Field, Group, Help, Message, Page } from './layout';
import { sdrStatusText } from './SdrStatusLine';
import { useAutosave } from './useAutosave';

const AGC_KEY: Record<SdrAgc, Key> = { off: 'rtl.agc.off', slow: 'rtl.agc.slow', fast: 'rtl.agc.fast' };
const GROUP_KEY: Record<SdrGroupId, Key> = { digital: 'rtl.group.digital', voice: 'rtl.group.voice', other: 'rtl.group.other' };
const CHECK_KEY: Record<SdrCheck, Key> = { ok: 'rtl.check.ok', failed: 'rtl.check.failed', skipped: 'rtl.check.skipped' };
/** Guadagno di partenza quando si spegne l'automatico. */
const START_GAIN_DB = 30;

/** Un numero scritto in una casella: vuoto o non valido diventa NaN (e la voce si segna sbagliata). */
function num(value: string): number {
  return value.trim() === '' ? Number.NaN : Number(value);
}

function same(a: SdrSettings, b: SdrSettings): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
}

function FieldError({ error, t }: { error?: SdrFieldError; t: T }) {
  if (!error) return null;
  return <span className="rtl-error">{t(error.key, error.vars)}</span>;
}

/** La barra del livello all'ingresso della chiavetta, con il giudizio (debole, buono, troppo forte). */
function LevelMeter({ status, t }: { status: SdrStatus | undefined; t: T }) {
  const db = status?.level_dbfs;
  if (db === undefined || db === null) return <span className="muted">{t('rtl.level.none')}</span>;
  const clipped = status?.clipped ?? 0;
  const zone = levelZone(db, clipped);
  const pct = levelPercent(db);
  return (
    <span className="rtl-level">
      <span className={`rtl-meter rtl-meter--${zone}`} role="meter" aria-label={t('rtl.level')} aria-valuemin={-60} aria-valuemax={0} aria-valuenow={Math.round(db)} aria-valuetext={t(`rtl.level.${zone}`)}>
        <span className="rtl-meter-fill" style={{ width: `${pct}%` }} />
      </span>
      <span className="rtl-level-text">
        {t('rtl.level.value', { db: db.toFixed(1) })} · <strong className={`rtl-zone rtl-zone--${zone}`}>{t(`rtl.level.${zone}`)}</strong>
        {clipped > 0 ? ` · ${t('rtl.level.clipped', { pct: (clipped * 100).toFixed(2) })}` : ''}
      </span>
    </span>
  );
}

/** L'esito della prova, un passo per riga, con la spiegazione del primo passo fallito. */
function TestResult({ report, windows, t }: { report: SdrTestReport; windows: boolean; t: T }) {
  const steps: Array<[Key, SdrCheck]> = [
    ['rtl.test.found', report.found],
    ['rtl.test.opened', report.opened],
    ['rtl.test.samples', report.samples],
    ['rtl.test.level', report.level],
  ];
  let why: Key | null = null;
  if (report.found === 'failed') why = 'rtl.test.why.found';
  else if (report.opened === 'failed') why = windows ? 'rtl.test.why.opened' : 'rtl.test.why.opened.linux';
  else if (report.samples === 'failed') why = 'rtl.test.why.samples';
  else if (report.level === 'failed' && report.level_hint) why = `rtl.level.${report.level_hint}` as Key;
  const allGood = steps.every(([, c]) => c === 'ok');
  return (
    <div className="rtl-test" aria-live="polite">
      <ul className="rtl-steps">
        {steps.map(([key, check]) => (
          <li key={key} className={`rtl-step rtl-step--${check}`}>
            <span className="rtl-step-mark" aria-hidden="true">{check === 'ok' ? '✓' : check === 'failed' ? '✗' : '–'}</span>
            <span>{t(key)}</span>
            <span className="rtl-step-value">
              {key === 'rtl.test.level' && report.level_dbfs !== null ? `${t('rtl.level.value', { db: report.level_dbfs.toFixed(1) })} · ` : ''}
              {t(CHECK_KEY[check])}
            </span>
          </li>
        ))}
      </ul>
      {allGood ? <Message>{t('rtl.test.done', { device: report.device ?? 'RTL-SDR', rate: ((report.rate ?? 0) / 1e6).toFixed(2) })}</Message> : null}
      {why ? <Message kind="alert">{t(why)}</Message> : null}
      {report.message && !allGood ? <p className="muted rtl-detail">{t('rtl.test.detail', { message: report.message })}</p> : null}
      {report.found === 'ok' ? <p className="muted rtl-detail">{t(report.live ? 'rtl.test.live' : 'rtl.test.probe')}</p> : null}
    </div>
  );
}

/**
 * Impostazioni › Stazione › Chiavetta RTL-SDR: stato e livello in cima (aggiornati ogni secondo), scelta della chiavetta, guadagno, ppm,
 * bias-T, spostamento, AGC e banda per gruppo di modi, prova passo per passo e i passi per il driver. Si salva da sola mezzo secondo dopo
 * l'ultima modifica (solo con valori giusti) e il motore applica subito: niente pulsante Salva. Il telefono non la vede (le Impostazioni
 * si cambiano solo dal PC).
 */
export function RtlSdrTab() {
  const t = useT();
  const client = useQueryClient();
  const windows = isWindowsOs(useEngineOs((s) => s.os));
  const doc = useQuery({ queryKey: ['sdr-settings'], queryFn: getSdrSettings, retry: false });
  const status = useQuery({ queryKey: ['sdr-status'], queryFn: getSdrStatus, retry: false, refetchInterval: 1000 });
  const [draft, setDraft] = useState<SdrSettings | null>(null);
  const [note, setNote] = useState<{ kind: 'note' | 'alert'; text: string } | null>(null);
  const [report, setReport] = useState<SdrTestReport | null>(null);

  const saved = doc.data?.settings;
  const save = useMutation({
    mutationFn: putSdrSettings,
    onSuccess: (r: SdrSettingsResult, sent: SdrSettings) => {
      client.setQueryData(['sdr-settings'], { settings: r.settings, defaults: doc.data?.defaults ?? r.settings });
      // si toglie la bozza solo se nel frattempo non e' cambiata ancora
      setDraft((d) => (d && same(d, sent) ? null : d));
      setNote({ kind: 'note', text: t(r.applied.reopened ? 'rtl.saved.reopened' : r.applied.live ? 'rtl.saved' : 'rtl.saved.off') });
      void client.invalidateQueries({ queryKey: ['sdr-status'] });
    },
    onError: (e) => {
      const reason = e instanceof ApiError ? (e.detail ?? e.code) : e instanceof Error ? e.message : String(e);
      setNote({ kind: 'alert', text: t('rtl.err.save', { reason }) });
    },
  });
  const [testError, setTestError] = useState('');
  const test = useMutation({
    mutationFn: postSdrTest,
    onSuccess: (r) => {
      setTestError('');
      setReport(r);
    },
    onError: (e) => {
      setReport(null);
      const reason = e instanceof ApiError ? (e.detail ?? e.code) : e instanceof Error ? e.message : String(e);
      setTestError(t('rtl.test.error', { reason }));
    },
  });

  const current = draft ?? saved ?? null;
  const errors = current ? validateSdr(current) : {};
  const valid = Object.keys(errors).length === 0;
  const pending = draft !== null && saved !== undefined && !same(draft, saved);
  useAutosave(valid ? draft : null, pending, (v) => save.mutate(v), (v) => save.mutate(v), 500);

  if (doc.isError) {
    const missing = doc.error instanceof ApiError && doc.error.status === 404;
    return <p className="notice">{t(missing ? 'rtl.unavailable' : 'set.loadError')}</p>;
  }
  if (!current || !doc.data) return <p className="muted">{t('set.loading')}</p>;
  const defaults = doc.data.defaults;
  const set = (change: Partial<SdrSettings>) => {
    setNote(null);
    setDraft({ ...current, ...change });
  };
  const setGroup = (id: SdrGroupId, change: Partial<SdrSettings['groups'][SdrGroupId]>) => set({ groups: { ...current.groups, [id]: { ...current.groups[id], ...change } } });
  const err = (f: SdrField) => errors[f];
  const st = status.data;
  const dongles = st?.dongles ?? [];
  const dupes = duplicateSerials(dongles);
  const chosenMissing = current.serial !== null && !dongles.some((d) => d.serial === current.serial);
  const auto = current.gain_db === null;

  return (
    <Page className="rtl-page">
      <Group title={t('rtl.grp.status')} span={3}>
        {st ? <Message kind={st.state === 'connected' ? 'note' : st.state === 'off' ? 'muted' : 'alert'}>{sdrStatusText(st, t)}</Message> : null}
        {st?.state === 'off' ? (
          <p className="rtl-off">
            {t('rtl.notInput')}{' '}
            <button type="button" className="glass chip" onClick={() => selectSettingsTab('audio')}>
              {t('rtl.openAudio')}
            </button>
          </p>
        ) : null}
        <Cells min={18}>
          <Cell label={t('rtl.tuned')} hint={t('tip.rtl.tuned')}>
            {st && st.dial_hz > 0 ? t('rtl.tuned.value', { freq: (st.dial_hz / 1e6).toFixed(3), mode: (st.mode ?? '').toUpperCase() }) : '—'}
          </Cell>
          <Cell label={t('rtl.branch')} hint={st?.branch ? t(`rtl.branch.${st.branch}.help` as Key) : undefined}>
            {st?.branch ? t(`aud.sdr.branch.${st.branch}` as Key) : '—'}
          </Cell>
          <Cell label={t('rtl.level')} hint={t('tip.rtl.level')} wide>
            <LevelMeter status={st} t={t} />
          </Cell>
        </Cells>
        {st?.branch ? <p className="muted rtl-detail">{t(`rtl.branch.${st.branch}.help` as Key)}</p> : null}
        <Message kind="muted">{t('rtl.limits')}</Message>
      </Group>

      <Group title={t('rtl.grp.dongle')}>
        <Cells min={16}>
          <Field label={t('rtl.dongle')} hint={t('tip.rtl.dongle')} stack>
            <select aria-label={t('rtl.dongle')} value={current.serial ?? ''} onChange={(e) => set({ serial: e.target.value === '' ? null : e.target.value })}>
              <option value="">{t('rtl.dongle.first')}</option>
              {current.serial !== null && chosenMissing ? <option value={current.serial}>{t('rtl.dongle.serial', { serial: current.serial })}</option> : null}
              {dongles
                .filter((d) => d.serial)
                .map((d) => (
                  <option key={`${d.index}-${d.serial}`} value={d.serial ?? ''}>
                    {d.name} · {t('rtl.dongle.serial', { serial: d.serial ?? '' })}
                  </option>
                ))}
            </select>
          </Field>
        </Cells>
        {dongles.length === 0 ? <Message kind="muted">{t('rtl.dongle.none')}</Message> : (
          <ul className="rtl-dongles">
            {dongles.map((d) => (
              <li key={`${d.index}-${d.name}`}>
                {d.name} · <span className="muted">{d.serial ? t('rtl.dongle.serial', { serial: d.serial }) : t('rtl.dongle.noSerial')}</span>
              </li>
            ))}
          </ul>
        )}
        {chosenMissing && current.serial ? <Message kind="alert">{t('rtl.dongle.missing', { serial: current.serial })}</Message> : null}
        {dupes.map((s) => (
          <Message key={s} kind="alert">
            {t('rtl.dongle.sameSerial', { serial: s })}
          </Message>
        ))}
      </Group>

      <Group title={t('rtl.grp.gain')} span={2}>
        <Cells min={17}>
          <Check label={t('rtl.gain.auto')} hint={t('tip.rtl.gain.auto')} checked={auto} onChange={(on) => set({ gain_db: on ? null : START_GAIN_DB })} />
          <Field label={t('rtl.gain')} hint={t('tip.rtl.gain')} off={auto}>
            <input
              type="range"
              min={0}
              max={SDR_LIMITS.gainMax}
              step={0.1}
              disabled={auto}
              aria-label={t('rtl.gain')}
              value={current.gain_db ?? START_GAIN_DB}
              aria-valuetext={auto ? t('rtl.gain.auto') : t('rtl.gain.value', { db: (current.gain_db ?? 0).toFixed(1) })}
              onChange={(e) => set({ gain_db: num(e.target.value) })}
            />
            <span className="rtl-value">{auto ? '—' : t('rtl.gain.value', { db: (current.gain_db ?? 0).toFixed(1) })}</span>
            <FieldError error={err('gain_db')} t={t} />
          </Field>
          <Field label={t('rtl.ppm')} hint={t('tip.rtl.ppm')}>
            <input type="number" aria-label={t('rtl.ppm')} min={-SDR_LIMITS.ppm} max={SDR_LIMITS.ppm} step={1} value={Number.isFinite(current.ppm) ? current.ppm : ''} aria-invalid={!!err('ppm')} onChange={(e) => set({ ppm: num(e.target.value) })} />
            <FieldError error={err('ppm')} t={t} />
          </Field>
          <Field label={t('rtl.offset')} hint={t('tip.rtl.offset')}>
            <input
              type="number"
              aria-label={t('rtl.offset')}
              min={-SDR_LIMITS.offsetKhz}
              max={SDR_LIMITS.offsetKhz}
              step={1}
              value={Number.isFinite(current.offset_hz) ? current.offset_hz / 1000 : ''}
              aria-invalid={!!err('offset_hz')}
              onChange={(e) => set({ offset_hz: Math.round(num(e.target.value) * 1000) })}
            />
            <FieldError error={err('offset_hz')} t={t} />
          </Field>
          <Check label={t('rtl.bias')} hint={t('tip.rtl.bias')} checked={current.bias_tee} onChange={(on) => set({ bias_tee: on })} />
        </Cells>
        <Message kind={current.bias_tee ? 'alert' : 'muted'}>{t('rtl.bias.warn')}</Message>
      </Group>

      <Group title={t('rtl.grp.modes')} span={3}>
        <Cells min={18}>
          <Field label={t('rtl.fixedGain')} hint={t('tip.rtl.fixedGain')}>
            <input
              type="range"
              min={SDR_LIMITS.fixedGainMin}
              max={SDR_LIMITS.fixedGainMax}
              step={0.5}
              aria-label={t('rtl.fixedGain')}
              value={Number.isFinite(current.digital_gain_db) ? current.digital_gain_db : 0}
              aria-valuetext={t('rtl.gain.value', { db: current.digital_gain_db.toFixed(1) })}
              onChange={(e) => set({ digital_gain_db: num(e.target.value) })}
            />
            <span className="rtl-value">{t('rtl.gain.value', { db: current.digital_gain_db.toFixed(1) })}</span>
            <FieldError error={err('digital_gain_db')} t={t} />
          </Field>
        </Cells>
        <div className="rtl-groups" role="table" aria-label={t('rtl.grp.modes')}>
          <div className="rtl-groups-row rtl-groups-head" role="row">
            <span role="columnheader" />
            <span role="columnheader">
              {t('rtl.agc')}
              <Help tip={t('tip.rtl.agc')} />
            </span>
            <span role="columnheader">
              {t('rtl.band')}
              <Help tip={t('tip.rtl.band')} />
            </span>
          </div>
          {SDR_GROUPS.map((id) => {
            const g = current.groups[id];
            const e = err(`groups.${id}`);
            return (
              <div key={id} className="rtl-groups-row" role="row" data-group={id}>
                <span role="rowheader" className="rtl-group-name">
                  {t(GROUP_KEY[id])}
                </span>
                <span role="cell">
                  <select aria-label={`${t(GROUP_KEY[id])} · ${t('rtl.agc')}`} value={g.agc} onChange={(ev) => setGroup(id, { agc: ev.target.value as SdrAgc })}>
                    {(['off', 'slow', 'fast'] as const).map((a) => (
                      <option key={a} value={a}>
                        {t(AGC_KEY[a])}
                      </option>
                    ))}
                  </select>
                </span>
                <span role="cell" className="rtl-band">
                  <span className="muted">{t('rtl.band.from')}</span>
                  <input type="number" min={0} max={SDR_LIMITS.bandLowMax} step={10} aria-label={`${t(GROUP_KEY[id])} · ${t('rtl.band')} · ${t('rtl.band.from')}`} aria-invalid={!!e} value={Number.isFinite(g.low_hz) ? g.low_hz : ''} onChange={(ev) => setGroup(id, { low_hz: num(ev.target.value) })} />
                  <span className="muted">{t('rtl.band.to')}</span>
                  <input type="number" min={0} max={SDR_LIMITS.bandHighMax} step={10} aria-label={`${t(GROUP_KEY[id])} · ${t('rtl.band')} · ${t('rtl.band.to')}`} aria-invalid={!!e} value={Number.isFinite(g.high_hz) ? g.high_hz : ''} onChange={(ev) => setGroup(id, { high_hz: num(ev.target.value) })} />
                  <FieldError error={e} t={t} />
                </span>
              </div>
            );
          })}
        </div>
        <Actions>
          <button type="button" className="glass chip" onClick={() => set(resetModeGroups(current, defaults))}>
            {t('rtl.reset')}
          </button>
          <Help tip={t('tip.rtl.reset')} />
        </Actions>
      </Group>

      <Group title={t('rtl.grp.test')} span={2}>
        <Actions>
          <button type="button" className="glass chip" disabled={test.isPending} onClick={() => test.mutate()}>
            {test.isPending ? t('rtl.test.running') : t('rtl.test.run')}
          </button>
          <Help tip={t('tip.rtl.test')} />
        </Actions>
        {report ? <TestResult report={report} windows={windows} t={t} /> : null}
        {testError ? <Message kind="alert">{testError}</Message> : null}
      </Group>

      <Group title={t('rtl.grp.driver')}>
        <p className="rtl-detail">{t(windows ? 'rtl.drv.win.intro' : 'rtl.drv.linux.intro')}</p>
        <ol className="rtl-driver">
          {(windows ? (['rtl.drv.win.1', 'rtl.drv.win.2', 'rtl.drv.win.3', 'rtl.drv.win.4', 'rtl.drv.win.5'] as const) : (['rtl.drv.linux.1', 'rtl.drv.linux.2', 'rtl.drv.linux.3'] as const)).map((k) => (
            <li key={k}>{t(k)}</li>
          ))}
        </ol>
        <Message kind="muted">{t('rtl.drv.busy')}</Message>
      </Group>

      {!valid ? <Message kind="alert">{t('rtl.err.fix')}</Message> : null}
      {note ? <Message kind={note.kind}>{note.text}</Message> : null}
    </Page>
  );
}
