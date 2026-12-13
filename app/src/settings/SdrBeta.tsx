import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import {
  ApiError,
  getAudioDevices,
  getSdrSettings,
  getSdrStatus,
  postSdrReport,
  postSdrRun,
  postSdrScan,
  postSdrTest,
  putSdrSettings,
  type SdrAgc,
  type SdrCheck,
  type SdrDirect,
  type SdrGroupId,
  type SdrSettings,
  type SdrSettingsResult,
  type SdrStatus,
  type SdrTestReport,
} from '../api/client';
import { useT, type Key, type T } from '../i18n';
import { isWindowsOs, useEngineOs } from '../i18n/os';
import { selectSettingsTab } from '../lib/settingsWindow';
import {
  duplicateSerials,
  levelPercent,
  levelZone,
  offsetLimitHz,
  resetSection,
  SDR_DEEMPHASIS,
  SDR_GROUPS,
  SDR_LIMITS,
  SDR_SAFE_RATE_MAX,
  SDR_SAMPLE_RATES,
  validateSdr,
  type SdrField,
  type SdrFieldError,
  type SdrSection,
} from '../lib/rtlsdr';
import { Check } from './common';
import { Actions, Cell, Cells, Field, Group, Help, Message, Page } from './layout';
import { CalibrationGroup, CleanGroup, MemoriesGroup, MultiGroup, RecordingGroup, SplitGroup, TcpGroup } from './SdrBetaExtra';
import { sdrStatusText } from './SdrStatusLine';
import { useAutosave } from './useAutosave';

/**
 * Impostazioni › SDR (beta): il ricevitore SDR diretto (chiavetta RTL-SDR), in prova e spento di fabbrica. Una pagina per tema (Attivazione,
 * Dispositivo, Ricezione, Modi e filtri, Audio e registrazione, Radio e sintonia, Diagnostica, Aiuto), ognuna con il suo «Ripristina valori
 * di base». Le voci si salvano da sole mezzo secondo dopo l'ultima modifica (solo con valori giusti) e il motore le applica subito. Con l'SDR
 * spento le pagine mostrano solo l'avviso e il rimando ad Attivazione. Solo dal PC, come le altre Impostazioni.
 */

const AGC_KEY: Record<SdrAgc, Key> = { off: 'rtl.agc.off', slow: 'rtl.agc.slow', fast: 'rtl.agc.fast' };
const GROUP_KEY: Record<SdrGroupId, Key> = { digital: 'rtl.group.digital', voice: 'rtl.group.voice', other: 'rtl.group.other' };
const CHECK_KEY: Record<SdrCheck, Key> = { ok: 'rtl.check.ok', failed: 'rtl.check.failed', skipped: 'rtl.check.skipped' };
const DIRECT_KEY: Record<SdrDirect, Key> = { auto: 'sdrb.direct.auto', i: 'sdrb.direct.i', q: 'sdrb.direct.q', off: 'sdrb.direct.off' };
/** Guadagno di partenza quando si spegne l'automatico. */
const START_GAIN_DB = 30;

/** Un numero scritto in una casella: vuoto o non valido diventa NaN (e la voce si segna sbagliata). */
function num(value: string): number {
  return value.trim() === '' ? Number.NaN : Number(value);
}

function same(a: SdrSettings, b: SdrSettings): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
}

function reasonOf(e: unknown): string {
  return e instanceof ApiError ? (e.detail ?? e.code) : e instanceof Error ? e.message : String(e);
}

function FieldError({ error, t }: { error?: SdrFieldError; t: T }) {
  if (!error) return null;
  return <span className="rtl-error">{t(error.key, error.vars)}</span>;
}

/** Le impostazioni e lo stato dell'SDR condivisi dalle pagine, con la bozza che si salva da sola. */
function useSdr() {
  const t = useT();
  const client = useQueryClient();
  const doc = useQuery({ queryKey: ['sdr-settings'], queryFn: getSdrSettings, retry: false });
  const status = useQuery({ queryKey: ['sdr-status'], queryFn: getSdrStatus, retry: false, refetchInterval: 1000 });
  const [draft, setDraft] = useState<SdrSettings | null>(null);
  const [note, setNote] = useState<{ kind: 'note' | 'alert'; text: string } | null>(null);
  const saved = doc.data?.settings;
  const save = useMutation({
    mutationFn: putSdrSettings,
    onSuccess: (r: SdrSettingsResult, sent: SdrSettings) => {
      client.setQueryData(['sdr-settings'], { settings: r.settings, defaults: doc.data?.defaults ?? r.settings });
      setDraft((d) => (d && same(d, sent) ? null : d));
      setNote({ kind: 'note', text: t(r.applied.reopened ? 'rtl.saved.reopened' : r.applied.live ? 'rtl.saved' : 'rtl.saved.off') });
      void client.invalidateQueries({ queryKey: ['sdr-status'] });
      void client.invalidateQueries({ queryKey: ['audio-devices'] });
    },
    onError: (e) => setNote({ kind: 'alert', text: t('rtl.err.save', { reason: reasonOf(e) }) }),
  });
  const current = draft ?? saved ?? null;
  const errors = current ? validateSdr(current) : {};
  const valid = Object.keys(errors).length === 0;
  const pending = draft !== null && saved !== undefined && !same(draft, saved);
  useAutosave(valid ? draft : null, pending, (v) => save.mutate(v), (v) => save.mutate(v), 500);
  const set = (change: Partial<SdrSettings>) => {
    if (!current) return;
    setNote(null);
    setDraft({ ...current, ...change });
  };
  return { t, doc, status: status.data, current, defaults: doc.data?.defaults, set, errors, valid, note, setNote };
}

