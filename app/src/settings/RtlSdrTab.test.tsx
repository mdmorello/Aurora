import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render as rtlRender, screen, waitFor } from '@testing-library/react';
import type { ReactElement } from 'react';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('../api/client', async (original) => {
  const real = await original<typeof import('../api/client')>();
  return { ...real, getSdrStatus: vi.fn(), getSdrSettings: vi.fn(), putSdrSettings: vi.fn(), postSdrTest: vi.fn() };
});
import { ApiError, getSdrSettings, getSdrStatus, postSdrTest, putSdrSettings, type SdrSettings, type SdrStatus, type SdrTestReport } from '../api/client';
import { duplicateSerials, levelPercent, levelZone, resetModeGroups, validateSdr } from '../lib/rtlsdr';
import { RtlSdrTab } from './RtlSdrTab';

function render(ui: ReactElement) {
  return rtlRender(<QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>{ui}</QueryClientProvider>);
}

const DEFAULTS: SdrSettings = {
  gain_db: null,
  ppm: 0,
  bias_tee: false,
  offset_hz: 50_000,
  serial: null,
  digital_gain_db: 0,
  groups: { digital: { agc: 'off', low_hz: 50, high_hz: 4000 }, voice: { agc: 'slow', low_hz: 200, high_hz: 2900 }, other: { agc: 'slow', low_hz: 50, high_hz: 4000 } },
};

const STATUS: SdrStatus = {
  state: 'connected',
  device: 'RTL-SDR Blog V4 (R828D)',
  branch: 'hf_converter',
  message: null,
  dial_hz: 14_074_000,
  mode: 'usb',
  devices: ['RTL-SDR (RTLSDRBlog Blog V4)'],
  dongles: [{ index: 0, name: 'RTLSDRBlog Blog V4', serial: '00000001' }],
  level_dbfs: -24.5,
  clipped: 0,
  samples: 2_400_000,
};

const clone = (s: SdrSettings): SdrSettings => JSON.parse(JSON.stringify(s)) as SdrSettings;

