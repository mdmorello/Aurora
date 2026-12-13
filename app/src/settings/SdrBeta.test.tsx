import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render as rtlRender, screen, waitFor } from '@testing-library/react';
import type { ReactElement } from 'react';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('../api/client', async (original) => {
  const real = await original<typeof import('../api/client')>();
  return {
    ...real,
    getSdrStatus: vi.fn(),
    getSdrSettings: vi.fn(),
    putSdrSettings: vi.fn(),
    postSdrTest: vi.fn(),
    postSdrScan: vi.fn(),
    postSdrRun: vi.fn(),
    postSdrReport: vi.fn(),
    getAudioDevices: vi.fn(),
    getSdrRecordings: vi.fn(),
    deleteSdrRecording: vi.fn(),
    postSdrPlayback: vi.fn(),
    postSdrRecord: vi.fn(),
    postSdrCalibrate: vi.fn(),
    postSdrScanner: vi.fn(),
  };
});
import { deleteSdrRecording, getSdrRecordings, postSdrCalibrate, postSdrPlayback, postSdrScanner } from '../api/client';
import { ApiError, getAudioDevices, getSdrSettings, getSdrStatus, postSdrReport, postSdrRun, postSdrScan, postSdrTest, putSdrSettings, type AudioDevices, type SdrSettings, type SdrStatus, type SdrTestReport } from '../api/client';
import { duplicateSerials, levelPercent, levelZone, offsetLimitHz, resetModeGroups, resetSection, validateSdr } from '../lib/rtlsdr';
import { SdrActivationPage, SdrAudioPage, SdrDevicePage, SdrDiagnosticsPage, SdrHelpPage, SdrModesPage, SdrReceptionPage, SdrTuningPage } from './SdrBeta';

function render(ui: ReactElement) {
  return rtlRender(<QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>{ui}</QueryClientProvider>);
}

const DEFAULTS: SdrSettings = {
  enabled: false,
  autostart: true,
  sample_rate: 2_400_000,
  direct_sampling: 'auto',
  names: {},
  agc_times: { slow: { attack_ms: 20, release_ms: 3000 }, fast: { attack_ms: 5, release_ms: 400 } },
  cw: { enabled: false, agc: 'fast', pitch_hz: 700, width_hz: 500 },
  squelch: { enabled: false, level_db: -50 },
  fm: { deemphasis_us: 50, wide: false },
  monitor: { enabled: false, device: null, level: 0.5 },
  gain_db: null,
  ppm: 0,
  bias_tee: false,
  offset_hz: 50_000,
  serial: null,
  digital_gain_db: 0,
  groups: { digital: { agc: 'off', low_hz: 50, high_hz: 4000 }, voice: { agc: 'slow', low_hz: 200, high_hz: 2900 }, other: { agc: 'slow', low_hz: 50, high_hz: 4000 } },
  clean: {
    nb: { enabled: false, level: 50, groups: { digital: false, voice: true, other: true } },
    nr: { enabled: false, level: 50, groups: { digital: false, voice: true, other: true } },
    notch: { enabled: false, auto: false, freq_hz: 1000, width_hz: 100, level: 50, groups: { digital: false, voice: true, other: true } },
  },
  rtl_tcp: { enabled: false, host: '', port: 1234, name: '' },
  multi: { enabled: false, assignments: [] },
  recording: { folder: null, iq_format: 'cu8', max_mb: 500, max_seconds: 60 },
  rx_split: { enabled: false, shift_hz: 0, mute_tx: true },
  memories: [],
  scanner: { dwell_ms: 3000, squelch_stop: false, squelch_db: -50, hold_ms: 2000 },
};
const ON: SdrSettings = { ...DEFAULTS, enabled: true };

const STATUS: SdrStatus = {
  state: 'connected',
  device: 'RTL-SDR Blog V4 (R828D)',
  branch: 'hf_converter',
  message: null,
  dial_hz: 14_074_000,
  mode: 'usb',
  devices: ['RTL-SDR (RTLSDRBlog Blog V4)'],
  dongles: [{ index: 0, name: 'RTLSDRBlog Blog V4', serial: '00000001', label: null }],
  level_dbfs: -24.5,
  clipped: 0,
  samples: 2_400_000,
  enabled: true,
  overload: false,
  cpu_pct: 12.5,
  dropped: 3,
  errors: [{ at_ms: 1_700_000_000_000, message: 'chiavetta staccata' }],
  driver: 'rtlsdr-nusb 0.3.1',
  monitor: null,
  monitor_error: null,
  sample_rate: 2_400_000,
};

