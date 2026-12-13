import { useQuery } from '@tanstack/react-query';
import { getAudioDevices, getSdrStatus, type SdrStatus } from '../api/client';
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
    case 'disabled':
      return t('aud.sdr.disabled');
    case 'held':
      return t('aud.sdr.held');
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
  return <Message kind={status.data.state === 'connected' || status.data.state === 'held' ? 'note' : 'alert'}>{sdrStatusText(status.data, t)}</Message>;
}

/**
 * «SOVRACCARICO» accanto al livello d'ingresso (barra sotto il waterfall) quando l'ingresso in uso e' la chiavetta RTL-SDR e il segnale
 * e' troppo forte. Si chiede lo stato solo con l'ingresso RTL-SDR in uso: altrimenti nessuna richiesta.
 */
export function SdrOverloadBadge() {
  const t = useT();
  const devices = useQuery({ queryKey: ['audio-devices'], queryFn: getAudioDevices, retry: false, staleTime: 30_000 });
  const enabled = isSdrInput(devices.data?.input_in_use ?? '');
  const status = useQuery({ queryKey: ['sdr-status'], queryFn: getSdrStatus, retry: false, refetchInterval: 2000, enabled });
  if (!enabled || !status.data?.overload) return null;
  return (
    <span className="sdrb-overload" role="status" title={t('sdrb.overload.text')}>
      {t('sdrb.overload')}
    </span>
  );
}
