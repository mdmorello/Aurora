import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { render as rtlRender, screen } from '@testing-library/react';
import type { ReactElement } from 'react';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('../api/client', async (original) => {
  const real = await original<typeof import('../api/client')>();
  return { ...real, getSdrStatus: vi.fn() };
});
import { getSdrStatus, type SdrStatus } from '../api/client';
import { isSdrInput, SdrStatusLine } from './SdrStatusLine';

function render(ui: ReactElement) {
  return rtlRender(<QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>{ui}</QueryClientProvider>);
}

const base: SdrStatus = { state: 'off', device: null, branch: null, message: null, dial_hz: 14_074_000, mode: 'usb', devices: [] };

describe('SdrStatusLine', () => {
  beforeEach(() => {
    vi.mocked(getSdrStatus).mockReset();
  });

  it('recognises the RTL-SDR input by its prefix', () => {
    expect(isSdrInput('RTL-SDR (Blog V4)')).toBe(true);
    expect(isSdrInput(' rtl-sdr (x)')).toBe(true);
    expect(isSdrInput('TCI (dalla radio)')).toBe(false);
  });

  it('shows the dongle name and the branch when connected', async () => {
    vi.mocked(getSdrStatus).mockResolvedValue({ ...base, state: 'connected', device: 'RTLSDRBlog Blog V4', branch: 'hf_converter' });
    render(<SdrStatusLine input="RTL-SDR (RTLSDRBlog Blog V4)" />);
    expect(await screen.findByText('RTL-SDR collegata: RTLSDRBlog Blog V4 (convertitore HF)')).toBeInTheDocument();
    expect(screen.getByRole('status')).toBeInTheDocument();
  });

  it('says when no dongle is plugged in and when it retries after a disconnect', async () => {
    vi.mocked(getSdrStatus).mockResolvedValue({ ...base, state: 'no_device', message: 'nessuna chiavetta SDR trovata' });
    const view = render(<SdrStatusLine input="RTL-SDR (Blog V3)" />);
    expect(await screen.findByRole('alert')).toHaveTextContent('RTL-SDR: nessuna chiavetta collegata, riprovo ogni 2 secondi');
    view.unmount();
    vi.mocked(getSdrStatus).mockResolvedValue({ ...base, state: 'retrying', message: 'chiavetta SDR scollegata' });
    render(<SdrStatusLine input="RTL-SDR (Blog V3)" />);
    expect(await screen.findByRole('alert')).toHaveTextContent('RTL-SDR scollegata, riprovo ogni 2 secondi: chiavetta SDR scollegata');
  });

  it('stays hidden and asks nothing for the other inputs', () => {
    render(<SdrStatusLine input="Microfono USB" />);
    expect(screen.queryByRole('status')).toBeNull();
    expect(screen.queryByRole('alert')).toBeNull();
    expect(getSdrStatus).not.toHaveBeenCalled();
  });
});