type Sdr = ReturnType<typeof useSdr>;

/** In cima a ogni pagina: il nome con l'etichetta BETA e l'avviso «funzione in prova». */
function BetaHeader({ t }: { t: T }) {
  return (
    <div className="sdrb-head sx-span-3" role="note">
      <span className="sdrb-badge">{t('sdrb.badge')}</span>
      <span>{t('sdrb.beta')}</span>
    </div>
  );
}

/** «Ripristina valori di base» di una sezione. */
function ResetSection({ sdr, section }: { sdr: Sdr; section: SdrSection }) {
  const { t, current, defaults, set } = sdr;
  if (!current || !defaults) return null;
  return (
    <Actions>
      <button type="button" className="glass chip" onClick={() => set(resetSection(current, defaults, section))}>
        {t('sdrb.reset')}
      </button>
      <Help tip={t('tip.sdrb.reset')} />
    </Actions>
  );
}

/**
 * Il guscio di ogni pagina: intestazione BETA, caricamento ed errori, e con l'SDR spento solo l'avviso (tranne Attivazione e Aiuto, che
 * si vedono sempre). In fondo l'esito dell'ultimo salvataggio.
 */
function SdrPage({ sdr, always = false, children }: { sdr: Sdr; always?: boolean; children: (s: SdrSettings) => ReactNode }) {
  const { t, doc, current, valid, note } = sdr;
  if (doc.isError) {
    const missing = doc.error instanceof ApiError && doc.error.status === 404;
    return (
      <Page className="rtl-page">
        <BetaHeader t={t} />
        <p className="notice">{t(missing ? 'rtl.unavailable' : 'set.loadError')}</p>
      </Page>
    );
  }
  if (!current) return <p className="muted">{t('set.loading')}</p>;
  return (
    <Page className="rtl-page">
      <BetaHeader t={t} />
      {!current.enabled && !always ? (
        <Group title={t('sdrb.off.title')} span={3}>
          <Message kind="muted">{t('sdrb.off.text')}</Message>
          <Actions>
            <button type="button" className="glass chip" onClick={() => selectSettingsTab('sdron')}>
              {t('sdrb.off.open')}
            </button>
          </Actions>
        </Group>
      ) : (
        children(current)
      )}
      {!valid ? <Message kind="alert">{t('rtl.err.fix')}</Message> : null}
      {note ? <Message kind={note.kind}>{note.text}</Message> : null}
    </Page>
  );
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

/** Avviso di sovraccarico: segnale troppo forte, va abbassato il guadagno. */
function OverloadWarning({ status, t }: { status: SdrStatus | undefined; t: T }) {
  if (!status?.overload) return null;
  return (
    <Message kind="alert">
      <span className="sdrb-overload">{t('sdrb.overload')}</span> {t('sdrb.overload.text')}
    </Message>
  );
}

/** Lo stato in una riga (collegata, in attesa, spenta...). */
function StateLine({ status, t }: { status: SdrStatus | undefined; t: T }) {
  if (!status) return null;
  const kind = status.state === 'connected' ? 'note' : status.state === 'off' || status.state === 'held' || status.state === 'disabled' ? 'muted' : 'alert';
  return <Message kind={kind}>{sdrStatusText(status, t)}</Message>;
}

/** «Invia rapporto SDR»: il pacchetto senza dati personali, con la sezione SDR; il codice breve da scrivere nella segnalazione. */
function ReportButton({ t }: { t: T }) {
  const send = useMutation({ mutationFn: postSdrReport });
  return (
    <>
      <Actions>
        <button type="button" className="glass chip" disabled={send.isPending} onClick={() => send.mutate()}>
          {send.isPending ? t('sdrb.report.sending') : t('sdrb.report')}
        </button>
        <Help tip={t('tip.sdrb.report')} />
      </Actions>
      {send.isSuccess ? <Message>{t('sdrb.report.done', { code: send.data.code })}</Message> : null}
      {send.isError ? <Message kind="alert">{t('sdrb.report.failed', { reason: reasonOf(send.error) })}</Message> : null}
    </>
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

/** I passi per il driver (Zadig su Windows, regole udev su Linux). */
function DriverSteps({ t }: { t: T }) {
  const windows = isWindowsOs(useEngineOs((s) => s.os));
  return (
    <>
      <p className="rtl-detail">{t(windows ? 'rtl.drv.win.intro' : 'rtl.drv.linux.intro')}</p>
      <ol className="rtl-driver">
        {(windows ? (['rtl.drv.win.1', 'rtl.drv.win.2', 'rtl.drv.win.3', 'rtl.drv.win.4', 'rtl.drv.win.5'] as const) : (['rtl.drv.linux.1', 'rtl.drv.linux.2', 'rtl.drv.linux.3'] as const)).map((k) => (
          <li key={k}>{t(k)}</li>
        ))}
      </ol>
      <Message kind="muted">{t('rtl.drv.busy')}</Message>
    </>
  );
}

/** Attivazione: l'interruttore generale (spento di fabbrica), l'avvio all'apertura, Avvia/Ferma e il rapporto SDR. */
export function SdrActivationPage() {
  const sdr = useSdr();
  const { t, status, set } = sdr;
  const client = useQueryClient();
  const run = useMutation({ mutationFn: postSdrRun, onSuccess: (st) => client.setQueryData(['sdr-status'], st) });
  return (
    <SdrPage sdr={sdr} always>
      {(s) => (
        <>
          <Group title={t('sdrb.grp.activation')} span={2}>
            <Cells min={18}>
              <Check label={t('sdrb.enable')} hint={t('tip.sdrb.enable')} checked={s.enabled} onChange={(on) => set({ enabled: on })} />
              <Check label={t('sdrb.autostart')} hint={t('tip.sdrb.autostart')} checked={s.autostart} onChange={(on) => set({ autostart: on })} />
            </Cells>
            {s.enabled ? (
              <>
                <StateLine status={status} t={t} />
                <OverloadWarning status={status} t={t} />
                <Actions>
                  <button type="button" className="glass chip" disabled={run.isPending || status?.state !== 'held'} onClick={() => run.mutate(true)}>
                    {t('sdrb.start')}
                  </button>
                  <button type="button" className="glass chip" disabled={run.isPending || status?.state === 'held' || status?.state === 'off'} onClick={() => run.mutate(false)}>
                    {t('sdrb.stop')}
                  </button>
                  <Help tip={t('tip.sdrb.startStop')} />
                </Actions>
                {status?.state === 'off' ? (
                  <p className="rtl-off">
                    {t('rtl.notInput')}{' '}
                    <button type="button" className="glass chip" onClick={() => selectSettingsTab('audio')}>
                      {t('rtl.openAudio')}
                    </button>
                  </p>
                ) : null}
              </>
            ) : (
              <Message kind="muted">{t('sdrb.off.text')}</Message>
            )}
            <ResetSection sdr={sdr} section="activation" />
          </Group>
          <Group title={t('sdrb.grp.testers')}>
            <Message kind="muted">{t('sdrb.testers')}</Message>
            <ReportButton t={t} />
          </Group>
        </>
      )}
    </SdrPage>
  );
}

/** Dispositivo: elenco delle chiavette con il loro nome, quale usare, campionamento, campionamento diretto, bias-T. */
export function SdrDevicePage() {
  const sdr = useSdr();
  const { t, status, set, errors } = sdr;
  const client = useQueryClient();
  const scan = useMutation({ mutationFn: postSdrScan, onSuccess: (st) => client.setQueryData(['sdr-status'], st) });
  return (
    <SdrPage sdr={sdr}>
      {(s) => {
        const dongles = status?.dongles ?? [];
        const dupes = duplicateSerials(dongles);
        const chosenMissing = s.serial !== null && !dongles.some((d) => d.serial === s.serial);
        const v4 = dongles.some((d) => /v4/i.test(d.name)) || /v4/i.test(status?.device ?? '');
        const label = (serial: string | null, name: string) => (serial ? (s.names[serial] ?? '') : '') || name;
        const rename = (serial: string, name: string) => {
          const names = { ...s.names };
          if (name === '') delete names[serial];
          else names[serial] = name;
          set({ names });
        };
        return (
          <>
            <Group title={t('rtl.grp.dongle')} span={2}>
              <Actions>
                <button type="button" className="glass chip" disabled={scan.isPending} onClick={() => scan.mutate()}>
                  {scan.isPending ? t('sdrb.scan.running') : t('sdrb.scan')}
                </button>
                <Help tip={t('tip.sdrb.scan')} />
              </Actions>
              {dongles.length === 0 ? (
                <Message kind="muted">{t('rtl.dongle.none')}</Message>
              ) : (
                <ul className="rtl-dongles">
                  {dongles.map((d) => (
                    <li key={`${d.index}-${d.name}-${d.serial ?? ''}`} className="sdrb-dongle">
                      <span>
                        {d.name} · <span className="muted">{d.serial ? t('rtl.dongle.serial', { serial: d.serial }) : t('rtl.dongle.noSerial')}</span>
                      </span>
                      {d.serial ? (
                        <Field label={t('sdrb.name')} hint={t('tip.sdrb.name')}>
                          <input type="text" maxLength={SDR_LIMITS.nameMax} aria-label={`${t('sdrb.name')} · ${d.serial}`} placeholder={d.name} value={s.names[d.serial] ?? ''} onChange={(e) => rename(d.serial ?? '', e.target.value)} />
                        </Field>
                      ) : null}
                    </li>
                  ))}
                </ul>
              )}
              <FieldError error={errors.names} t={t} />
              <Cells min={16}>
                <Field label={t('rtl.dongle')} hint={t('tip.rtl.dongle')} stack>
                  <select aria-label={t('rtl.dongle')} value={s.serial ?? ''} onChange={(e) => set({ serial: e.target.value === '' ? null : e.target.value })}>
                    <option value="">{t('rtl.dongle.first')}</option>
                    {s.serial !== null && chosenMissing ? <option value={s.serial}>{t('rtl.dongle.serial', { serial: s.serial })}</option> : null}
                    {dongles
                      .filter((d) => d.serial)
                      .map((d) => (
                        <option key={`${d.index}-${d.serial}`} value={d.serial ?? ''}>
                          {label(d.serial, d.name)} · {t('rtl.dongle.serial', { serial: d.serial ?? '' })}
                        </option>
                      ))}
                  </select>
                </Field>
              </Cells>
              {chosenMissing && s.serial ? <Message kind="alert">{t('rtl.dongle.missing', { serial: s.serial })}</Message> : null}
              {dupes.map((serial) => (
                <Message key={serial} kind="alert">
                  {t('rtl.dongle.sameSerial', { serial })}
                </Message>
              ))}
            </Group>
            <Group title={t('sdrb.grp.hardware')}>
              <Cells min={16}>
                <Field label={t('sdrb.rate')} hint={t('tip.sdrb.rate')}>
                  <select aria-label={t('sdrb.rate')} value={s.sample_rate} onChange={(e) => set({ sample_rate: Number(e.target.value) })}>
                    {SDR_SAMPLE_RATES.map((r) => (
                      <option key={r} value={r}>
                        {t('sdrb.rate.value', { msps: (r / 1e6).toFixed(r % 100_000 === 0 ? 1 : 2) })}
                        {r === 2_400_000 ? ` · ${t('sdrb.rate.default')}` : ''}
                      </option>
                    ))}
                  </select>
                </Field>
                <Field label={t('sdrb.direct')} hint={t('tip.sdrb.direct')}>
                  <select aria-label={t('sdrb.direct')} value={s.direct_sampling} onChange={(e) => set({ direct_sampling: e.target.value as SdrDirect })}>
                    {(['auto', 'i', 'q', 'off'] as const)
                      .filter((d) => !v4 || d === 'auto' || d === s.direct_sampling)
                      .map((d) => (
                        <option key={d} value={d}>
                          {t(DIRECT_KEY[d])}
                        </option>
                      ))}
                  </select>
                </Field>
                <Check label={t('rtl.bias')} hint={t('tip.rtl.bias')} checked={s.bias_tee} onChange={(on) => set({ bias_tee: on })} />
              </Cells>
              {s.sample_rate > SDR_SAFE_RATE_MAX ? <Message kind="alert">{t('sdrb.rate.high')}</Message> : null}
              {v4 ? <Message kind="muted">{t('sdrb.direct.v4')}</Message> : null}
              {s.direct_sampling === 'off' ? <Message kind="alert">{t('sdrb.direct.offWarn')}</Message> : null}
              <Message kind={s.bias_tee ? 'alert' : 'muted'}>{t('rtl.bias.warn')}</Message>
              <ResetSection sdr={sdr} section="device" />
            </Group>
            <TcpGroup t={t} s={s} set={set} errors={errors} status={status} />
            <MultiGroup t={t} s={s} set={set} errors={errors} status={status} dongles={dongles} />
          </>
        );
      }}
    </SdrPage>
  );
}

/** Un tempo dell'AGC (attacco o rilascio) in millisecondi. */
function MsInput({ label, value, onChange }: { label: string; value: number; onChange(v: number): void }) {
  return <input type="number" aria-label={label} min={1} max={10_000} step={1} value={Number.isFinite(value) ? value : ''} onChange={(e) => onChange(num(e.target.value))} />;
}

/** Ricezione: guadagno e livello (con il sovraccarico), guadagni per stadio, guadagno fisso, tempi del volume automatico. */
export function SdrReceptionPage() {
  const sdr = useSdr();
  const { t, status, set, errors } = sdr;
  return (
    <SdrPage sdr={sdr}>
      {(s) => {
        const auto = s.gain_db === null;
        const setTime = (which: 'slow' | 'fast', part: 'attack_ms' | 'release_ms', v: number) => set({ agc_times: { ...s.agc_times, [which]: { ...s.agc_times[which], [part]: v } } });
        return (
          <>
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
                    value={s.gain_db ?? START_GAIN_DB}
                    aria-valuetext={auto ? t('rtl.gain.auto') : t('rtl.gain.value', { db: (s.gain_db ?? 0).toFixed(1) })}
                    onChange={(e) => set({ gain_db: num(e.target.value) })}
                  />
                  <span className="rtl-value">{auto ? '—' : t('rtl.gain.value', { db: (s.gain_db ?? 0).toFixed(1) })}</span>
                  <FieldError error={errors.gain_db} t={t} />
                </Field>
                <Cell label={t('rtl.level')} hint={t('tip.rtl.level')} wide>
                  <LevelMeter status={status} t={t} />
                </Cell>
              </Cells>
              <OverloadWarning status={status} t={t} />
              <Message kind="muted">{t('sdrb.stages')}</Message>
            </Group>
            <Group title={t('sdrb.grp.agc')}>
              <Cells min={16}>
                <Field label={t('rtl.fixedGain')} hint={t('tip.rtl.fixedGain')}>
                  <input
                    type="range"
                    min={SDR_LIMITS.fixedGainMin}
                    max={SDR_LIMITS.fixedGainMax}
                    step={0.5}
                    aria-label={t('rtl.fixedGain')}
                    value={Number.isFinite(s.digital_gain_db) ? s.digital_gain_db : 0}
                    aria-valuetext={t('rtl.gain.value', { db: s.digital_gain_db.toFixed(1) })}
                    onChange={(e) => set({ digital_gain_db: num(e.target.value) })}
                  />
                  <span className="rtl-value">{t('rtl.gain.value', { db: s.digital_gain_db.toFixed(1) })}</span>
                  <FieldError error={errors.digital_gain_db} t={t} />
                </Field>
              </Cells>
              <div className="rtl-groups" role="table" aria-label={t('sdrb.grp.agc')}>
                <div className="rtl-groups-row rtl-groups-head" role="row">
                  <span role="columnheader" />
                  <span role="columnheader">
                    {t('sdrb.agc.attack')}
                    <Help tip={t('tip.sdrb.agc.attack')} />
                  </span>
                  <span role="columnheader">
                    {t('sdrb.agc.release')}
                    <Help tip={t('tip.sdrb.agc.release')} />
                  </span>
                </div>
                {(['slow', 'fast'] as const).map((which) => (
                  <div key={which} className="rtl-groups-row" role="row">
                    <span role="rowheader" className="rtl-group-name">
                      {t(which === 'slow' ? 'rtl.agc.slow' : 'rtl.agc.fast')}
                    </span>
                    <span role="cell" className="rtl-band">
                      <MsInput label={`${t(which === 'slow' ? 'rtl.agc.slow' : 'rtl.agc.fast')} · ${t('sdrb.agc.attack')}`} value={s.agc_times[which].attack_ms} onChange={(v) => setTime(which, 'attack_ms', v)} />
                      <span className="muted">ms</span>
                    </span>
                    <span role="cell" className="rtl-band">
                      <MsInput label={`${t(which === 'slow' ? 'rtl.agc.slow' : 'rtl.agc.fast')} · ${t('sdrb.agc.release')}`} value={s.agc_times[which].release_ms} onChange={(v) => setTime(which, 'release_ms', v)} />
                      <span className="muted">ms</span>
                    </span>
                  </div>
                ))}
              </div>
              <FieldError error={errors.agc_times} t={t} />
              <ResetSection sdr={sdr} section="reception" />
            </Group>
          </>
        );
      }}
    </SdrPage>
  );
}

/** Modi e filtri: AGC e banda per gruppo, CW a banda stretta, squelch, FM (de-enfasi e FM larga). */
export function SdrModesPage() {
  const sdr = useSdr();
  const { t, set, errors } = sdr;
  return (
    <SdrPage sdr={sdr}>
      {(s) => {
        const setGroup = (id: SdrGroupId, change: Partial<SdrSettings['groups'][SdrGroupId]>) => set({ groups: { ...s.groups, [id]: { ...s.groups[id], ...change } } });
        const err = (f: SdrField) => errors[f];
        return (
          <>
            <Group title={t('rtl.grp.modes')} span={3}>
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
                  const g = s.groups[id];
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
            </Group>
            <Group title={t('sdrb.grp.cw')}>
              <Cells min={14}>
                <Check label={t('sdrb.cw.enable')} hint={t('tip.sdrb.cw.enable')} checked={s.cw.enabled} onChange={(on) => set({ cw: { ...s.cw, enabled: on } })} />
                <Field label={t('sdrb.cw.pitch')} hint={t('tip.sdrb.cw.pitch')} off={!s.cw.enabled}>
                  <input type="number" aria-label={t('sdrb.cw.pitch')} min={SDR_LIMITS.cwPitch[0]} max={SDR_LIMITS.cwPitch[1]} step={10} disabled={!s.cw.enabled} value={Number.isFinite(s.cw.pitch_hz) ? s.cw.pitch_hz : ''} onChange={(e) => set({ cw: { ...s.cw, pitch_hz: num(e.target.value) } })} />
                </Field>
                <Field label={t('sdrb.cw.width')} hint={t('tip.sdrb.cw.width')} off={!s.cw.enabled}>
                  <input type="number" aria-label={t('sdrb.cw.width')} min={SDR_LIMITS.cwWidth[0]} max={SDR_LIMITS.cwWidth[1]} step={10} disabled={!s.cw.enabled} value={Number.isFinite(s.cw.width_hz) ? s.cw.width_hz : ''} onChange={(e) => set({ cw: { ...s.cw, width_hz: num(e.target.value) } })} />
                </Field>
                <Field label={t('rtl.agc')} hint={t('tip.rtl.agc')} off={!s.cw.enabled}>
                  <select aria-label={`${t('sdrb.grp.cw')} · ${t('rtl.agc')}`} disabled={!s.cw.enabled} value={s.cw.agc} onChange={(e) => set({ cw: { ...s.cw, agc: e.target.value as SdrAgc } })}>
                    {(['off', 'slow', 'fast'] as const).map((a) => (
                      <option key={a} value={a}>
                        {t(AGC_KEY[a])}
                      </option>
                    ))}
                  </select>
                </Field>
              </Cells>
              <FieldError error={errors.cw} t={t} />
              <Message kind="muted">{t('sdrb.cw.note')}</Message>
            </Group>
            <Group title={t('sdrb.grp.squelch')}>
              <Cells min={14}>
                <Check label={t('sdrb.squelch.enable')} hint={t('tip.sdrb.squelch')} checked={s.squelch.enabled} onChange={(on) => set({ squelch: { ...s.squelch, enabled: on } })} />
                <Field label={t('sdrb.squelch.level')} hint={t('tip.sdrb.squelch.level')} off={!s.squelch.enabled}>
                  <input
                    type="range"
                    min={SDR_LIMITS.squelchDb[0]}
                    max={SDR_LIMITS.squelchDb[1]}
                    step={1}
                    disabled={!s.squelch.enabled}
                    aria-label={t('sdrb.squelch.level')}
                    value={Number.isFinite(s.squelch.level_db) ? s.squelch.level_db : -50}
                    aria-valuetext={t('rtl.level.value', { db: s.squelch.level_db.toFixed(0) })}
                    onChange={(e) => set({ squelch: { ...s.squelch, level_db: num(e.target.value) } })}
                  />
                  <span className="rtl-value">{t('rtl.level.value', { db: s.squelch.level_db.toFixed(0) })}</span>
                </Field>
              </Cells>
              <FieldError error={errors.squelch} t={t} />
              <Message kind="muted">{t('sdrb.squelch.note')}</Message>
            </Group>
            <Group title={t('sdrb.grp.fm')}>
              <Cells min={14}>
                <Field label={t('sdrb.fm.deemph')} hint={t('tip.sdrb.fm.deemph')}>
                  <select aria-label={t('sdrb.fm.deemph')} value={s.fm.deemphasis_us} onChange={(e) => set({ fm: { ...s.fm, deemphasis_us: Number(e.target.value) } })}>
                    {SDR_DEEMPHASIS.map((us) => (
                      <option key={us} value={us}>
                        {us === 0 ? t('sdrb.fm.deemph.off') : t('sdrb.fm.deemph.us', { us })}
                      </option>
                    ))}
                  </select>
                </Field>
                <Check label={t('sdrb.fm.wide')} hint={t('tip.sdrb.fm.wide')} checked={s.fm.wide} onChange={(on) => set({ fm: { ...s.fm, wide: on } })} />
              </Cells>
              {s.fm.wide && Math.abs(s.offset_hz) > offsetLimitHz(s.sample_rate, true) ? <Message kind="alert">{t('sdrb.fm.wideOffset')}</Message> : null}
              <ResetSection sdr={sdr} section="modes" />
            </Group>
            <CleanGroup t={t} s={s} set={set} errors={errors} status={undefined} />
          </>
        );
      }}
    </SdrPage>
  );
}

/** Audio e registrazione: l'ascolto in cuffia mentre si decodifica (mai sull'uscita della trasmissione). */
export function SdrAudioPage() {
  const sdr = useSdr();
  const { t, status, set, errors } = sdr;
  const devices = useQuery({ queryKey: ['audio-devices'], queryFn: getAudioDevices, retry: false, staleTime: 300_000 });
  return (
    <SdrPage sdr={sdr}>
      {(s) => {
        const outputs = devices.data?.outputs ?? [];
        const txOut = devices.data?.output_in_use ?? null;
        const m = s.monitor;
        return (
          <>
            <Group title={t('sdrb.grp.monitor')} span={2}>
              <Cells min={16}>
                <Check label={t('sdrb.monitor.enable')} hint={t('tip.sdrb.monitor')} checked={m.enabled} onChange={(on) => set({ monitor: { ...m, enabled: on } })} />
                <Field label={t('sdrb.monitor.device')} hint={t('tip.sdrb.monitor.device')} off={!m.enabled} stack>
                  <select aria-label={t('sdrb.monitor.device')} disabled={!m.enabled} value={m.device ?? ''} onChange={(e) => set({ monitor: { ...m, device: e.target.value === '' ? null : e.target.value } })}>
                    <option value="">{t('sdrb.monitor.default')}</option>
                    {m.device !== null && !outputs.some((o) => o.name === m.device) ? <option value={m.device}>{m.device}</option> : null}
                    {outputs
                      .filter((o) => o.name !== txOut)
                      .map((o) => (
                        <option key={o.name} value={o.name}>
                          {o.name}
                        </option>
                      ))}
                  </select>
                </Field>
                <Field label={t('sdrb.monitor.level')} hint={t('tip.sdrb.monitor.level')} off={!m.enabled}>
                  <input
                    type="range"
                    min={0}
                    max={100}
                    step={1}
                    disabled={!m.enabled}
                    aria-label={t('sdrb.monitor.level')}
                    value={Math.round((Number.isFinite(m.level) ? m.level : 0.5) * 100)}
                    onChange={(e) => set({ monitor: { ...m, level: num(e.target.value) / 100 } })}
                  />
                  <span className="rtl-value">{Math.round(m.level * 100)}%</span>
                </Field>
              </Cells>
              <FieldError error={errors.monitor} t={t} />
              {txOut ? <Message kind="muted">{t('sdrb.monitor.notTx', { device: txOut })}</Message> : null}
              {status?.monitor ? <Message>{t('sdrb.monitor.on', { device: status.monitor })}</Message> : null}
              {status?.monitor_error ? <Message kind="alert">{t('sdrb.monitor.error', { reason: status.monitor_error })}</Message> : null}
              <Message kind="muted">{t('sdrb.monitor.mute')}</Message>
              <ResetSection sdr={sdr} section="audio" />
            </Group>
            <RecordingGroup t={t} s={s} set={set} errors={errors} status={status} />
          </>
        );
      }}
    </SdrPage>
  );
}

/** Radio e sintonia: cosa riceve (segue frequenza e modo di Aurora), correzione ppm e spostamento dal centro. */
export function SdrTuningPage() {
  const sdr = useSdr();
  const { t, status, set, errors } = sdr;
  return (
    <SdrPage sdr={sdr}>
      {(s) => {
        const offMax = Math.floor(offsetLimitHz(s.sample_rate, s.fm.wide) / 1000);
        return (
          <>
            <Group title={t('sdrb.grp.tuning')} span={2}>
              <Cells min={17}>
                <Cell label={t('rtl.tuned')} hint={t('tip.rtl.tuned')}>
                  {status && status.dial_hz > 0 ? t('rtl.tuned.value', { freq: (status.dial_hz / 1e6).toFixed(3), mode: (status.mode ?? '').toUpperCase() }) : '—'}
                </Cell>
                <Cell label={t('rtl.branch')} hint={status?.branch ? t(`rtl.branch.${status.branch}.help` as Key) : undefined}>
                  {status?.branch ? t(`aud.sdr.branch.${status.branch}` as Key) : '—'}
                </Cell>
                <Field label={t('rtl.ppm')} hint={t('tip.rtl.ppm')}>
                  <input type="number" aria-label={t('rtl.ppm')} min={-SDR_LIMITS.ppm} max={SDR_LIMITS.ppm} step={1} value={Number.isFinite(s.ppm) ? s.ppm : ''} aria-invalid={!!errors.ppm} onChange={(e) => set({ ppm: num(e.target.value) })} />
                  <FieldError error={errors.ppm} t={t} />
                </Field>
                <Field label={t('rtl.offset')} hint={t('tip.rtl.offset')}>
                  <input
                    type="number"
                    aria-label={t('rtl.offset')}
                    min={-offMax}
                    max={offMax}
                    step={1}
                    value={Number.isFinite(s.offset_hz) ? s.offset_hz / 1000 : ''}
                    aria-invalid={!!errors.offset_hz}
                    onChange={(e) => set({ offset_hz: Math.round(num(e.target.value) * 1000) })}
                  />
                  <FieldError error={errors.offset_hz} t={t} />
                </Field>
              </Cells>
              <Message kind="muted">{t('rtl.limits')}</Message>
              <ResetSection sdr={sdr} section="tuning" />
            </Group>
            <CalibrationGroup t={t} s={s} set={set} errors={errors} status={status} />
            <SplitGroup t={t} s={s} set={set} errors={errors} status={status} />
            <MemoriesGroup t={t} s={s} set={set} errors={errors} status={status} />
          </>
        );
      }}
    </SdrPage>
  );
}

/** Diagnostica: stato, livello, CPU, campioni persi, ultimi errori, prova della chiavetta e rapporto SDR. */
export function SdrDiagnosticsPage() {
  const sdr = useSdr();
  const { t, status } = sdr;
  const windows = isWindowsOs(useEngineOs((s) => s.os));
  const [report, setReport] = useState<SdrTestReport | null>(null);
  const [testError, setTestError] = useState('');
  const test = useMutation({
    mutationFn: postSdrTest,
    onSuccess: (r) => {
      setTestError('');
      setReport(r);
    },
    onError: (e) => {
      setReport(null);
      setTestError(t('rtl.test.error', { reason: reasonOf(e) }));
    },
  });
  return (
    <SdrPage sdr={sdr}>
      {() => (
        <>
          <Group title={t('rtl.grp.status')} span={3}>
            <StateLine status={status} t={t} />
            <OverloadWarning status={status} t={t} />
            <Cells min={15}>
              <Cell label={t('rtl.level')} hint={t('tip.rtl.level')} wide>
                <LevelMeter status={status} t={t} />
              </Cell>
              <Cell label={t('sdrb.cpu')} hint={t('tip.sdrb.cpu')}>
                {status?.cpu_pct !== undefined && status.cpu_pct !== null ? t('sdrb.cpu.value', { pct: status.cpu_pct.toFixed(1) }) : '—'}
              </Cell>
              <Cell label={t('sdrb.dropped')} hint={t('tip.sdrb.dropped')}>
                {status?.dropped ?? 0}
              </Cell>
              <Cell label={t('sdrb.rate')} hint={t('tip.sdrb.rate')}>
                {status?.sample_rate ? t('sdrb.rate.value', { msps: (status.sample_rate / 1e6).toFixed(2) }) : '—'}
              </Cell>
              <Cell label={t('sdrb.driver')} hint={t('tip.sdrb.driver')}>
                {status?.driver ?? '—'}
              </Cell>
            </Cells>
          </Group>
          <Group title={t('sdrb.grp.errors')} span={2}>
            {(status?.errors ?? []).length === 0 ? (
              <Message kind="muted">{t('sdrb.errors.none')}</Message>
            ) : (
              <ul className="sdrb-errors">
                {[...(status?.errors ?? [])].reverse().map((e) => (
                  <li key={`${e.at_ms}-${e.message}`}>
                    <span className="data muted">{new Date(e.at_ms).toLocaleTimeString()}</span> {e.message}
                  </li>
                ))}
              </ul>
            )}
          </Group>
          <Group title={t('rtl.grp.test')}>
            <Actions>
              <button type="button" className="glass chip" disabled={test.isPending} onClick={() => test.mutate()}>
                {test.isPending ? t('rtl.test.running') : t('rtl.test.run')}
              </button>
              <Help tip={t('tip.rtl.test')} />
            </Actions>
            {report ? <TestResult report={report} windows={windows} t={t} /> : null}
            {testError ? <Message kind="alert">{testError}</Message> : null}
          </Group>
          <Group title={t('sdrb.grp.report')} span={2}>
            <ReportButton t={t} />
            <Actions>
              <button type="button" className="glass chip" onClick={() => selectSettingsTab('support')}>
                {t('sdrb.bundle')}
              </button>
              <Help tip={t('tip.sdrb.bundle')} />
            </Actions>
          </Group>
        </>
      )}
    </SdrPage>
  );
}

/** Aiuto: cos'e', che e' in prova, il driver, la Guida e come segnalare i problemi. */
export function SdrHelpPage() {
  const sdr = useSdr();
  const { t } = sdr;
  return (
    <SdrPage sdr={sdr} always>
      {() => (
        <>
          <Group title={t('sdrb.grp.about')} span={2}>
            <p className="rtl-detail">{t('sdrb.about')}</p>
            <p className="rtl-detail">{t('sdrb.testers')}</p>
            <Actions>
              <button type="button" className="glass chip" onClick={() => selectSettingsTab('guide')}>
                {t('sdrb.guide')}
              </button>
            </Actions>
          </Group>
          <Group title={t('rtl.grp.driver')}>
            <DriverSteps t={t} />
          </Group>
        </>
      )}
    </SdrPage>
  );
}
