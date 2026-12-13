import { useQuery } from '@tanstack/react-query';
import { getSdrStatus, type SdrStatus } from '../api/client';
import { useT, type Key, type T } from '../i18n';
import { Message } from './layout';

/** L'ingresso scelto e' la chiavetta RTL-SDR (il nome tra parentesi cambia con la chiavetta). */
export function isSdrInput(name: string): boolean {
  return name.trim().toUpperCase().startsWith('RTL-SDR');
}

/** Il testo dello stato della chiavetta, nella lingua scelta. */
export function sdrStatusText(s: SdrStatus, t: T): string {
  const reason = s.message ?? '';
  switch (s.state) {
    case 'connected':
      return t('aud.sdr.connected', { device: s.device ?? 'RTL-SDR', branch: s.branch ? t(`aud.sdr.branch.${s.branch}` as Key) : '' });
    case 'opening':
      return t('aud.sdr.opening');
    case 'no_device':
      return t('aud.sdr.noDevice');
    case 'retrying':
      return t('aud.sdr.retrying', { reason });
    case 'failed':
      return t('aud.sdr.failed', { reason });
    default:
      return t('aud.sdr.off');
  }
}

/** Lo stato della chiavetta RTL-SDR sotto l'ingresso della scheda Audio, solo quando l'ingresso scelto e' la chiavetta. */
export function SdrStatusLine({ input }: { input: string }) {
  const t = useT();
  const enabled = isSdrInput(input);
  const status = useQuery({ queryKey: ['sdr-status'], queryFn: getSdrStatus, retry: false, refetchInterval: 2000, enabled });
  if (!enabled || !status.data) return null;
  return <Message kind={status.data.state === 'connected' ? 'note' : 'alert'}>{sdrStatusText(status.data, t)}</Message>;
}