const AUDIO = { inputs: [], outputs: [{ name: 'Cuffie USB' }, { name: 'CABLE Input' }], input_in_use: null, output_in_use: 'CABLE Input', output_pending: null, default_save_dir: '', system_default: '', values: {} } as unknown as AudioDevices;

const clone = (s: SdrSettings): SdrSettings => JSON.parse(JSON.stringify(s)) as SdrSettings;
const lastSent = () => vi.mocked(putSdrSettings).mock.calls.at(-1)?.[0];

describe('SDR (beta) pages', () => {
  beforeEach(() => {
    vi.mocked(getSdrStatus).mockReset().mockResolvedValue(STATUS);
    vi.mocked(getSdrSettings).mockReset().mockResolvedValue({ settings: clone(ON), defaults: clone(DEFAULTS) });
    vi.mocked(putSdrSettings).mockReset().mockImplementation(async (s) => ({ settings: s, applied: { live: true, reopened: false } }));
    vi.mocked(postSdrTest).mockReset();
    vi.mocked(postSdrScan).mockReset().mockResolvedValue(STATUS);
    vi.mocked(postSdrRun).mockReset().mockResolvedValue(STATUS);
    vi.mocked(postSdrReport).mockReset();
    vi.mocked(getAudioDevices).mockReset().mockResolvedValue(AUDIO);
    vi.mocked(getSdrRecordings).mockReset().mockResolvedValue([]);
    vi.mocked(deleteSdrRecording).mockReset().mockResolvedValue();
    vi.mocked(postSdrPlayback).mockReset().mockResolvedValue(STATUS);
    vi.mocked(postSdrCalibrate).mockReset();
    vi.mocked(postSdrScanner).mockReset().mockResolvedValue(STATUS);
  });

  it('off by default: every page shows only the beta warning, activation turns it on', async () => {
    vi.mocked(getSdrSettings).mockResolvedValue({ settings: clone(DEFAULTS), defaults: clone(DEFAULTS) });
    vi.mocked(getSdrStatus).mockResolvedValue({ ...STATUS, state: 'disabled', enabled: false, dongles: [], devices: [] });
    const view = render(<SdrReceptionPage />);
    expect(await screen.findByText('BETA')).toBeInTheDocument();
    expect(screen.getByText(/Funzione in prova/)).toBeInTheDocument();
    expect(screen.getByText(/L’SDR è spento/)).toBeInTheDocument();
    expect(screen.queryByRole('slider', { name: /^Guadagno$/ })).toBeNull();
    view.unmount();
    render(<SdrActivationPage />);
    const main = await screen.findByRole('checkbox', { name: 'Abilita SDR (beta)' });
    expect(main).not.toBeChecked();
    fireEvent.click(main);
    await waitFor(() => expect(lastSent()?.enabled).toBe(true));
  });

  it('activation: start and stop, and the SDR report with its code', async () => {
    vi.mocked(getSdrStatus).mockResolvedValue({ ...STATUS, state: 'held' });
    vi.mocked(postSdrReport).mockResolvedValue({ ok: true, code: 'AB12CD34' });
    render(<SdrActivationPage />);
    expect(await screen.findByText(/la ricezione parte con «Avvia»/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Avvia' }));
    await waitFor(() => expect(postSdrRun).toHaveBeenCalledWith(true, expect.anything()));
    fireEvent.click(screen.getByRole('button', { name: 'Invia rapporto SDR' }));
    expect(await screen.findByText(/Codice: AB12CD34/)).toBeInTheDocument();
  });

  it('device: names the dongle by serial, refreshes the list, hides forced I/Q on the V4', async () => {
    render(<SdrDevicePage />);
    const name = await screen.findByRole('textbox', { name: 'Nome · 00000001' });
    fireEvent.change(name, { target: { value: 'Tetto' } });
    await waitFor(() => expect(lastSent()?.names).toEqual({ '00000001': 'Tetto' }));
    fireEvent.click(screen.getByRole('button', { name: 'Aggiorna elenco' }));
    await waitFor(() => expect(postSdrScan).toHaveBeenCalled());
    const direct = screen.getByRole('combobox', { name: 'Campionamento diretto' });
    expect(direct.querySelectorAll('option')).toHaveLength(1);
    fireEvent.change(screen.getByRole('combobox', { name: 'Frequenza di campionamento' }), { target: { value: '2880000' } });
    expect(screen.getByText(/Sopra 2,4 Msps molte chiavette perdono campioni/)).toBeInTheDocument();
    await waitFor(() => expect(lastSent()?.sample_rate).toBe(2_880_000));
  });

  it('device: warns about a missing dongle, shared serials and the bias-T', async () => {
    vi.mocked(getSdrSettings).mockResolvedValue({ settings: { ...clone(ON), serial: '00000009' }, defaults: clone(DEFAULTS) });
    vi.mocked(getSdrStatus).mockResolvedValue({ ...STATUS, device: 'Generic', dongles: [STATUS.dongles![0]!, { index: 1, name: 'Generic RTL2832U', serial: '00000001' }] });
    render(<SdrDevicePage />);
    expect(await screen.findByText(/La chiavetta scelta \(n\/s 00000009\) non è collegata/)).toBeInTheDocument();
    expect(screen.getByText(/stesso numero di serie \(00000001\)/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('checkbox', { name: 'Bias-T (alimentazione sull’antenna)' }));
    expect(screen.getAllByRole('alert').some((a) => /non collegare antenne in corto in continua/.test(a.textContent ?? ''))).toBe(true);
  });

  it('reception: manual gain, overload, stage gains explained, wrong AGC time not saved', async () => {
    vi.mocked(getSdrStatus).mockResolvedValue({ ...STATUS, overload: true, clipped: 0.02 });
    render(<SdrReceptionPage />);
    expect(await screen.findByText('SOVRACCARICO')).toBeInTheDocument();
    expect(screen.getByText(/Guadagni per stadio/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('checkbox', { name: 'Guadagno automatico' }));
    fireEvent.change(screen.getByRole('slider', { name: /^Guadagno$/ }), { target: { value: '32.8' } });
    await waitFor(() => expect(lastSent()?.gain_db).toBe(32.8));
    const calls = vi.mocked(putSdrSettings).mock.calls.length;
    fireEvent.change(screen.getByRole('spinbutton', { name: 'Lento · Rilascio' }), { target: { value: '5' } });
    expect(screen.getByText(/Attacco 1-500 ms/)).toBeInTheDocument();
    await new Promise((r) => setTimeout(r, 800));
    expect(vi.mocked(putSdrSettings).mock.calls.length).toBe(calls);
  });

  it('modes: CW, squelch and wide FM, and the reset of this page only', async () => {
    const mine = clone(ON);
    mine.gain_db = 20;
    mine.groups.voice = { agc: 'fast', low_hz: 100, high_hz: 3500 };
    mine.cw.enabled = true;
    vi.mocked(getSdrSettings).mockResolvedValue({ settings: mine, defaults: clone(DEFAULTS) });
    render(<SdrModesPage />);
    const agc = await screen.findByRole('combobox', { name: 'Fonia (USB, LSB, SSB, AM, FM) · AGC' });
    expect(agc).toHaveValue('fast');
    fireEvent.change(screen.getByRole('spinbutton', { name: 'Nota CW (Hz)' }), { target: { value: '600' } });
    fireEvent.click(screen.getByRole('checkbox', { name: 'FM larga (broadcast)' }));
    await waitFor(() => expect(lastSent()?.fm.wide).toBe(true));
    expect(lastSent()?.cw.pitch_hz).toBe(600);
    fireEvent.click(screen.getByRole('button', { name: 'Ripristina valori di base' }));
    expect(agc).toHaveValue('slow');
    await waitFor(() => expect(lastSent()?.groups).toEqual(DEFAULTS.groups));
    expect(lastSent()?.cw).toEqual(DEFAULTS.cw);
    expect(lastSent()?.gain_db).toBe(20);
    expect(lastSent()?.enabled).toBe(true);
  });

  it('audio: the monitor never offers the transmit output', async () => {
    render(<SdrAudioPage />);
    fireEvent.click(await screen.findByRole('checkbox', { name: 'Ascolta mentre decodifica' }));
    const out = screen.getByRole('combobox', { name: 'Uscita' });
    await waitFor(() => expect(out.querySelectorAll('option')).toHaveLength(2));
    expect([...out.querySelectorAll('option')].map((o) => o.textContent)).toEqual(['Predefinita del sistema', 'Cuffie USB']);
    expect(screen.getByText(/L’uscita di trasmissione \(CABLE Input\)/)).toBeInTheDocument();
  });

  it('tuning: ppm out of range is marked and not saved', async () => {
    render(<SdrTuningPage />);
    expect(await screen.findByText('14.074 MHz in USB')).toBeInTheDocument();
    fireEvent.change(screen.getByRole('spinbutton', { name: 'Correzione della frequenza (ppm)' }), { target: { value: '500' } });
    expect(screen.getByText('Fuori dai limiti: da -200 a 200.')).toBeInTheDocument();
    await new Promise((r) => setTimeout(r, 800));
    expect(putSdrSettings).not.toHaveBeenCalled();
  });

  it('diagnostics: CPU, lost samples, recent errors and the dongle test', async () => {
    const report: SdrTestReport = { found: 'ok', opened: 'failed', samples: 'skipped', level: 'skipped', level_hint: null, level_dbfs: null, clipped: null, device: null, branch: null, rate: null, live: false, message: 'chiavetta SDR gia\' in uso' };
    vi.mocked(postSdrTest).mockResolvedValue(report);
    render(<SdrDiagnosticsPage />);
    expect(await screen.findByText('12.5% di un core')).toBeInTheDocument();
    expect(screen.getByText('rtlsdr-nusb 0.3.1')).toBeInTheDocument();
    expect(screen.getByText(/chiavetta staccata/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Prova la chiavetta' }));
    await screen.findByText(/La chiavetta c’è ma non si apre/);
    expect(screen.getByText('Si apre').closest('li')).toHaveClass('rtl-step--failed');
  });

  it('device: rtl_tcp warns about the open network and multiple dongles are checked', async () => {
    render(<SdrDevicePage />);
    fireEvent.click(await screen.findByRole('checkbox', { name: 'Usa un server rtl_tcp al posto della chiavetta USB' }));
    expect(screen.getByText(/rtl_tcp non ha password né cifratura/)).toBeInTheDocument();
    expect(screen.getByText(/circa 38.4 Mbit\/s/)).toBeInTheDocument();
    // senza indirizzo non si salva
    expect(screen.getByText(/scrivi un indirizzo valido/)).toBeInTheDocument();
    fireEvent.change(screen.getByRole('textbox', { name: 'Indirizzo' }), { target: { value: '192.168.1.20' } });
    await waitFor(() => expect(lastSent()?.rtl_tcp).toEqual({ enabled: true, host: '192.168.1.20', port: 1234, name: '' }));
    fireEvent.click(screen.getByRole('button', { name: 'Aggiungi chiavetta' }));
    expect(screen.getByText(/Con il server rtl_tcp acceso le chiavette multiple/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('checkbox', { name: '20m' }));
    await waitFor(() => expect(lastSent()?.multi.assignments).toEqual([{ serial: '00000001', bands: ['20m'] }]));
  });

  it('modes: the automatic notch never takes the digital modes, reset turns cleaning off', async () => {
    render(<SdrModesPage />);
    fireEvent.click(await screen.findByRole('checkbox', { name: 'Riduzione del fruscio (NR)' }));
    const digital = screen.getByRole('checkbox', { name: /^Filtro notch · Modi digitali/ });
    fireEvent.click(digital);
    expect(digital).toBeChecked();
    fireEvent.click(screen.getByRole('checkbox', { name: 'Notch automatico' }));
    expect(digital).not.toBeChecked();
    expect(digital).toBeDisabled();
    await waitFor(() => expect(lastSent()?.clean.notch.auto).toBe(true));
    expect(lastSent()?.clean.notch.groups.digital).toBe(false);
    expect(lastSent()?.clean.nr.enabled).toBe(true);
    fireEvent.click(screen.getByRole('button', { name: 'Ripristina valori di base' }));
    await waitFor(() => expect(lastSent()?.clean).toEqual(DEFAULTS.clean));
  });

  it('audio: recordings are listed, replayed and deleted only after the confirmation', async () => {
    vi.mocked(getSdrRecordings).mockResolvedValue([
      { name: 'aurora-sdr-iq-20261213-101500-14074k.cu8', kind: 'iq', format: 'cu8', bytes: 4_800_000, seconds: 1, sample_rate: 2_400_000, center_hz: 14_124_000, dial_hz: 14_074_000, mode: 'FT8', created_ms: 2 },
    ]);
    render(<SdrAudioPage />);
    expect(await screen.findByText(/aurora-sdr-iq-20261213-101500-14074k\.cu8/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Riascolta' }));
    await waitFor(() => expect(postSdrPlayback).toHaveBeenCalledWith('aurora-sdr-iq-20261213-101500-14074k.cu8', expect.anything()));
    fireEvent.click(screen.getByRole('button', { name: 'Cancella' }));
    expect(deleteSdrRecording).not.toHaveBeenCalled();
    expect(screen.getByText('Cancellare il file? Non si può annullare.')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Sì, cancella' }));
    await waitFor(() => expect(deleteSdrRecording).toHaveBeenCalledWith('aurora-sdr-iq-20261213-101500-14074k.cu8', expect.anything()));
  });

  it('tuning: the ppm wizard measures, applies and undoes; memories tune the SDR only', async () => {
    vi.mocked(postSdrCalibrate).mockResolvedValue({ reference_hz: 10_000_000, measured_hz: 10_000_230, error_ppm: 23, snr_db: 30, found: true, current_ppm: 0, suggested_ppm: -23 });
    render(<SdrTuningPage />);
    fireEvent.click(await screen.findByRole('button', { name: 'Misura' }));
    await waitFor(() => expect(postSdrCalibrate).toHaveBeenCalledWith(10_000_000, 3));
    fireEvent.click(await screen.findByRole('button', { name: 'Applica -23 ppm' }));
    await waitFor(() => expect(lastSent()?.ppm).toBe(-23));
    fireEvent.click(screen.getByRole('button', { name: 'Annulla (torna a 0 ppm)' }));
    await waitFor(() => expect(lastSent()?.ppm).toBe(0));
    fireEvent.click(screen.getByRole('button', { name: 'Aggiungi memoria' }));
    await waitFor(() => expect(lastSent()?.memories).toEqual([{ name: '', freq_hz: 14_074_000, mode: 'USB' }]));
    fireEvent.click(screen.getByRole('button', { name: 'Ascolta' }));
    await waitFor(() => expect(postSdrScanner).toHaveBeenCalledWith('tune', 0));
    fireEvent.click(screen.getByRole('checkbox', { name: 'Acceso' }));
    expect(screen.getByText(/la trasmissione la distrugge/)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Ascolta' })).toBeDisabled();
  });

  it('says when the engine has no SDR, and the help page is always there', async () => {
    vi.mocked(getSdrSettings).mockRejectedValue(new ApiError(404, 'sdr_unavailable'));
    const view = render(<SdrDiagnosticsPage />);
    expect(await screen.findByText(/si usa solo con il motore di Aurora/)).toBeInTheDocument();
    view.unmount();
    vi.mocked(getSdrSettings).mockResolvedValue({ settings: clone(DEFAULTS), defaults: clone(DEFAULTS) });
    render(<SdrHelpPage />);
    expect(await screen.findByText(/Aurora riceve senza radio né scheda audio/)).toBeInTheDocument();
  });
});

describe('rtl-sdr rules', () => {
  it('check the values like the engine', () => {
    expect(validateSdr(DEFAULTS)).toEqual({});
    expect(Object.keys(validateSdr({ ...DEFAULTS, gain_db: 49.7, ppm: 1.5, offset_hz: 1_000_001, digital_gain_db: Number.NaN }))).toEqual(['gain_db', 'ppm', 'offset_hz', 'digital_gain_db']);
    const g = clone(DEFAULTS);
    g.groups.digital.high_hz = 6001;
    g.groups.other = { agc: 'off', low_hz: 1000, high_hz: 1100 };
    expect(Object.keys(validateSdr(g))).toEqual(['groups.digital', 'groups.other']);
    expect(Object.keys(validateSdr({ ...DEFAULTS, cw: { ...DEFAULTS.cw, pitch_hz: 300, width_hz: 1500 }, squelch: { enabled: true, level_db: 5 }, names: { a: 'x'.repeat(41) } }))).toEqual(['cw', 'squelch', 'names']);
    // FM larga: lo spostamento ammesso si stringe
    expect(offsetLimitHz(2_400_000, false)).toBe(1_000_000);
    expect(offsetLimitHz(1_920_000, true)).toBe(850_000);
    expect(Object.keys(validateSdr({ ...DEFAULTS, sample_rate: 1_920_000, offset_hz: 900_000, fm: { ...DEFAULTS.fm, wide: true } }))).toEqual(['offset_hz']);
  });

  it('check the second-round values like the engine', () => {
    const c = clone(DEFAULTS);
    c.clean.notch = { ...c.clean.notch, auto: true, groups: { digital: true, voice: true, other: true } };
    c.clean.nb.level = 101;
    expect(Object.keys(validateSdr(c))).toEqual(['clean.nb', 'clean.notch']);
    const m = clone(DEFAULTS);
    m.multi = { enabled: true, assignments: [{ serial: 'A', bands: ['20m'] }, { serial: 'B', bands: ['20m'] }] };
    m.rtl_tcp = { enabled: true, host: 'bad host!', port: 0, name: '' };
    m.recording.folder = 'relativa';
    m.memories = [{ name: 'x', freq_hz: 50, mode: 'USB' }];
    m.scanner.dwell_ms = 100;
    expect(Object.keys(validateSdr(m))).toEqual(['rtl_tcp', 'multi', 'recording', 'memories', 'scanner']);
    const ok = clone(DEFAULTS);
    ok.multi = { enabled: true, assignments: [{ serial: 'A', bands: ['20m', '40m'] }, { serial: 'B', bands: ['2m'] }] };
    ok.recording.folder = 'C:\\SDR';
    ok.memories = [{ name: 'Faro', freq_hz: 28_200_000, mode: 'cw' }];
    expect(validateSdr(ok)).toEqual({});
  });

  it('judge the level and place it on the bar', () => {
    expect(levelZone(-50, 0)).toBe('low');
    expect(levelZone(-25, 0)).toBe('good');
    expect(levelZone(-25, 0.01)).toBe('high');
    expect(levelZone(-5, 0)).toBe('high');
    expect(levelPercent(-60)).toBe(0);
    expect(levelPercent(-30)).toBe(50);
    expect(levelPercent(5)).toBe(100);
  });

  it('reset only one section and find shared serial numbers', () => {
    const mine = { ...clone(ON), ppm: 3, digital_gain_db: 7, monitor: { enabled: true, device: 'X', level: 0.9 }, groups: { ...clone(DEFAULTS).groups, voice: { agc: 'fast' as const, low_hz: 1, high_hz: 900 } } };
    expect(resetModeGroups(mine, DEFAULTS).groups).toEqual(DEFAULTS.groups);
    const audio = resetSection(mine, DEFAULTS, 'audio');
    expect(audio.monitor).toEqual(DEFAULTS.monitor);
    expect(audio.ppm).toBe(3);
    expect(audio.enabled).toBe(true);
    expect(resetSection(mine, DEFAULTS, 'tuning').ppm).toBe(0);
    const withMem = { ...mine, memories: [{ name: 'a', freq_hz: 7_074_000, mode: 'USB' }] };
    expect(resetSection(withMem, DEFAULTS, 'tuning').memories).toHaveLength(1);
    expect(duplicateSerials([{ index: 0, name: 'a', serial: '1' }, { index: 1, name: 'b', serial: '1' }, { index: 2, name: 'c', serial: null }])).toEqual(['1']);
  });
});