describe('RtlSdrTab', () => {
  beforeEach(() => {
    vi.mocked(getSdrStatus).mockReset().mockResolvedValue(STATUS);
    vi.mocked(getSdrSettings).mockReset().mockResolvedValue({ settings: clone(DEFAULTS), defaults: clone(DEFAULTS) });
    vi.mocked(putSdrSettings).mockReset().mockImplementation(async (s) => ({ settings: s, applied: { live: true, reopened: false } }));
    vi.mocked(postSdrTest).mockReset();
  });

  it('shows state, tuning, branch with its explanation, the level meter and the dongles', async () => {
    render(<RtlSdrTab />);
    expect(await screen.findByText('RTL-SDR collegata: RTL-SDR Blog V4 (R828D) (convertitore HF)')).toBeInTheDocument();
    expect(screen.getByText('14.074 MHz in USB')).toBeInTheDocument();
    expect(screen.getByText(/la V4 sposta da sola le onde corte/)).toBeInTheDocument();
    const meter = screen.getByRole('meter', { name: 'Livello all’ingresso' });
    expect(meter).toHaveAttribute('aria-valuetext', 'Buono');
    expect(meter).toHaveAttribute('aria-valuenow', '-24');
    expect(screen.getAllByText(/RTLSDRBlog Blog V4 ·/).length).toBe(2);
    // driver: su Windows i passi di Zadig
    expect(screen.getByText(/Zadig da zadig.akeo.ie/)).toBeInTheDocument();
    // guadagno automatico: il cursore e' spento
    expect(screen.getByRole('checkbox', { name: 'Guadagno automatico' })).toBeChecked();
    expect(screen.getByRole('slider', { name: /^Guadagno$/ })).toBeDisabled();
  });

  it('asks to choose the input when the receiver is off and says when the engine has no receiver', async () => {
    vi.mocked(getSdrStatus).mockResolvedValue({ ...STATUS, state: 'off', branch: null, level_dbfs: null });
    const view = render(<RtlSdrTab />);
    expect(await screen.findByText(/Il ricevitore si accende quando/)).toBeInTheDocument();
    expect(screen.getByText('Nessuna misura: il ricevitore è spento.')).toBeInTheDocument();
    view.unmount();
    vi.mocked(getSdrSettings).mockRejectedValue(new ApiError(404, 'sdr_unavailable'));
    render(<RtlSdrTab />);
    expect(await screen.findByText(/si usa solo con il motore di Aurora/)).toBeInTheDocument();
  });

  it('saves a manual gain by itself and says it was applied', async () => {
    render(<RtlSdrTab />);
    fireEvent.click(await screen.findByRole('checkbox', { name: 'Guadagno automatico' }));
    const slider = screen.getByRole('slider', { name: /^Guadagno$/ });
    expect(slider).toBeEnabled();
    fireEvent.change(slider, { target: { value: '32.8' } });
    await waitFor(() => expect(putSdrSettings).toHaveBeenCalled());
    expect(vi.mocked(putSdrSettings).mock.calls.at(-1)?.[0].gain_db).toBe(32.8);
    expect(await screen.findByText('Salvato e applicato.')).toBeInTheDocument();
  });

  it('marks a wrong value and does not save it', async () => {
    render(<RtlSdrTab />);
    const ppm = await screen.findByRole('spinbutton', { name: 'Correzione della frequenza (ppm)' });
    fireEvent.change(ppm, { target: { value: '500' } });
    expect(screen.getByText('Fuori dai limiti: da -200 a 200.')).toBeInTheDocument();
    expect(screen.getByText(/Correggi i valori segnati/)).toBeInTheDocument();
    const low = screen.getByRole('spinbutton', { name: /Fonia.*da$/ });
    fireEvent.change(low, { target: { value: '2800' } });
    expect(screen.getByText(/Banda non valida/)).toBeInTheDocument();
    await new Promise((r) => setTimeout(r, 800));
    expect(putSdrSettings).not.toHaveBeenCalled();
  });

  it('warns clearly when the bias-T is turned on', async () => {
    render(<RtlSdrTab />);
    const bias = await screen.findByRole('checkbox', { name: 'Bias-T (alimentazione sull’antenna)' });
    fireEvent.click(bias);
    const alerts = screen.getAllByRole('alert');
    expect(alerts.some((a) => /non collegare antenne in corto in continua/.test(a.textContent ?? ''))).toBe(true);
    await waitFor(() => expect(vi.mocked(putSdrSettings).mock.calls.at(-1)?.[0].bias_tee).toBe(true));
  });

  it('restores the defaults of the mode groups and leaves the rest alone', async () => {
    const mine = clone(DEFAULTS);
    mine.gain_db = 20;
    mine.digital_gain_db = 9;
    mine.groups.voice = { agc: 'fast', low_hz: 100, high_hz: 3500 };
    vi.mocked(getSdrSettings).mockResolvedValue({ settings: mine, defaults: clone(DEFAULTS) });
    render(<RtlSdrTab />);
    const agc = await screen.findByRole('combobox', { name: 'Fonia (USB, LSB, SSB, AM, FM) · AGC' });
    expect(agc).toHaveValue('fast');
    fireEvent.click(screen.getByRole('button', { name: 'Ripristina valori di base' }));
    expect(agc).toHaveValue('slow');
    await waitFor(() => expect(putSdrSettings).toHaveBeenCalled());
    const sent = vi.mocked(putSdrSettings).mock.calls.at(-1)?.[0];
    expect(sent?.groups).toEqual(DEFAULTS.groups);
    expect(sent?.digital_gain_db).toBe(0);
    expect(sent?.gain_db).toBe(20);
  });

  it('runs the test and explains the first failed step', async () => {
    const report: SdrTestReport = { found: 'ok', opened: 'failed', samples: 'skipped', level: 'skipped', level_hint: null, level_dbfs: null, clipped: null, device: null, branch: null, rate: null, live: false, message: 'chiavetta SDR gia\' in uso' };
    vi.mocked(postSdrTest).mockResolvedValue(report);
    render(<RtlSdrTab />);
    fireEvent.click(await screen.findByRole('button', { name: 'Prova la chiavetta' }));
    await screen.findByText(/La chiavetta c’è ma non si apre/);
    expect(screen.getByText(/Messaggio del driver: chiavetta SDR gia' in uso/)).toBeInTheDocument();
    expect(screen.getByText('Si apre').closest('li')).toHaveClass('rtl-step--failed');
    vi.mocked(postSdrTest).mockResolvedValue({ ...report, opened: 'ok', samples: 'ok', level: 'ok', level_hint: 'good', level_dbfs: -22, clipped: 0, device: 'RTL-SDR Blog V4 (R828D)', rate: 2_400_000, message: null });
    fireEvent.click(screen.getByRole('button', { name: 'Prova la chiavetta' }));
    expect(await screen.findByText('Tutto a posto: RTL-SDR Blog V4 (R828D), 2.40 milioni di campioni al secondo.')).toBeInTheDocument();
  });

  it('says why the test did not run (for example not from this PC)', async () => {
    vi.mocked(postSdrTest).mockRejectedValue(new ApiError(403, 'local_only'));
    render(<RtlSdrTab />);
    fireEvent.click(await screen.findByRole('button', { name: 'Prova la chiavetta' }));
    expect(await screen.findByText('Prova non riuscita: local_only')).toBeInTheDocument();
  });

  it('warns about a chosen dongle that is not plugged in and about shared serial numbers', async () => {
    vi.mocked(getSdrSettings).mockResolvedValue({ settings: { ...clone(DEFAULTS), serial: '00000009' }, defaults: clone(DEFAULTS) });
    vi.mocked(getSdrStatus).mockResolvedValue({ ...STATUS, dongles: [STATUS.dongles![0]!, { index: 1, name: 'Generic RTL2832U', serial: '00000001' }] });
    render(<RtlSdrTab />);
    expect(await screen.findByText(/La chiavetta scelta \(n\/s 00000009\) non è collegata/)).toBeInTheDocument();
    expect(screen.getByText(/stesso numero di serie \(00000001\)/)).toBeInTheDocument();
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
    expect(validateSdr({ ...DEFAULTS, gain_db: 0 })).toEqual({});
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

  it('reset only the mode groups and find shared serial numbers', () => {
    const mine = { ...clone(DEFAULTS), ppm: 3, digital_gain_db: 7, groups: { ...clone(DEFAULTS).groups, voice: { agc: 'fast' as const, low_hz: 1, high_hz: 900 } } };
    const back = resetModeGroups(mine, DEFAULTS);
    expect(back.groups).toEqual(DEFAULTS.groups);
    expect(back.ppm).toBe(3);
    expect(back.digital_gain_db).toBe(0);
    expect(duplicateSerials([{ index: 0, name: 'a', serial: '1' }, { index: 1, name: 'b', serial: '1' }, { index: 2, name: 'c', serial: null }])).toEqual(['1']);
  });
});
