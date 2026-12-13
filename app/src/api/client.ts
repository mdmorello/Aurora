import type { TransverterConfig } from '../lib/transverter';
import { AutomationCountriesSchema, AutomationStateSchema, type AutomationRules, type AutomationState } from './automation';
import type { PotaSpot } from '../lib/potaSpots';
import { historyParams, type HistoryFilter } from '../lib/history';
import type { Wishlist } from '../lib/wishlist';
import { DigiSignalSchema, EngineSettingsSchema, FilesCheckSchema, HealthSchema, SpotResultSchema, UploadTestSchema, WavelogStationsSchema, type DigiSignal, type EngineSettings, type FoxLogEntry, type WavelogStation, type FilesCheck, type Health, type SpotResult, type WantedAlert } from './schemas';
import { parseEngineTx, useEngineTx } from '../state/engineTx';
import { parseControlValues, useControlValues } from '../state/controlValues';
import { dxccQueryString, type DxccMatrix, type DxccQuery } from '../lib/dxccCard';
import { inOrder } from '../lib/listenWhileOpen';
import { sendUiSnapshot } from '../lib/uiDiagnostics';
import { browserStorage } from '../lib/theme';
import { restoreSession, saveToken } from '../lib/savedSession';

const BASE = '/api/v1';

export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    readonly retryAfterSecs?: number,
    /** Il testo d'errore gia' tradotto che manda il core, se c'e' (per esempio il CAT). */
    readonly detail?: string,
  ) {
    super(`${status} ${code}`);
    this.name = 'ApiError';
  }
}

async function request(path: string, init?: RequestInit): Promise<Response> {
  const response = await fetch(BASE + path, { credentials: 'include', ...init });
  if (!response.ok) {
    let code = 'error';
    let detail: string | undefined;
    try {
      const body: unknown = await response.json();
      if (body && typeof body === 'object' && 'error' in body && typeof body.error === 'string') code = body.error;
      if (body && typeof body === 'object' && 'message' in body && typeof body.message === 'string' && body.message !== '') detail = body.message;
    } catch {
      // corpo assente o non JSON: resta il codice generico
    }
    const retry = Number(response.headers.get('retry-after'));
    throw new ApiError(response.status, code, Number.isFinite(retry) && retry > 0 ? retry : undefined, detail);
  }
  return response;
}

function jsonInit(body: unknown): RequestInit {
  return { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) };
}

export async function getHealth(): Promise<Health> {
  return HealthSchema.parse(await (await request('/health')).json());
}

/**
 * Il dispositivo e' associato? Solo un 401 vuol dire "no"; ogni altro errore e' un problema di rete.
 * Se il cookie manca ma c'e' la copia della chiave salvata dopo l'associazione, si chiede al PC di rimettere il cookie e si riprova.
 */
export async function checkSession(): Promise<boolean> {
  const devices = () => fetch(`${BASE}/devices`, { credentials: 'include' });
  let response = await devices();
  if (response.status === 401 && (await restoreSession(browserStorage(), (u, i) => fetch(u, i), BASE))) response = await devices();
  if (response.status === 401) return false;
  if (!response.ok) throw new ApiError(response.status, 'error');
  return true;
}

export async function postHalt(): Promise<void> {
  await request('/commands/halt-tx', { method: 'POST' });
}

/** Le chiamate e il CQ dalla pagina Contest lo dicono al motore: solo quei QSO entrano nel log del contest. */
const fromContest = (init: RequestInit, contest: boolean): RequestInit => (contest ? { ...init, headers: { ...(init.headers as Record<string, string>), 'x-aurora-origine': 'contest' } } : init);

export async function postReply(decodeId: number, contest = false): Promise<void> {
  await request('/commands/reply', fromContest(jsonInit({ decode_id: decodeId }), contest));
}

/** Tasto destro su una stazione: in coda per il prossimo QSO (o subito, se non ce n'e' uno in corso); di nuovo la toglie. */
export async function postQueueReply(decodeId: number): Promise<void> {
  await request('/commands/queue-reply', jsonInit({ decode_id: decodeId }));
}

export async function finishPairing(code: string, deviceName: string): Promise<void> {
  const response = await request('/pair/finish', jsonInit({ code, device_name: deviceName }));
  // il PC manda anche la chiave nel corpo: se il telefono perde il cookie la si usa per rimetterlo (vedi lib/savedSession)
  try {
    const body: unknown = await response.json();
    if (body && typeof body === 'object' && 'token' in body) saveToken(browserStorage(), body.token);
  } catch {
    // PC con una versione vecchia (204 senza corpo): resta solo il cookie
  }
}

export async function getAutomation(): Promise<AutomationState> {
  return AutomationStateSchema.parse(await (await request('/automation')).json());
}

/** I paesi di cty.dat per le esclusioni dell'automazione (vuoto senza cty.dat). */
export async function getAutomationCountries(): Promise<string[]> {
  return AutomationCountriesSchema.parse(await (await request('/automation/countries')).json()).countries;
}

export interface AutomationChange {
  enabled?: boolean;
  mode?: 'dry_run' | 'live';
  rules?: AutomationRules;
  accept_license_notice?: boolean;
}

export async function putAutomation(change: AutomationChange): Promise<AutomationState> {
  const init = { ...jsonInit(change), method: 'PUT' };
  return AutomationStateSchema.parse(await (await request('/automation', init)).json());
}

/**
 * I filtri di Attivita' di banda vanno anche ad Aurora: le Automazioni non rispondono mai alle stazioni che nascondono.
 * Senza server (o con il dispositivo non associato) non succede nulla: ci riprova al prossimo cambio.
 */
export async function putBandFilters(filters: unknown): Promise<void> {
  try {
    await request('/band-filters', { ...jsonInit(filters), method: 'PUT' });
  } catch {
    // il core li rilegge comunque dalle preferenze salvate al prossimo avvio
  }
}

export interface StationInfo {
  engine?: string;
  tx_allowed: boolean;
  rig_control?: boolean;
  /** Niente radio comandabile: le bande cambiano solo la frequenza di Aurora (la radio si sposta a mano). */
  manual_dial?: boolean;
  udp_listen: string;
  udp_forward: string[];
  export_udp: string[];
  export_file: string | null;
  audio_device: string | null;
  cty_loaded: number;
  worked_qsos: number;
  limits: { max_consecutive_cycles: number; max_per_day: number; dead_man_secs: number; run_unattended: boolean };
}

export async function getStationInfo(): Promise<StationInfo> {
  return (await (await request('/station-info')).json()) as StationInfo;
}

export async function postFreeText(text: string, send: boolean): Promise<void> {
  await request('/commands/free-text', jsonInit({ text, send }));
}

/** I campi «DX Call» e «Locatore» scritti a mano (vuoti = nessun DX). */
export async function postDx(call: string, grid: string): Promise<void> {
  await request('/commands/dx', jsonInit({ call, grid }));
}

/** Il rapporto da inviare scelto a mano, in dB (-50..+49). */
export async function postReport(db: number): Promise<void> {
  await request('/commands/report', jsonInit({ db }));
}

/** «Tune»: portante sulla frequenza Tx per un periodo (on) o ferma (off). */
export async function postTune(on: boolean): Promise<void> {
  await request('/commands/tune', jsonInit({ on }));
}

/** Un comando della pagina Fox: select (in coda), unqueue, drop (chiude un QSO), options, reset. */
export async function postFox(body: { action: 'select' | 'unqueue' | 'drop' | 'options' | 'reset' | 'otp'; call?: string; top?: boolean; slots?: number; more_cqs?: boolean; cq?: string; free_text?: string | null; auto_queue?: boolean; ultra?: boolean; seed?: string | null; interval?: number; keep_seed?: boolean }): Promise<void> {
  await request('/fox', jsonInit(body));
}

/** Il Fox log nella coda dell'invio diretto a Club Log (serve Club Log acceso nelle impostazioni); restituisce quanti QSO sono entrati. */
export async function postFoxClublog(qsos: FoxLogEntry[]): Promise<number> {
  const body: unknown = await (await request('/fox/clublog', jsonInit({ qsos }))).json();
  return body && typeof body === 'object' && 'queued' in body && typeof body.queued === 'number' ? body.queued : 0;
}

/** «Log QSO» a mano. */
export async function postLogQso(): Promise<void> {
  await request('/commands/log-qso', { method: 'POST' });
}

export async function postCq(modifier: string, contest = false): Promise<void> {
  await request('/commands/cq', fromContest(jsonInit({ modifier }), contest));
}

/** Sceglie a mano il messaggio Tx (1-6) da cui il motore parte, come il pallino accanto ai messaggi. */
export async function postTxMessage(n: number): Promise<void> {
  await request('/commands/tx-message', jsonInit({ n }));
}

/** Scrive a mano il testo del messaggio Tx `n` (1-6): resta finche' i messaggi non si rigenerano; vuoto torna lo standard. */
export async function postTxText(n: number, text: string): Promise<void> {
  await request('/commands/tx-text', jsonInit({ n, text }));
}

export async function postTxFrequency(hz: number): Promise<void> {
  await request('/commands/tx-frequency', jsonInit({ hz }));
}

/** Risponde con la frequenza impostata (`dial_hz`), cosi' la pagina la mostra subito. */
/** Clic destro sulla barra delle bande: la voce successiva dell'elenco del Band Hopping, subito. */
export async function postBandHopNext(): Promise<void> {
  await request('/commands/band-hop-next', jsonInit({}));
}

/** Le stazioni Wavelog/Cloudlog della chiave salvata, lette dal server (solo dalla rete di casa). */
export async function postWavelogStations(url: string): Promise<WavelogStation[]> {
  return WavelogStationsSchema.parse(await (await request('/qso-upload/wavelog-stations', jsonInit({ url }))).json()).stations;
}

export async function postBand(band: string): Promise<{ dial_hz?: number }> {
  return (await (await request('/commands/band', jsonInit({ band }))).json()) as { dial_hz?: number };
}

/** Porta la radio su una frequenza esatta (Hz), come per uno spot del cluster. */
/** Porta la radio su una frequenza. `receiveOnly`: solo ascolto (stazioni meteo WEFAX, fuori dalle bande dei radioamatori, da 1,6 a 30 MHz). */
export async function postFrequency(hz: number, receiveOnly = false): Promise<{ dial_hz?: number }> {
  return (await (await request('/commands/frequency', jsonInit(receiveOnly ? { hz, receive_only: true } : { hz }))).json()) as { dial_hz?: number };
}

/** Esito di uno spot con il modo della radio (#175): la frequenza e' cambiata; `radio_mode_error` dice perche' il modo no. */
export interface SpotTuneResult {
  dial_hz?: number;
  radio_mode?: string;
  radio_mode_error?: 'unsupported' | 'not_connected' | 'rig_error';
  radio_mode_detail?: string;
}

/** Porta la radio sulla frequenza di uno spot e nel suo modo (USB, LSB, CW, FM, AM): «Al clic su uno spot imposta anche il modo della radio». */
export async function postFrequencyWithRadioMode(hz: number, radioMode: string): Promise<SpotTuneResult> {
  return (await (await request('/commands/frequency', jsonInit({ hz, radio_mode: radioMode }))).json()) as SpotTuneResult;
}

export async function postMode(mode: string): Promise<void> {
  await request('/commands/mode', jsonInit({ mode }));
}

export async function postRxFrequency(hz: number): Promise<void> {
  await request('/commands/rx-frequency', jsonInit({ hz }));
}

/** Regione IARU di una riga della tabella delle frequenze (come in JTDX). */
export type IaruRegion = 'ALL' | 'R1' | 'R2' | 'R3';

export interface FrequencyEntry {
  band: string;
  mode: string;
  hz: number;
  /** Dove vale la riga: tutte le regioni (`ALL`) o una sola. */
  region: IaruRegion;
  /** Riga `predefinita`: quella che la banda sceglie da sola; le altre sono alternative. */
  preferred: boolean;
}

export async function getFrequencies(): Promise<FrequencyEntry[]> {
  return (await (await request('/frequencies')).json()) as FrequencyEntry[];
}

/** La tabella iniziale di JTDX (FT8 e FT4), con le righe di ogni regione. */
export async function getFrequencyDefaults(): Promise<FrequencyEntry[]> {
  return (await (await request('/frequencies/defaults')).json()) as FrequencyEntry[];
}

export async function putFrequencies(entries: FrequencyEntry[]): Promise<void> {
  await request('/frequencies', { ...jsonInit(entries), method: 'PUT' });
}

export interface ScheduleEntry {
  hour: number;
  minute: number;
  band: string;
}

export interface ScheduleState {
  enabled: boolean;
  entries: ScheduleEntry[];
}

export async function getSchedule(): Promise<ScheduleState> {
  return (await (await request('/schedule')).json()) as ScheduleState;
}

export async function putSchedule(state: ScheduleState): Promise<void> {
  await request('/schedule', { ...jsonInit(state), method: 'PUT' });
}

/** `mdns`: l'indirizzo fisso in casa (`http://aurora.local:8787`), se l'annuncio e' attivo. */
export async function getAccess(): Promise<{ open: boolean; mdns?: string | null }> {
  return (await (await request('/access')).json()) as { open: boolean; mdns?: string | null };
}

export async function putAccess(open: boolean): Promise<void> {
  await request('/access', { ...jsonInit({ open }), method: 'PUT' });
}

export interface PairingSettings {
  code_ttl_secs: number;
  min_secs: number;
  max_secs: number;
}

export async function getPairingSettings(): Promise<PairingSettings> {
  return (await (await request('/pairing-settings')).json()) as PairingSettings;
}

export async function putPairingSettings(codeTtlSecs: number): Promise<void> {
  await request('/pairing-settings', { ...jsonInit({ code_ttl_secs: codeTtlSecs }), method: 'PUT' });
}

export interface PairedDevice {
  id: number;
  name: string;
  created_at: number;
}

export async function getDevices(): Promise<PairedDevice[]> {
  return (await (await request('/devices')).json()) as PairedDevice[];
}

export async function revokeDevice(id: number): Promise<void> {
  await request(`/devices/${id}`, { method: 'DELETE' });
}

export interface PairingOffer {
  code: string;
  expires_in: number;
  qr_svg: string;
  /** Il link del QR: `http://<IP>:8787/#/associa?codice=...&nome=aurora.local`. */
  link?: string | null;
  /** Gli indirizzi con cui il telefono raggiunge Aurora (IP della rete di casa e nome mDNS). */
  addresses?: string[];
  /** Ogni indirizzo con il suo link e il suo QR (il primo e' quello del QR grande); `kind`: wifi, cable, mdns, virtual, other. */
  options?: { url: string; link: string; kind: string; qr_svg: string | null }[];
  mdns?: string | null;
}

/** Un codice nuovo con il QR; il link punta all'indirizzo da cui si sta guardando la pagina. */
/** Rete del PC per l'associazione del telefono (solo dal PC). */
export interface NetworkCheck {
  ssid: string | null;
  category: string | null;
  firewall_allowed: boolean | null;
  addresses: [string, string][];
}

export async function getNetworkCheck(): Promise<NetworkCheck> {
  return (await (await request('/lan/check')).json()) as NetworkCheck;
}

/** Aggiunge la regola del firewall di Windows per Aurora (Windows chiede la conferma). */
export async function allowFirewall(): Promise<void> {
  await request('/lan/allow', { method: 'POST' });
}

export async function startPairing(baseUrl: string): Promise<PairingOffer> {
  return (await (await request('/pair/start', jsonInit({ base_url: baseUrl }))).json()) as PairingOffer;
}

export interface OutputLevelState {
  attenuation_db: number;
  min_db: number;
  max_db: number;
}

export async function getOutputLevel(): Promise<OutputLevelState> {
  return (await (await request('/output-level')).json()) as OutputLevelState;
}

export async function putOutputLevel(attenuationDb: number): Promise<void> {
  await request('/output-level', { ...jsonInit({ attenuation_db: attenuationDb }), method: 'PUT' });
}

/** Il volume di registrazione di Windows dell'ingresso audio e la regolazione automatica (AUTO). */
export interface InputLevelState {
  device: string;
  volume_pct: number;
  auto: boolean;
}

export async function getInputLevel(): Promise<InputLevelState> {
  return (await (await request('/input-level')).json()) as InputLevelState;
}

/** Con un volume scelto a mano AUTO si spegne, salvo che lo stesso invio lo riaccenda. */
export async function putInputLevel(change: { volume_pct?: number; auto?: boolean }): Promise<InputLevelState> {
  const body = (await (await request('/input-level', { ...jsonInit(change), method: 'PUT' })).json()) as { status: InputLevelState };
  return body.status;
}

/** Un messaggio dello storico (la riga com'e' nel core). */
export interface HistoryRow {
  id: number;
  ts_ms: number;
  band: string | null;
  mode: string;
  dial_hz: number;
  freq_hz: number;
  snr: number;
  dt: number;
  text: string;
  call: string | null;
  country: string | null;
  continent: string | null;
  tag: string | null;
  /** Ultimo invio a LoTW di chi trasmette (`AAAA-MM-GG`), calcolato a ogni lettura con l'elenco di adesso. */
  lotw_last_upload?: string | null;
}

export interface HistoryPage {
  total: number;
  rows: HistoryRow[];
}

export interface HistoryStats {
  total: number;
  oldest_ms: number | null;
  calls: number;
}

export async function getHistory(filter: HistoryFilter, offset: number, limit: number): Promise<HistoryPage> {
  const params = historyParams(filter, offset, limit, Date.now());
  return (await (await request(`/history?${params.toString()}`)).json()) as HistoryPage;
}

export async function getHistoryStats(): Promise<HistoryStats> {
  return (await (await request('/history/stats')).json()) as HistoryStats;
}

export async function clearHistory(): Promise<void> {
  await request('/history', { method: 'DELETE' });
}

/** Quali servizi online sono accesi (PSK Reporter, propagazione). */
export interface OnlineSettings {
  psk: boolean;
  solar: boolean;
  /** Calendario delle DXpedition da NG3K. */
  dxped?: boolean;
  /** Spot pubblici degli attivatori POTA (spenti di fabbrica, dalla pagina «CQ speciali»). */
  pota?: boolean;
  /** Doppioni POTA per chi caccia i parchi (spento di fabbrica). */
  pota_dupes?: boolean;
  /** Wait and Pounce richiama chi ha cambiato parco negli spot POTA (spento di fabbrica, solo con `pota` acceso, #176). */
  pota_park_dupes?: boolean;
  /** Autospot POTA dell'attivatore (spento di fabbrica): permette «Spotta ora». */
  pota_spot?: boolean;
  /** Rimanda lo spot quando cambiano frequenza o modo (spento di fabbrica). */
  pota_spot_auto?: boolean;
  /** Flusso in tempo reale di PSK Reporter cifrato (TLS), acceso se manca. */
  psk_tls?: boolean;
}

export interface PskReport {
  receiver: string;
  locator: string;
  snr: number | null;
  freq_hz: number;
  mode: string;
  /** Secondi Unix. */
  time_s: number;
  country: string | null;
}

export interface PskState {
  enabled: boolean;
  psk: { fetched_ms: number; callsign: string; hours: number; reports: PskReport[]; error: string | null };
}

export interface SolarData {
  updated: string;
  sfi: number | null;
  a_index: number | null;
  k_index: number | null;
  xray: string;
  sunspots: number | null;
  aurora: number | null;
  solar_wind: number | null;
  magnetic_field: number | null;
  geomag: string;
  signal_noise: string;
  muf: string;
  bands: Array<{ name: string; time: string; condition: string }>;
  vhf: Array<{ name: string; location: string; status: string }>;
}

export interface SolarState {
  enabled: boolean;
  solar: { fetched_ms: number; data: SolarData | null; error: string | null };
}

export async function getOnline(): Promise<OnlineSettings> {
  return (await (await request('/online')).json()) as OnlineSettings;
}

export async function putOnline(settings: OnlineSettings): Promise<OnlineSettings> {
  return (await (await request('/online', { ...jsonInit(settings), method: 'PUT' })).json()) as OnlineSettings;
}

export async function getPsk(): Promise<PskState> {
  return (await (await request('/online/psk')).json()) as PskState;
}

export async function getSolar(): Promise<SolarState> {
  return (await (await request('/online/solar')).json()) as SolarState;
}

/** Una DXpedition del calendario NG3K (date `AAAA-MM-GG`). */
export interface Dxpedition {
  start: string;
  end: string;
  country: string;
  call: string;
  qsl: string;
  info: string;
}

export interface DxpedState {
  enabled: boolean;
  dxped: { fetched_ms: number; items: Dxpedition[]; error: string | null };
}

export async function getDxped(): Promise<DxpedState> {
  return (await (await request('/online/dxped')).json()) as DxpedState;
}
export interface PotaState {
  enabled: boolean;
  pota: { fetched_ms: number; spots: Record<string, PotaSpot>; error: string | null };
  /** L'ultimo autospot di questa sessione (assente con un core vecchio). */
  spot?: PotaSpotStatus;
}

/** L'ultimo spot POTA mandato da Aurora (`sent_ms` 0 = mai in questa sessione). */
export interface PotaSpotStatus {
  sent_ms: number;
  ok: boolean;
  auto: boolean;
  reference: string;
  frequency: string;
  mode: string;
  error: string | null;
  /** Codice stabile dell'errore (l'interfaccia lo traduce) e dato da mostrare (modo, stato HTTP e corpo troncato). */
  code?: string | null;
  detail?: string;
}

/** La risposta a «Spotta ora»: `code`/`detail` per tradurre il motivo, `retry_ms` l'attesa se era solo troppo presto. */
export interface PotaSpotResult {
  ok: boolean;
  error: string | null;
  code?: string | null;
  detail?: string;
  retry_ms?: number;
  spot: PotaSpotStatus;
}

/** Manda lo spot POTA dell'attivatore; nominativo, frequenza e modo li prende il core. `auto` = reinvio al cambio di frequenza o modo. */
export async function sendPotaSpot(reference: string, auto: boolean): Promise<PotaSpotResult> {
  return (await (await request('/online/pota/spot', { ...jsonInit({ reference, auto }), method: 'POST' })).json()) as PotaSpotResult;
}

export async function getPota(): Promise<PotaState> {
  return (await (await request('/online/pota')).json()) as PotaState;
}

/** Chiede subito i dati ai servizi accesi (al massimo una volta al minuto per servizio). */
export async function refreshOnline(): Promise<{ asked: boolean }> {
  return (await (await request('/online/refresh', { method: 'POST' })).json()) as { asked: boolean };
}

export interface AwardStats {
  qsos: number;
  dxcc_worked: number;
  dxcc_total: number;
  cq_zones_worked: number;
  cq_zones_total: number;
  itu_zones_worked: number;
  itu_zones_total: number;
  grids: number;
  prefixes: number;
  calls: number;
  bands: Array<{ band: string; dxcc: number; qsos: number; was?: number }>;
  /** WAS (stati USA, su 50) e province canadesi (su 13): dal campo STATE del log e da cio' che dice il nominativo. Assenti con un motore vecchio. */
  was_worked?: number;
  was_confirmed?: number;
  was_total?: number;
  ve_worked?: number;
  ve_confirmed?: number;
  ve_total?: number;
}

export interface StatsResponse {
  stats: AwardStats;
  missing_dxcc: string[];
}

export interface ClusterServer {
  name: string;
  host: string;
  port: number;
  enabled: boolean;
  /** Nome di accesso (nominativo, anche con SSID); vuoto = il nominativo di stazione. */
  username?: string;
  /** Password: non arriva mai dal core (vuota); vuota nel salvataggio = tieni quella salvata, `CLUSTER_CLEAR_PASSWORD` = toglila. */
  password?: string;
  /** Il core ha una password salvata per questo server. */
  has_password?: boolean;
}

/** Valore del campo password che la toglie (vuoto vuol dire «non cambiarla»). */
export const CLUSTER_CLEAR_PASSWORD = '\u0001clear';

export interface ClusterConfig {
  enabled: boolean;
  callsign: string;
  servers: ClusterServer[];
  login_commands: string[];
  max_spots: number;
  max_age_min: number;
  /** Da dove partono gli spot di «Spot DX»: il sito DXSummit o il cluster telnet. */
  spot_via?: 'dxsummit' | 'telnet';
  /** Il cluster (`host:porta`) da cui partono gli spot via telnet; vuoto = il primo collegato. */
  spot_server?: string;
  /** Con tutti i cluster telnet giu' gli spot si leggono dal web (DX Summit, poi HamQTH); di fabbrica acceso. */
  web_fallback?: boolean;
}

export interface ClusterSpot {
  id: number;
  received_ms: number;
  server: string;
  spotter: string;
  freq_khz: number;
  dx_call: string;
  comment: string;
  time_utc: string;
  grid: string | null;
  band: string | null;
  mode: string | null;
  country: string | null;
  continent: string | null;
  /** Continente di chi ha mandato lo spot (assente con un core vecchio). */
  spotter_continent?: string | null;
}

export interface ClusterServerStatus {
  key: string;
  name: string;
  state: 'connecting' | 'connected' | 'error';
  detail: string | null;
  spots: number;
  since_ms: number;
}

export interface ClusterCatalogEntry {
  name: string;
  host: string;
  port: number;
  software: string;
  place: string;
  note: string;
}

/** Impostazioni, stato dei collegamenti e spot recenti del DX Cluster (`limit` spot al massimo). */
/** Un QSO concluso che aspetta la conferma («Richiedimi di loggare il QSO»). */
export interface PendingQso {
  id: number;
  qso: { call: string; grid: string; band: string; mode: string; freq_hz: number; rst_sent: string; rst_rcvd: string; time_on_unix_ms: number; name: string; qth: string; state?: string; comment: string };
}

export async function getPendingQsos(): Promise<PendingQso[]> {
  return ((await (await request('/log/pending')).json()) as { pending: PendingQso[] }).pending;
}

/** Correzioni della finestra di conferma; un campo assente resta come l'ha scritto il motore. */
export interface PendingEdits {
  call?: string;
  grid?: string;
  rst_sent?: string;
  rst_rcvd?: string;
  name?: string;
  qth?: string;
  /** Stato USA (ADIF STATE), da 1 a 3 lettere o cifre. */
  state?: string;
  comment?: string;
}

export async function answerPendingQso(id: number, action: 'log' | 'discard', edits: PendingEdits = {}): Promise<void> {
  await request(`/log/pending/${id}`, jsonInit({ action, edits }));
}

/** `callsign`: il nominativo con cui si entra davvero (quello dei dati di stazione). */
export async function getClusterSpots(limit = 200): Promise<{ config: ClusterConfig; callsign?: string; servers: ClusterServerStatus[]; spots: ClusterSpot[] }> {
  return (await (await request(`/dx-cluster?limit=${limit}`)).json()) as { config: ClusterConfig; callsign?: string; servers: ClusterServerStatus[]; spots: ClusterSpot[] };
}

export async function putCluster(config: ClusterConfig): Promise<void> {
  await request('/dx-cluster', { ...jsonInit(config), method: 'PUT' });
}

/** Paese e zone di un nominativo, dal file dei prefissi (cty.dat); 404 se non lo conosce. */
export interface DxccInfo {
  country: string;
  continent: string;
  prefix: string;
  cq_zone: number;
  itu_zone: number;
  /** Centro del paese da cty.dat (nord ed est positivi). */
  lat?: number;
  lon?: number;
}

export async function getDxcc(call: string): Promise<DxccInfo> {
  return (await (await request(`/dxcc/${encodeURIComponent(call)}`)).json()) as DxccInfo;
}

/** Chi c'e' dietro un nominativo: paese da cty.dat e, con le ricerche accese, nome e citta' da QRZ.com o HamQTH. */
export interface CallsignInfo {
  call: string;
  dxcc: DxccInfo | null;
  person: { fname: string; name: string; city: string; country: string; state?: string; grid?: string; lotw?: boolean | null; eqsl?: boolean | null; direct?: boolean | null; bureau?: boolean | null; qsl_via?: string; source: string; photo?: boolean } | null;
  lookup: 'off' | 'found' | 'not_found' | 'error';
  subscriber: boolean | null;
  message: string | null;
  /** Ultimo invio a LoTW dall'elenco pubblico dell'ARRL (`AAAA-MM-GG`); assente con un motore vecchio. */
  lotw_last_upload?: string | null;
  /** Perche' manca la foto di QRZ (#162); null se c'e' o se la funzione e' spenta, assente con un motore vecchio. */
  photo_reason?: 'no_qrz' | 'no_subscription' | 'not_found' | 'no_photo' | 'error' | null;
  /** Perche' manca la foto di HamQTH (#162); null se una foto c'e' o se la funzione e' spenta, assente con un motore vecchio. */
  photo_reason_hamqth?: 'no_hamqth' | 'hamqth_not_found' | 'hamqth_no_photo' | 'hamqth_error' | null;
  /** Da dove viene la foto: QRZ prima, poi HamQTH; null se non c'e', assente con un motore vecchio (= QRZ.com). */
  photo_source?: 'QRZ.com' | 'HamQTH' | null;
}

export async function getCallsign(call: string): Promise<CallsignInfo> {
  return (await (await request(`/callsign/${encodeURIComponent(call)}`)).json()) as CallsignInfo;
}

/** Prova un server: si collega e legge il benvenuto, senza dire chi siamo. */
export async function testClusterServer(host: string, port: number): Promise<{ ok: boolean; ms: number | null; banner: string | null; error: string | null }> {
  return (await (await request('/dx-cluster/test', jsonInit({ host, port }))).json()) as { ok: boolean; ms: number | null; banner: string | null; error: string | null };
}

/** I server DX Cluster pubblici noti. */
export async function getClusterCatalog(): Promise<ClusterCatalogEntry[]> {
  return (await (await request('/dx-cluster/catalog')).json()) as ClusterCatalogEntry[];
}

/** Manda un comando di consultazione a un cluster collegato (mai spot o messaggi). */
export async function sendClusterCommand(server: string, text: string): Promise<void> {
  await request('/dx-cluster/command', jsonInit({ server, text }));
}

/** Reverse Beacon Network e server spot locale (Impostazioni › Log, cluster e servizi › DX Cluster). */
export interface RbnConfig {
  enabled: boolean;
  cw_rtty: boolean;
  digital: boolean;
  bands: string[];
  modes: string[];
  continents: string[];
  server_enabled: boolean;
  server_port: number;
  server_lan: boolean;
}

export interface RbnState {
  config: RbnConfig;
  feeds: { port: number; state: 'connecting' | 'connected' | 'error'; detail: string | null; spots: number }[];
  /** `null` spento, `listening` in ascolto, altrimenti l'errore. */
  server: string | null;
  clients: number;
}

/** Una stazione sentita dai ricevitori RBN negli ultimi 10 minuti. */
export interface RbnSpot {
  call: string;
  freq_khz: number;
  band: string;
  mode: string;
  receivers: number;
  best_receiver: string;
  best_snr_db: number | null;
  speed: number | null;
  kind: 'cq' | 'beacon' | 'ncdxf' | 'dx';
  time_utc: string;
  last_ms: number;
}

export async function getRbn(): Promise<RbnState> {
  return (await (await request('/rbn')).json()) as RbnState;
}

export async function putRbn(config: RbnConfig): Promise<void> {
  await request('/rbn', { ...jsonInit(config), method: 'PUT' });
}

export async function getRbnSpots(band: string, mode: string, loKhz: number, hiKhz: number): Promise<RbnSpot[]> {
  const q = new URLSearchParams({ band, mode, lo_khz: String(loKhz), hi_khz: String(hiKhz) });
  return ((await (await request(`/rbn/spots?${q.toString()}`)).json()) as { spots: RbnSpot[] }).spots;
}

export interface ClockConfig {
  enabled: boolean;
  servers: string[];
  interval_secs: number;
  warn_ms: number;
  auto_correct: boolean;
  /** All'avvio di Aurora si misura subito e, se fuori tolleranza, si corregge. */
  correct_at_start: boolean;
  /** Orologio interno corretto: Aurora usa lo scarto misurato per i propri periodi, senza cambiare l'ora di Windows. */
  internal_correction?: boolean;
}

/** Stato dell'orologio interno corretto. */
export interface ClockInternal {
  enabled: boolean;
  applied_ms: number;
  pending_ms: number;
  state: 'off' | 'none' | 'active' | 'waiting' | 'too_far' | 'stale';
}

export interface ClockMeasurement {
  at_ms: number;
  server: string | null;
  offset_ms: number | null;
  delay_ms: number | null;
  servers_ok: number;
  servers_tried: number;
  error: string | null;
  corrected: boolean;
}

/** Client NTP: impostazioni e ultima misura dell'orologio del PC. */
export interface ClockState {
  config: ClockConfig;
  last: ClockMeasurement | null;
  /** L'ultima volta (ms Unix) che l'ora risultava giusta, anche in un avvio precedente. */
  last_good_ms?: number | null;
  internal?: ClockInternal;
}

export async function getClock(): Promise<ClockState> {
  return (await (await request('/clock')).json()) as ClockState;
}

export async function putClock(config: ClockConfig): Promise<void> {
  await request('/clock', { ...jsonInit(config), method: 'PUT' });
}

/** Misura subito lo scarto dell'orologio. */
export async function checkClock(): Promise<ClockMeasurement> {
  return (await (await request('/clock/check', { method: 'POST' })).json()) as ClockMeasurement;
}

/** Sposta l'ora di Windows dello scarto misurato (serve l'amministratore, solo dal PC di casa). */
export async function correctClock(): Promise<ClockMeasurement> {
  return (await (await request('/clock/correct', { method: 'POST' })).json()) as ClockMeasurement;
}

export type CatBackend = 'hamlib' | 'omnirig' | 'tci' | 'ft991link' | 'cat4om' | 'hrd' | 'none';
export type CatState = 'disconnected' | 'connecting' | 'connected' | 'reconnecting' | 'error';
export type CatHandshake = 'default' | 'none' | 'xonxoff' | 'hardware';
export type CatPtt = 'cat' | 'dtr' | 'rts' | 'vox';
export type CatSplit = 'none' | 'rig' | 'emulate';
/** Il modo scritto nella radio (richiesta #129: anche LSB, dati, CW e RTTY come «Mode» di WSJT-X e JTDX). */
export type CatMode = 'none' | 'usb' | 'data' | 'lsb' | 'data_lsb' | 'cw' | 'cw_r' | 'rtty' | 'rtty_r' | 'fm' | 'data_fm';

/** La configurazione del CAT (`radio.json`): solo scelte tecniche, nessun segreto. */
export interface CatConfig {
  backend: CatBackend;
  model: number;
  rig_name: string;
  port: string;
  baud: number;
  data_bits: number;
  stop_bits: number;
  handshake: CatHandshake;
  force_dtr: boolean | null;
  force_rts: boolean | null;
  ptt: CatPtt;
  ptt_port: string;
  split: CatSplit;
  cat_mode: CatMode;
  /** «Modo per il CW» (manca nelle risposte delle versioni vecchie: vale 'none', cioe' come i modi digitali). */
  cw_mode?: CatMode;
  /** «FM dati sulle frequenze FM» (#180): spento di fabbrica. */
  fm_auto?: boolean;
  /** «Passando a un modo digitale, metti la radio in USB dati» (#173): spento di fabbrica. */
  data_mode_on_digital?: boolean;
  civ_address: number;
  poll_secs: number;
  auto_connect: boolean;
  /** Indicatore del core: l'accensione automatica al primo collegamento riuscito e' gia' stata fatta (si conserva nei salvataggi). */
  auto_connect_offered?: boolean;
  /** Legge a turno anche preamplificatore, AGC, NB/NR, guadagni, RIT/XIT e secondo VFO (spento di base). */
  read_extras?: boolean;
  /** «Accendi» e «Spegni» di JTDX: la radio si accende via CAT al primo collegamento e si spegne alla chiusura di Aurora. */
  power_on?: boolean;
  power_off?: boolean;
  /** All'avvio riporta la radio all'ultima frequenza e al modo dell'ultima volta (acceso di base). */
  restore_on_start_v2?: boolean;
  /** Ricorda la potenza scelta in Aurora e rimettila al collegamento (spento di base). */
  remember_power?: boolean;
  /** Alla chiusura riporta la radio com'era prima di aprire Aurora (spento di base, Hamlib; chiave nuova, la vecchia restore_on_exit e' ignorata). */
  restore_on_exit_v2?: boolean;
  /** In trasmissione legge la potenza e/o il ROS (accesi di base): spegnerne uno riduce le richieste alla radio (clic dei misuratori). */
  read_tx_power?: boolean;
  read_tx_swr?: boolean;
  /** In trasmissione legge anche l'ALC (spento di base; il valore compare nel campo ALC del display della radio). */
  read_tx_alc?: boolean;
  /** PTT «dati» (rigctld `T 3`): la radio trasmette l'audio posteriore/USB invece del microfono (spento di base, solo Hamlib). */
  ptt_data?: boolean;
  /** Condivide `rigctld` con altri programmi (solo su 127.0.0.1) sulla porta fissa `share_port`. */
  share_enabled: boolean;
  share_port: number;
  /** Indirizzo `host:porta` del server TCI (ExpertSDR, Thetis); vuoto = `127.0.0.1:40001`. */
  tci_address?: string;
  /** Ricevitore della SDR comandato via TCI: 0 = RX1, 1 = RX2 (come «TCI Client RX1/RX2» di WSJT-X). */
  tci_receiver?: number;
  /** La radio di OmniRig: 1 o 2. */
  omnirig_rig?: number;
  /** Indirizzo host:porta del server UDP di FT-991(A) Link (di base 127.0.0.1:50001). */
  ft991_address?: string;
  /** Indirizzo host:porta della porta di gestione di Cat4OM (di base 127.0.0.1:17300): da li' Aurora scopre gruppo e porta Control. */
  cat4om_management?: string;
  /** Il gruppo di Cat4OM (id o nome); vuoto = scoperta automatica (il primo in funzione). */
  cat4om_group?: string;
  /** Porta Control del gruppo scritta a mano (host:porta); vuoto = quella scoperta. Il vecchio 127.0.0.1:17301 vale come vuoto. */
  cat4om_address?: string;
  /** Chiave del gruppo di Cat4OM (vuota se il gruppo non la chiede): resta sul PC, va solo nella prova di autenticazione. */
  cat4om_key?: string;
  /** La radio del gruppo di Cat4OM (radioId o nome); vuoto = la prima collegata. */
  cat4om_radio?: string;
  /** Indirizzo del server di rete di Ham Radio Deluxe (HRD Rig Control), di base 127.0.0.1. */
  hrd_host?: string;
  /** Porta TCP del server di HRD (di base 7809). */
  hrd_port?: number;
  /** La radio di HRD (indice o nome); vuoto = la prima. */
  hrd_radio?: string;
  /** Scostamento di frequenza per i transverter (spento di fabbrica): la radio lavora in IF, Aurora mostra e registra la frequenza operativa. */
  transverter?: TransverterConfig;
}

export interface RigExtras {
  preamp_db?: number | null;
  att_db?: number | null;
  agc?: number | null;
  nb?: boolean | null;
  nr?: boolean | null;
  notch?: boolean | null;
  tuner?: boolean | null;
  rf_gain?: number | null;
  af_gain?: number | null;
  squelch?: number | null;
  power_set?: number | null;
  mic_gain?: number | null;
  rit_hz?: number | null;
  xit_hz?: number | null;
  vfo?: string | null;
  vfo_b_hz?: number | null;
  vfo_b_mode?: string | null;
}

export interface CatRigStatus {
  state: CatState;
  message: string;
  frequency_hz: number | null;
  mode: string | null;
  /** Larghezza del filtro della radio (Hz), se la radio la dice. */
  passband_hz?: number | null;
  ptt: boolean;
  split: boolean | null;
  /** Ora (ms) dell'ultimo split acceso fuori da Aurora (radio o programma sulla condivisione); 0 = mai. */
  split_external_ms?: number;
  failures: number;
  reconnect_attempt: number;
  ptt_blocked: boolean;
  updated_ms: number;
  /** I dati in piu' della radio (con «Leggi anche gli altri dati» acceso); ognuno solo se la radio lo da'. */
  extras?: RigExtras;
}

export interface CatStatus {
  backend: CatBackend;
  state: CatState;
  message: string;
  /** Senza `rigctld` Hamlib non puo' collegare nessuna radio. */
  rigctld_found: boolean;
  /** OmniRig installato su questo PC (solo Windows); assente nelle versioni vecchie del core. */
  omnirig_found?: boolean;
  rig: CatRigStatus | null;
  /** Dove collegare gli altri programmi, se la condivisione e' accesa e la radio e' collegata con Hamlib. */
  share?: { host: string; port: number } | null;
  /** Con Cat4OM: gestione, porta Control (scoperta o scritta), gruppo, radio e ruolo; assente nelle versioni vecchie del core. */
  cat4om?: Cat4omEndpoint | null;
}

export interface Cat4omEndpoint {
  management: string;
  /** La porta Control in uso o in prova; vuota finche' la scoperta non la trova. */
  control: string;
  /** `true` = porta Control trovata dalla scoperta, `false` = scritta a mano. */
  discovered: boolean;
  group: string;
  radio: string;
  /** `master`, `slave` o vuoto se non collegata. */
  role: string;
  /** Perche' l'audio in rete non va (testo del core); vuoto se va o se non e' scelto. Assente nelle versioni vecchie del core. */
  audio_error?: string;
}

export interface CatProfile {
  name: string;
  config: CatConfig;
}

export interface CatSnapshot {
  status: CatStatus;
  config: CatConfig;
  profiles: CatProfile[];
  active_profile: string | null;
}

export interface CatModel {
  id: number;
  manufacturer: string;
  model: string;
  status: string;
}

export interface CatPort {
  port: string;
  name: string;
  virtual: boolean;
  /** `vspe`, `com0com`, `bluetooth` o nulla se non riconoscibile. */
  virtual_kind?: string | null;
}

/** Una radio riconosciuta dal rilevamento passivo (identita' USB e nomi dei dispositivi: nessuna porta aperta). */
export interface CatCandidate {
  device_key: string;
  is_radio: boolean;
  protocol: string;
  rig_label: string;
  rig_token: string;
  rig_model: number | null;
  alternatives: string[];
  cat_port: string;
  other_ports: string[];
  baud: number | null;
  civ_address: number | null;
  audio_input: string | null;
  audio_output: string | null;
  confidence: number;
  evidence: string;
}

export interface CatDetection {
  candidates: CatCandidate[];
  audio_devices: string[];
  ports_seen: number;
}

/** Stato, configurazione e profili del CAT. */
export async function getCat(): Promise<CatSnapshot> {
  return (await (await request('/cat')).json()) as CatSnapshot;
}

/** Salva la configurazione e la applica (solo dal PC). */
export async function putCat(config: CatConfig): Promise<CatSnapshot> {
  return (await (await request('/cat', { ...jsonInit(config), method: 'PUT' })).json()) as CatSnapshot;
}

export async function connectCat(): Promise<CatSnapshot> {
  return (await (await request('/cat/connect', { method: 'POST' })).json()) as CatSnapshot;
}

/** Ripristina Hamlib (Windows, solo dal PC): riscarica il pacchetto ufficiale, ne controlla l'impronta e lo copia nei dati dell'utente. */
export async function restoreHamlib(): Promise<CatSnapshot> {
  return (await (await request('/cat/hamlib/restore', { method: 'POST' })).json()) as CatSnapshot;
}

export async function disconnectCat(): Promise<CatSnapshot> {
  return (await (await request('/cat/disconnect', { method: 'POST' })).json()) as CatSnapshot;
}

/** Profili con nome: salva, carica (scollega e non collega), nuovo, elimina. */
export async function catProfile(action: 'save' | 'load' | 'new' | 'delete', name?: string): Promise<CatSnapshot> {
  return (await (await request('/cat/profiles', jsonInit({ action, name }))).json()) as CatSnapshot;
}

/** Le impostazioni della radio che il display esteso cambia con un clic. */
export type CatExtraItem = 'nb' | 'nr' | 'notch' | 'atu' | 'tune' | 'pwr_up' | 'pwr_down' | 'preamp' | 'att' | 'agc' | 'vfo' | 'rit' | 'xit';

/** Il clic su un indicatore del display esteso: la radio cambia l'impostazione (inverte, passa al valore dopo, azzera) e risponde con i dati riletti. Solo dal PC. */
export async function postCatExtra(item: CatExtraItem): Promise<{ ok: boolean; item: string; extras: RigExtras | null }> {
  return (await (await request('/cat/extra', jsonInit({ item }))).json()) as { ok: boolean; item: string; extras: RigExtras | null };
}

/** Lo Split DX acceso dal cluster: ricezione sullo spot (VFO A), trasmissione sull'altro VFO. */
export type SplitDx = { active: false } | { active: true; rx_hz: number; tx_hz: number };

export async function getSplitDx(): Promise<SplitDx> {
  return (await (await request('/cat/split-dx')).json()) as SplitDx;
}

/** Doppio clic su uno spot con «UP 5», «QSX ...»: la radio riceve su `rxHz` e trasmette su `txHz` con lo split acceso. */
/** «Spegni split»: la radio torna in simplex sul VFO di ricezione, qualunque cosa avesse acceso lo split. */
export async function postSplitOff(): Promise<void> {
  await request('/cat/split-off', jsonInit({}));
}

/** Pulsante SPLIT spento: accende lo split della radio (solo con «Split: Radio», come prima di una trasmissione). */
export async function postSplitOn(): Promise<void> {
  await request('/cat/split-on', jsonInit({}));
}

export async function postSplitDx(rxHz: number, txHz: number): Promise<SplitDx> {
  return ((await (await request('/cat/split-dx', jsonInit({ rx_hz: rxHz, tx_hz: txHz }))).json()) as { split: SplitDx }).split;
}

/** «Split DX: spegni»: la radio torna in simplex sulla ricezione. */
export async function deleteSplitDx(): Promise<void> {
  await request('/cat/split-dx', { method: 'DELETE' });
}

export async function getCatModels(): Promise<CatModel[]> {
  return ((await (await request('/cat/models')).json()) as { models: CatModel[] }).models;
}

export async function getCatPorts(): Promise<CatPort[]> {
  return ((await (await request('/cat/ports')).json()) as { ports: CatPort[] }).ports;
}

export async function detectCat(): Promise<CatDetection> {
  return (await (await request('/cat/detect', { method: 'POST' })).json()) as CatDetection;
}

/** Una radio di Cat4OM trovata da «Cerca». */
export interface Cat4omFoundRadio {
  /** `radioId`: va nel campo «Radio». */
  id: string;
  name: string;
  model: string;
  /** `connected`, `disconnected`, `connecting`, `reconnecting`, `no_response`, `stopped`, `unknown` (insieme aperto). */
  status: string;
  /** Il profilo di emulazione di Cat4OM (TCI, Hamlib) che tiene la radio: finche' c'e' Aurora non la comanda. */
  claimed_by: string | null;
  /** Audio in rete configurato in Cat4OM per ricezione e trasmissione (`null` = non detto). */
  audio_rx: boolean | null;
  audio_tx: boolean | null;
}

/** Un gruppo di Cat4OM trovato da «Cerca». */
export interface Cat4omFoundGroup {
  /** L'id del gruppo (va nel campo «Gruppo»); vuoto se la porta scritta a mano non ha risposto. */
  id: string;
  name: string;
  /** La porta Control `host:porta`; vuota se il gruppo e' fermo. */
  control: string;
  running: boolean;
  /** Viene dalla porta Control scritta a mano, non dalla gestione. */
  manual: boolean;
  /** Il Control dichiara l'audio in rete; `null` se non interrogato. */
  audio: boolean | null;
  radios: Cat4omFoundRadio[];
  /** Perche' il Control del gruppo non ha dato le radio (testo del core, vuoto se va bene). */
  error: string;
}

export interface Cat4omSearch {
  management: string;
  /** La gestione non ha risposto e l'elenco viene dalla porta Control scritta a mano (testo del core). */
  management_error: string;
  groups: Cat4omFoundGroup[];
}

/** «Cerca» di Cat4OM: gruppi e radio con i valori scritti nella pagina, senza toccare il collegamento in uso. Solo dal PC. */
export async function searchCat4om(values: { management?: string; address?: string; key?: string }): Promise<Cat4omSearch> {
  return (await (await request('/cat/cat4om/search', jsonInit(values))).json()) as Cat4omSearch;
}

/** Configurazione del rotore d'antenna (`rotore.json`): `launch` = Aurora lancia rotctld, `remote` = rotctld gia' acceso, `pst` = comandi UDP a PSTRotator. */
export interface RotatorConfig {
  enabled: boolean;
  connection: 'launch' | 'remote' | 'pst';
  model: number;
  model_name: string;
  port: string;
  baud: number;
  host: string;
  tcp_port: number;
  /** Porta UDP di PSTRotator (di base 12000). */
  pst_port: number;
  /** Il campo di rotazione in gradi (di base 0..360; i rotori da 450 gradi arrivano a 450). */
  min_az: number;
  max_az: number;
}

export interface RotatorStatus {
  state: 'off' | 'connecting' | 'connected' | 'error';
  connected: boolean;
  az: number | null;
  el: number | null;
  target: number | null;
  moving: boolean;
  error: string | null;
  /** Avviso: l'elevazione comandata non si muove, il controller non la segue. */
  el_warning?: string | null;
  /** Collegato ma la posizione non si e' mai letta (il controller non risponde dopo il collegamento). */
  no_position?: boolean;
  rotctld_found: boolean;
}

export interface RotatorSnapshot {
  status: RotatorStatus;
  config: RotatorConfig;
}

export async function getRotator(): Promise<RotatorSnapshot> {
  return (await (await request('/rotator')).json()) as RotatorSnapshot;
}

/** Salva la configurazione del rotore e rifa' il collegamento (solo dal PC). */
export async function putRotator(config: RotatorConfig): Promise<RotatorSnapshot> {
  return (await (await request('/rotator', { ...jsonInit(config), method: 'PUT' })).json()) as RotatorSnapshot;
}

/** Manda l'antenna a un azimut (gradi, 0 = nord). */
export async function rotatorGoto(az: number, el?: number): Promise<RotatorStatus> {
  return ((await (await request('/rotator/goto', jsonInit(el === undefined ? { az } : { az, el }))).json()) as { status: RotatorStatus }).status;
}

export async function rotatorStop(): Promise<RotatorStatus> {
  return ((await (await request('/rotator/stop', { method: 'POST' })).json()) as { status: RotatorStatus }).status;
}

export async function getRotatorModels(): Promise<CatModel[]> {
  return ((await (await request('/rotator/models')).json()) as { models: CatModel[] }).models;
}

/** Le impostazioni del motore di Aurora (nel suo file). */
export async function getEngineSettings(): Promise<EngineSettings> {
  return EngineSettingsSchema.parse(await (await request('/engine-settings')).json());
}

/** Segnala la stazione su DXSummit (solo dalla rete di casa): frequenza e modo li sa il core, qui servono la stazione, il suo locatore e il testo. */
export async function postSpotDxsummit(body: { dx_call: string; dx_grid?: string; text?: string; prop?: string; freq_khz?: number; info?: string }): Promise<SpotResult> {
  return SpotResultSchema.parse(await (await request('/spot/dxsummit', jsonInit(body))).json());
}

/** Il pulsante «Prova» dell'invio diretto dei QSO: controlla le impostazioni salvate senza registrare QSO. Un errore arriva come `ApiError` con il testo in `detail`. */
export async function postUploadTest(service: import('../lib/engineSettingsLayout').UploadService): Promise<string> {
  return UploadTestSchema.parse(await (await request('/qso-upload/test', jsonInit({ service }))).json()).message;
}

/** Salva e applica subito le modifiche; restituisce il documento aggiornato. */
export async function putEngineSettings(changes: Record<string, string>): Promise<EngineSettings> {
  const init = { ...jsonInit({ changes }), method: 'PUT' };
  return EngineSettingsSchema.parse(await (await request('/engine-settings', init)).json());
}

/** Un dispositivo audio del sistema (scheda Audio). */
export interface AudioDevice {
  name: string;
  /** Il numero massimo di canali: 1 mono, 2 stereo. */
  channels: number;
  is_default: boolean;
}

export interface AudioValues {
  input: string;
  output: string;
  input_channel: string;
  output_channel: string;
  save_dir: string;
  /** «0» Nessuno, «1» Decodificati, «2» Tutti. */
  save_mode: string;
  /** Giorni per cui si tengono i file salvati e ALL.TXT («0» per sempre, di base «7»). */
  save_keep_days: string;
}

export interface AudioDevices {
  inputs: AudioDevice[];
  outputs: AudioDevice[];
  input_in_use: string | null;
  output_in_use: string | null;
  /** Un'uscita nuova gia' aperta che subentra alla fine della trasmissione in corso. */
  output_pending: string | null;
  /** L'ultimo errore di apertura dell'ingresso e dell'uscita, come lo da' il sistema (`null` se si sono aperti). */
  input_error?: string | null;
  output_error?: string | null;
  default_save_dir: string;
  /** Il valore che vuol dire «predefinito del sistema». */
  system_default: string;
  values: AudioValues;
}

export type AudioPartStatus = 'unchanged' | 'applied' | 'deferred' | 'saved_only' | 'failed';

export interface AudioPart {
  status: AudioPartStatus;
  in_use: string | null;
  /** Il dispositivo nuovo non si e' aperto e quello di prima e' in uso (di nuovo). */
  restored: boolean;
  message: string | null;
}

export interface AudioResult {
  ok: boolean;
  input: AudioPart;
  output: AudioPart;
  save: AudioPart;
  values: AudioValues;
}

export async function getAudioDevices(): Promise<AudioDevices> {
  return (await (await request('/audio/devices')).json()) as AudioDevices;
}

/** Lo stato della chiavetta RTL-SDR usata come ingresso (ricevitore SDR diretto). */
export type SdrState = 'disabled' | 'held' | 'off' | 'opening' | 'connected' | 'no_device' | 'retrying' | 'failed';
export type SdrBranch = 'direct_sampling' | 'hf_converter' | 'tuner';

export interface SdrStatus {
  state: SdrState;
  device: string | null;
  branch: SdrBranch | null;
  /** Il motivo dell'errore, testo grezzo del motore. */
  message: string | null;
  dial_hz: number;
  mode: string | null;
  /** Le chiavette collegate adesso, come compaiono nell'elenco degli ingressi. */
  devices: string[];
  /** Le stesse chiavette con indice e numero di serie (assenti con un motore vecchio). */
  dongles?: SdrDongle[];
  /** Livello dell'IQ all'ingresso della chiavetta (dBFS), solo in ricezione. */
  level_dbfs?: number | null;
  /** Parte dei campioni al limite del convertitore (0-1), solo in ricezione. */
  clipped?: number | null;
  /** Campioni ricevuti dall'accensione del ricevitore. */
  samples?: number;
  /** L'interruttore generale dell'SDR (in prova, spento di fabbrica). */
  enabled?: boolean;
  /** Segnale troppo forte (campioni al limite o livello alto). */
  overload?: boolean;
  /** Parte di un core usata dalla catena DSP (percentuale). */
  cpu_pct?: number | null;
  /** Blocchi di campioni persi secondo il pilota. */
  dropped?: number;
  /** Gli ultimi errori e avvisi (al massimo 10). */
  errors?: SdrErrorEntry[];
  /** Il pilota della chiavetta (nome e versione). */
  driver?: string;
  /** L'uscita dell'ascolto in cuffia in uso, o null. */
  monitor?: string | null;
  monitor_error?: string | null;
  sample_rate?: number;
  /** Piu' chiavette: lo stato di ognuna (vuoto con una sola). */
  receivers?: SdrReceiver[];
  /** Chi decide la frequenza adesso. */
  tuning?: SdrTuning;
  /** La memoria in uso (indice). */
  memory?: number | null;
  /** La scansione e' ferma su un segnale. */
  scan_on_signal?: boolean;
  recording?: SdrRecStatus | null;
  recording_error?: string | null;
  /** La registrazione in riascolto. */
  playback?: string | null;
  /** Potenza del canale demodulato (dBFS). */
  channel_dbfs?: number | null;
  /** Campioni al secondo arrivati davvero (misura ogni 5 s). */
  rate_in?: number | null;
  /** «Ricevo con l'SDR, trasmetto con la radio» acceso. */
  rx_split?: boolean;
  /** In trasmissione l'audio dell'SDR e' sostituito dal silenzio. */
  tx_muted?: boolean;
  /** La sorgente e' un server rtl_tcp. */
  network?: boolean;
}

export type SdrTuning = 'station' | 'memory' | 'scan' | 'playback' | 'calibration';

export interface SdrReceiver {
  serial: string;
  label: string | null;
  bands: string[];
  state: SdrState;
  current: boolean;
  level_dbfs: number | null;
  cpu_pct: number | null;
  message: string | null;
}

export interface SdrRecStatus {
  kind: 'iq' | 'audio';
  file: string;
  bytes: number;
  seconds: number;
  dropped: number;
}

export interface SdrRecordingFile {
  name: string;
  kind: 'iq' | 'audio';
  format: string;
  bytes: number;
  seconds: number;
  sample_rate: number;
  center_hz: number;
  dial_hz: number;
  mode: string;
  created_ms: number;
}

export interface SdrCalibration {
  reference_hz: number;
  measured_hz: number;
  error_ppm: number;
  snr_db: number;
  found: boolean;
  current_ppm: number;
  suggested_ppm: number;
}

export interface SdrErrorEntry {
  at_ms: number;
  message: string;
}

export interface SdrDongle {
  index: number;
  name: string;
  serial: string | null;
  /** Il nome dato nella pagina SDR (per numero di serie). */
  label?: string | null;
}

export async function getSdrStatus(): Promise<SdrStatus> {
  return (await (await request('/sdr/status')).json()) as SdrStatus;
}

export type SdrAgc = 'off' | 'slow' | 'fast';
export type SdrGroupId = 'digital' | 'voice' | 'other';

export interface SdrModeGroup {
  agc: SdrAgc;
  low_hz: number;
  high_hz: number;
}

export type SdrDirect = 'auto' | 'i' | 'q' | 'off';

export interface SdrAgcTime {
  attack_ms: number;
  release_ms: number;
}

/** Le impostazioni della chiavetta RTL-SDR (`sdr.json`). */
export interface SdrSettings {
  /** Interruttore generale (spento di fabbrica). */
  enabled: boolean;
  /** La ricezione parte da sola all'apertura di Aurora. */
  autostart: boolean;
  sample_rate: number;
  direct_sampling: SdrDirect;
  /** I nomi dati alle chiavette, per numero di serie. */
  names: Record<string, string>;
  agc_times: { slow: SdrAgcTime; fast: SdrAgcTime };
  cw: { enabled: boolean; agc: SdrAgc; pitch_hz: number; width_hz: number };
  squelch: { enabled: boolean; level_db: number };
  fm: { deemphasis_us: number; wide: boolean };
  monitor: { enabled: boolean; device: string | null; level: number };
  /** Guadagno in dB (0-49,6); `null` = automatico. */
  gain_db: number | null;
  ppm: number;
  bias_tee: boolean;
  offset_hz: number;
  /** Numero di serie della chiavetta; `null` = la prima trovata. */
  serial: string | null;
  /** Guadagno fisso dell'audio dove l'AGC e' spento. */
  digital_gain_db: number;
  groups: Record<SdrGroupId, SdrModeGroup>;
  /** Pulizia del segnale, spenta di base. */
  clean: SdrClean;
  /** Un server rtl_tcp al posto della chiavetta USB. */
  rtl_tcp: { enabled: boolean; host: string; port: number; name: string };
  /** Piu' chiavette insieme, una per banda o gruppo di bande. */
  multi: { enabled: boolean; assignments: SdrAssign[] };
  recording: { folder: string | null; iq_format: 'cu8' | 'cf32'; max_mb: number; max_seconds: number };
  /** Ricevo con l'SDR, trasmetto con la radio. */
  rx_split: { enabled: boolean; shift_hz: number; mute_tx: boolean };
  memories: SdrMemory[];
  scanner: { dwell_ms: number; squelch_stop: boolean; squelch_db: number; hold_ms: number };
}

export type SdrGroupsOn = Record<SdrGroupId, boolean>;

export interface SdrCleanPart {
  enabled: boolean;
  level: number;
  groups: SdrGroupsOn;
}

export interface SdrClean {
  nb: SdrCleanPart;
  nr: SdrCleanPart;
  notch: { enabled: boolean; auto: boolean; freq_hz: number; width_hz: number; level: number; groups: SdrGroupsOn };
}

export interface SdrAssign {
  serial: string;
  bands: string[];
}

export interface SdrMemory {
  name: string;
  freq_hz: number;
  mode: string;
}

export interface SdrSettingsDoc {
  settings: SdrSettings;
  defaults: SdrSettings;
}

export interface SdrSettingsResult {
  settings: SdrSettings;
  applied: { live: boolean; reopened: boolean };
}

export type SdrCheck = 'ok' | 'failed' | 'skipped';

export interface SdrTestReport {
  found: SdrCheck;
  opened: SdrCheck;
  samples: SdrCheck;
  level: SdrCheck;
  level_hint: 'low' | 'good' | 'high' | null;
  level_dbfs: number | null;
  clipped: number | null;
  device: string | null;
  branch: SdrBranch | null;
  rate: number | null;
  live: boolean;
  message: string | null;
}

export async function getSdrSettings(): Promise<SdrSettingsDoc> {
  return (await (await request('/sdr/settings')).json()) as SdrSettingsDoc;
}

/** Salva e applica: guadagno, ppm, bias-T, AGC e bande a caldo; spostamento e chiavetta riaprono la ricezione. Solo da questo PC. */
export async function putSdrSettings(settings: SdrSettings): Promise<SdrSettingsResult> {
  return (await (await request('/sdr/settings', { ...jsonInit(settings), method: 'PUT' })).json()) as SdrSettingsResult;
}

/** La prova della chiavetta passo per passo (circa un secondo). */
export async function postSdrTest(): Promise<SdrTestReport> {
  return (await (await request('/sdr/test', { method: 'POST' })).json()) as SdrTestReport;
}

/** «Aggiorna elenco»: rifa' subito l'elenco delle chiavette e ritorna lo stato. */
export async function postSdrScan(): Promise<SdrStatus> {
  return (await (await request('/sdr/scan', { method: 'POST' })).json()) as SdrStatus;
}

/** Avvia o ferma la ricezione (solo da questo PC). */
export async function postSdrRun(run: boolean): Promise<SdrStatus> {
  return (await (await request('/sdr/rx', { ...jsonInit({ run }), method: 'POST' })).json()) as SdrStatus;
}

/** «Invia rapporto SDR»: il pacchetto senza dati personali con la sezione SDR; ritorna il codice breve. */
export async function postSdrReport(): Promise<{ ok: boolean; code: string }> {
  return (await (await request('/sdr/report', { method: 'POST' })).json()) as { ok: boolean; code: string };
}

/** Avvia o ferma una registrazione: `iq` (campioni grezzi) o `audio` (WAV). Solo da questo PC. */
export async function postSdrRecord(kind: 'iq' | 'audio', run: boolean): Promise<SdrStatus> {
  return (await (await request('/sdr/record', { ...jsonInit({ kind, run }), method: 'POST' })).json()) as SdrStatus;
}

/** Le registrazioni fatte da Aurora nella cartella scelta. */
export async function getSdrRecordings(): Promise<SdrRecordingFile[]> {
  return ((await (await request('/sdr/recordings')).json()) as { files: SdrRecordingFile[] }).files;
}

/** Cancella una registrazione fatta da Aurora. */
export async function deleteSdrRecording(name: string): Promise<void> {
  await request(`/sdr/recordings/${encodeURIComponent(name)}`, { method: 'DELETE' });
}

/** Riascolta una registrazione IQ come sorgente; `null` torna alla chiavetta. */
export async function postSdrPlayback(name: string | null): Promise<SdrStatus> {
  return (await (await request('/sdr/playback', { ...jsonInit({ name }), method: 'POST' })).json()) as SdrStatus;
}

/** Taratura dei ppm: misura una portante nota (qualche secondo) e propone la correzione. */
export async function postSdrCalibrate(reference_hz: number, seconds = 3): Promise<SdrCalibration> {
  return (await (await request('/sdr/calibrate', { ...jsonInit({ reference_hz, seconds }), method: 'POST' })).json()) as SdrCalibration;
}

/** Memorie e scansione: `start`, `stop`, `tune` (con l'indice), `follow` (torna alla stazione). */
export async function postSdrScanner(action: 'start' | 'stop' | 'tune' | 'follow', index?: number): Promise<SdrStatus> {
  return (await (await request('/sdr/scanner', { ...jsonInit({ action, index: index ?? null }), method: 'POST' })).json()) as SdrStatus;
}

/** Apre i dispositivi nuovi, li applica e salva solo cio' che e' riuscito. */
export async function putAudioSettings(change: Partial<Omit<AudioValues, 'save_mode' | 'save_keep_days'>> & { save_mode?: number; save_keep_days?: number }): Promise<AudioResult> {
  return (await (await request('/audio/settings', { ...jsonInit(change), method: 'PUT' })).json()) as AudioResult;
}

export interface Log4omQso {
  date: string;
  call: string;
  band: string;
  mode: string;
  rst_sent: string;
  rst_rcvd: string;
  country: string;
  grid: string;
  /** Frequenza in Hz, nome e QTH (assenti con un core vecchio o se il log non li ha). */
  freq_hz?: number;
  name?: string;
  qth?: string;
  /** Il commento del QSO (assente con un core vecchio o se il log non ha il commento). */
  comment?: string;
  /** Il numero del QSO nel log interno di Aurora, per correggerlo; assente nel log di Log4OM2 (sola lettura). */
  id?: number;
  /** Il numero della riga nel database di Log4OM2 (`qsoid`), per cancellarla da Aurora se l'utente lo ha acceso. */
  l4id?: number;
  /** Lo scambio del contest inviato e ricevuto (seriale, stato o sezione); assente fuori da un contest. */
  exch_sent?: string;
  exch_rcvd?: string;
}

export interface Log4omView {
  total: number;
  qsos: Log4omQso[];
  /** Da dove vengono i QSO: il log di Log4OM2 (sola lettura) o il log interno di Aurora (assente con un core vecchio). */
  source?: 'log4om' | 'aurora';
}

export async function getLog4om(limit: number): Promise<Log4omView> {
  return (await (await request(`/log4om?limit=${limit}`)).json()) as Log4omView;
}

/** Una versione pubblicata di Aurora sul repository. */
export interface UpdateRelease {
  tag: string;
  version: string;
  name: string;
  notes: string;
  url: string;
  published_at: string;
  prerelease: boolean;
}

/** Stato degli aggiornamenti: versione in uso, impostazioni (senza il token) e ultimo esito. */
export interface UpdateStatus {
  current: string;
  enabled: boolean;
  repo: string;
  interval_hours: number;
  prereleases: boolean;
  has_token: boolean;
  checked_at_ms: number;
  available: UpdateRelease | null;
  latest: UpdateRelease | null;
  error: string | null;
  /** Il programma Windows sa installare la versione nuova da solo (pacchetto e firma ci sono). */
  can_install?: boolean;
  /** Lo scaricamento del pacchetto durante «Installa e riavvia». */
  download?: { file: string; done: number; total: number } | null;
  /** La preparazione dell'aggiornamento: il core scarica in anticipo la versione nuova e ne controlla la firma (Aurora 0.11.200+). */
  stage?: UpdateStage;
  /** Aggiornamento chiesto dal tray: niente locandina (un core piu' vecchio non lo manda). */
  quiet?: boolean;
}

/** A che punto e' la preparazione: `ready` = pacchetto completo e firmato, «Installa» non riscarica. */
export type UpdatePhase = 'idle' | 'downloading' | 'verifying' | 'ready' | 'installing' | 'error';

export interface UpdateStage {
  phase: UpdatePhase;
  version: string;
  file: string;
  done: number;
  total: number;
  percent: number | null;
  /** Velocita' media dello scaricamento (byte al secondo). */
  speed_bps: number;
  /** Secondi che mancano alla fine dello scaricamento. */
  eta_s: number | null;
  error: string | null;
}

/** Riprova a scaricare in anticipo la versione nuova (dopo uno scaricamento non riuscito): risponde subito, l'avanzamento e' in `stage`. */
export async function downloadUpdate(): Promise<UpdateStatus> {
  return (await (await request('/update/download', { method: 'POST' })).json()) as UpdateStatus;
}

/** Le impostazioni che si mandano: `token` assente = lo si lascia, vuoto = lo si toglie. */
export interface UpdateConfigInput {
  enabled: boolean;
  repo: string;
  interval_hours: number;
  prereleases: boolean;
  token?: string;
}

export async function getUpdate(): Promise<UpdateStatus> {
  return (await (await request('/update')).json()) as UpdateStatus;
}

export async function putUpdate(input: UpdateConfigInput): Promise<UpdateStatus> {
  return (await (await request('/update', { ...jsonInit(input), method: 'PUT' })).json()) as UpdateStatus;
}

/** Controlla subito se c'e' una versione nuova (serve internet). */
/** Installa la versione nuova (solo dal PC): scarica, controlla la firma, installa e riapre Aurora. */
export async function installUpdate(): Promise<{ version: string }> {
  return (await (await request('/update/install', { method: 'POST' })).json()) as { version: string };
}

/** Cosa offre la diagnostica da qui (`crash_folder`, `support_bundle`: solo dal PC stesso). */
export async function getDiagnostics(): Promise<{ crash_folder: boolean; support_bundle?: boolean }> {
  return (await (await request('/diagnostics')).json()) as { crash_folder: boolean; support_bundle?: boolean };
}

/** Il pacchetto per l'assistenza appena creato sul Desktop, con quanto serve al messaggio di posta. */
export interface SupportBundle {
  name: string;
  path: string;
  version: string;
  call: string;
  radio: string;
  ptt: string;
}

/** Crea sul Desktop lo zip per l'assistenza (log, crash, impostazioni senza password) e lo mostra in Esplora file. */
export async function prepareSupportBundle(lang: string): Promise<SupportBundle> {
  const body = JSON.stringify({ lang, local_offset_min: -new Date().getTimezoneOffset() });
  return (await (await request('/diagnostics/support-bundle', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body })).json()) as SupportBundle;
}

/** Riapre Esplora file sull'ultimo pacchetto creato. */
export async function revealSupportBundle(): Promise<void> {
  await request('/diagnostics/support-bundle/reveal', { method: 'POST' });
}

/** Apre in Esplora risorse la cartella dei crash (minidump e rapporti). */
export async function openCrashFolder(): Promise<void> {
  await request('/diagnostics/crash-folder', { method: 'POST' });
}

export async function checkUpdate(): Promise<UpdateStatus> {
  return (await (await request('/update/check', { method: 'POST' })).json()) as UpdateStatus;
}

/** La lista dei desiderati e gli ultimi avvisi. */
export async function getWishlist(): Promise<{ config: Wishlist; recent: WantedAlert[] }> {
  return (await (await request('/wishlist')).json()) as { config: Wishlist; recent: WantedAlert[] };
}

export async function putWishlist(config: Wishlist): Promise<Wishlist> {
  const body = (await (await request('/wishlist', { ...jsonInit(config), method: 'PUT' })).json()) as { config: Wishlist };
  return body.config;
}

/** Manda un avviso di prova; `phone` dice l'esito verso il telefono: `no_url`, `sent` o `failed`. */
export async function testWishlist(): Promise<'no_url' | 'sent' | 'failed'> {
  const body = (await (await request('/wishlist/test', { method: 'POST' })).json()) as { phone: 'no_url' | 'sent' | 'failed' };
  return body.phone;
}

/** Un quadrato locatore (4 caratteri) con QSO nel log: quanti e su quali bande. */
export interface WorkedSquare {
  grid: string;
  count: number;
  bands: string[];
}

/** Un quadrato lavorato su una banda in un modo, con le conferme (per la Mappa DX). */
export interface WorkedGridCell {
  grid: string;
  band: string;
  mode: string;
  qsos: number;
  confirmed: number;
  unconfirmed: number;
}

/** I quadrati locatore gia' lavorati (per la mappa); `cells` per banda, modo e conferma quando il core li ha. */
export async function getWorkedMap(): Promise<{ squares: WorkedSquare[]; cells?: WorkedGridCell[] }> {
  return (await (await request('/map/worked')).json()) as { squares: WorkedSquare[]; cells?: WorkedGridCell[] };
}

/** La scheda DXCC: paesi lavorati per banda e modo e, con `call`, le etichette NEW ONE / NEW BAND / NEW MODE / NEW GRID / GRID BAND / GRID MODE. */
export async function getDxccMatrix(query: DxccQuery = {}): Promise<DxccMatrix> {
  return (await (await request(`/dxcc-matrix${dxccQueryString(query)}`)).json()) as DxccMatrix;
}

/** Cosa ha fatto l'importazione di un file ADIF nel log interno. */
export interface LogImportResult {
  read: number;
  added: number;
  duplicates: number;
  skipped: number;
}

/** Aggiunge al log interno i QSO di un file ADIF scelto dall’utente, senza doppioni. Solo dalla rete di casa. */
export async function importLog(file: Blob): Promise<LogImportResult> {
  return (await (await request('/log/import', { method: 'POST', headers: { 'content-type': 'text/plain' }, body: file })).json()) as LogImportResult;
}

/** Per la finestra di «Nuovo log vuoto»: quanti QSO ha il log interno, il suo file e la cartella dove va l'archivio. */
export interface NewLogInfo {
  qsos: number;
  file: string;
  folder: string;
}

export async function newLogInfo(): Promise<NewLogInfo> {
  return (await (await request('/log/new-empty')).json()) as NewLogInfo;
}

/** «Nuovo log vuoto»: `keep` mette da parte il log attuale (risponde `archive`), `replace` lo cancella (risponde `deleted`). */
export async function startNewLog(mode: 'keep' | 'replace'): Promise<{ archived?: number; archive?: string; deleted?: number }> {
  return (await (await request('/log/new-empty', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(mode === 'replace' ? { mode, confirm: 'DELETE' } : { mode }) })).json()) as {
    archived?: number;
    archive?: string;
    deleted?: number;
  };
}

/** Copia delle impostazioni sul Desktop (solo dal PC stesso). */
export async function makeSettingsBackup(): Promise<{ ok: boolean; path: string; name: string; files: number }> {
  return (await (await request('/settings-backup', { method: 'POST' })).json()) as { ok: boolean; path: string; name: string; files: number };
}

/** Ripristino da una copia: i file si applicano alla prossima apertura di Aurora. */
export async function restoreSettingsBackup(file: Blob): Promise<{ ok: boolean; files: number }> {
  return (await (await request('/settings-restore', { method: 'POST', headers: { 'content-type': 'application/zip' }, body: file })).json()) as { ok: boolean; files: number };
}

/** I numeri dei QSO in forma corta, a intervalli: `[1,2,3,7,9,10]` -> `1-3,7,9-10` (l'indirizzo resta corto anche con migliaia di QSO). */
export function compactIds(ids: Iterable<number>): string {
  const sorted = [...new Set(ids)].sort((a, b) => a - b);
  const parts: string[] = [];
  let i = 0;
  while (i < sorted.length) {
    let j = i;
    while (j + 1 < sorted.length && sorted[j + 1] === sorted[j]! + 1) j++;
    parts.push(i === j ? `${sorted[i]}` : `${sorted[i]}-${sorted[j]}`);
    i = j + 1;
  }
  return parts.join(',');
}

/** L'indirizzo da cui si scarica il log interno come file ADIF (`from` e `to` come `AAAA-MM-GG`, facoltativi; `ids` = solo quei QSO). */
export function logExportUrl(from?: string, to?: string, ids?: Iterable<number>): string {
  const p = new URLSearchParams();
  if (from) p.set('from', from);
  if (to) p.set('to', to);
  if (ids) p.set('ids', compactIds(ids));
  const q = p.toString();
  return `${BASE}/log/export.adi${q ? `?${q}` : ''}`;
}

/** Un QSO del log interno, per la pagina di esportazione. `date` e' `AAAA-MM-GG`, `time` `HH:MM:SS` (UTC). */
export interface LogQso {
  id: number;
  date: string;
  time: string;
  call: string;
  band: string;
  mode: string;
  freq_hz: number;
  rst_sent: string;
  rst_rcvd: string;
  grid: string;
  country: string;
  /** Nome e QTH del corrispondente (assenti con un core vecchio). */
  name?: string;
  qth?: string;
  /** Stato USA (ADIF STATE, `OH`, `TX`; assente con un core vecchio). */
  state?: string;
  /** QSL di carta inviata e ricevuta (ADIF QSL_SENT e QSL_RCVD): `Y`, `N` o vuoto (non indicato). Ricevuta `Y` = QSO confermato. */
  qsl_sent?: QslFlag;
  qsl_rcvd?: QslFlag;
  /** Il commento (assente con un core vecchio; vuoto per i QSO registrati prima che il log lo conservasse). */
  comment?: string;
  /** Inviata/ricevuta per servizio (QSL, eQSL, LoTW, QRZ.com, HamQTH, HRDLog, Club Log; assente con un core vecchio). */
  services?: QslStatus[];
  /** Confermato: almeno una ricevuta `Y` tra QSL, eQSL, LoTW e QRZ.com (calcolato dal core). */
  confirmed?: boolean;
}

/** Lo stato di una conferma (valori ADIF): `Y` si', `N` no, `R` richiesta, `Q` in coda, `I` ignora, vuoto = non indicato. */
export type QslFlag = '' | 'Y' | 'N' | 'R' | 'Q' | 'I';

/** I servizi di conferma, nell'ordine della scheda QSL. */
export type QslServiceKey = 'qsl' | 'eqsl' | 'lotw' | 'qrz' | 'hamqth' | 'hrdlog' | 'clublog';

/** Inviata e ricevuta di un servizio per un QSO: date `AAAAMMGG` (o vuote), via `B` bureau, `D` diretta, `E` elettronica, `M` manager. */
export interface QslStatus {
  service: QslServiceKey;
  sent: QslFlag;
  rcvd: QslFlag;
  sent_date: string;
  rcvd_date: string;
  sent_via: string;
  rcvd_via: string;
}

export interface LogQsos {
  total: number;
  qsos: LogQso[];
  /** Vero se da qui «Salva ADIF…» apre la finestra di Windows (programma Windows, dal PC stesso). */
  save_dialog: boolean;
}

export async function getLogQsos(): Promise<LogQsos> {
  return (await (await request('/log/qsos')).json()) as LogQsos;
}

/** Cancella i QSO scelti, o tutto il log con `all: true`. */
export async function deleteLogQsos(choice: { ids: number[] } | { all: true }): Promise<{ deleted: number }> {
  return (await (await request('/log/qsos', { method: 'DELETE', headers: { 'content-type': 'application/json' }, body: JSON.stringify(choice) })).json()) as { deleted: number };
}

/** Un QSO del log interno, dal suo numero. */
export async function getLogQso(id: number): Promise<LogQso> {
  return (await (await request(`/log/qsos/${id}`)).json()) as LogQso;
}

/** I campi di un QSO che si possono correggere (data `AAAA-MM-GG`, ora `HH:MM[:SS]` UTC). */
export type LogQsoPatch = Partial<Pick<LogQso, 'call' | 'date' | 'time' | 'band' | 'mode' | 'freq_hz' | 'rst_sent' | 'rst_rcvd' | 'grid' | 'name' | 'qth' | 'state' | 'qsl_sent' | 'qsl_rcvd' | 'comment' | 'services'>>;

/** Corregge un QSO gia' a log: si mandano i soli campi cambiati. Torna il QSO com'e' dopo la correzione. */
export async function editLogQso(id: number, patch: LogQsoPatch): Promise<LogQso> {
  const r = (await (await request(`/log/qsos/${id}`, { ...jsonInit(patch), method: 'PATCH' })).json()) as { qso: LogQso };
  return r.qso;
}

/** Cancella un QSO dal log interno (e dal file ADIF di Aurora). */
export async function deleteLogQso(id: number): Promise<void> {
  await request(`/log/qsos/${id}`, { method: 'DELETE' });
}

/** Filtro di uno stato nel QSL Manager: vuoto = qualunque, un valore ADIF, `none` = non indicato, `noty` = tutto tranne Si'. */
export type QslStateFilter = '' | 'Y' | 'N' | 'R' | 'Q' | 'I' | 'none' | 'noty';

/** I criteri del QSL Manager (date `AAAA-MM-GG`, nominativo anche parziale). */
export interface QslSearchFilter {
  service: QslServiceKey;
  sent: QslStateFilter;
  rcvd: QslStateFilter;
  from: string;
  to: string;
  band: string;
  mode: string;
  call: string;
}

/** Esito della ricerca: tutti i numeri dei trovati e al piu' 2000 righe. */
export interface QslSearchResult {
  total: number;
  ids: number[];
  qsos: LogQso[];
}

/** QSL Manager: i QSO per stato di un servizio. */
export async function searchQsl(f: QslSearchFilter): Promise<QslSearchResult> {
  const q = new URLSearchParams();
  for (const [k, v] of Object.entries(f)) if (v) q.set(k, v);
  return (await (await request(`/log/qsl?${q.toString()}`)).json()) as QslSearchResult;
}

/** Il cambio a gruppi: lato, stato, data (`AAAAMMGG` o vuota = resta) e via (solo carta, vuota = resta). */
export interface QslMarkRequest {
  service: QslServiceKey;
  side: 'sent' | 'rcvd';
  flag: QslFlag;
  date: string;
  via: string;
  ids: number[];
}

/** QSL Manager: cambia a gruppi inviata o ricevuta di un servizio; torna quanti QSO ha cambiato. */
export async function markQsl(m: QslMarkRequest): Promise<number> {
  const r = (await (await request('/log/qsl/mark', jsonInit(m))).json()) as { changed: number };
  return r.changed;
}

/** Cancella un QSO dal database di Log4OM2 (con Log4OM2 chiuso, dopo una copia di sicurezza accanto al file). Solo dal PC. */
export async function deleteLog4omQso(qsoid: number): Promise<{ deleted: number; backup: string }> {
  return (await (await request(`/log4om/qsos/${qsoid}`, { method: 'DELETE' })).json()) as { deleted: number; backup: string };
}

/** Un QSO scritto a mano (data `AAAA-MM-GG` e ora `HH:MM` UTC). */
export interface ManualQso {
  call: string;
  date: string;
  time: string;
  band: string;
  freq_hz: number;
  mode: string;
  rst_sent: string;
  rst_rcvd: string;
  grid: string;
  name: string;
  qth?: string;
  /** Stato USA (ADIF STATE) e QSL di carta inviata e ricevuta (`Y`, `N` o vuota). */
  state?: string;
  qsl_sent?: QslFlag;
  qsl_rcvd?: QslFlag;
  comment: string;
  /** Scambi del contest mandato e ricevuto (per il log del contest). */
  exch_sent?: string;
  exch_rcvd?: string;
  /** Modo di propagazione ADIF (`EME` dalla scheda Luna). */
  prop_mode?: string;
}

/** `contest`: salvato con un contest attivo (pagina dei modi testuali): il QSO entra anche nel log del contest. */
export async function addLogQso(q: ManualQso, contest = false): Promise<void> {
  await request('/log/qsos', fromContest(jsonInit(q), contest));
}

/** Il database di Log4OM2 per i QSO gia' fatti: percorso, da dove viene (`auto`, `chosen`, `env`, `none`), se e' bloccato da aurora.env. */
export interface Log4omDb {
  path: string | null;
  exists: boolean;
  source: 'auto' | 'chosen' | 'env' | 'none';
  locked: boolean;
  /** Si puo' aprire la finestra «Apri file» (programma Windows, dal PC stesso). */
  dialog?: boolean;
  /** QSO trovati nel file appena scelto. */
  count?: number | null;
}

export async function getLog4omDb(): Promise<Log4omDb> {
  return (await (await request('/log4om-db')).json()) as Log4omDb;
}

/** Cambia il database (`null` = non usarlo piu'): il core lo controlla e ricarica subito i QSO gia' fatti. */
export async function setLog4omDb(path: string | null): Promise<Log4omDb> {
  return (await (await request('/log4om-db', { method: 'PUT', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ path }) })).json()) as Log4omDb;
}

/** Apre la finestra «Apri file» del programma Windows per scegliere il database. */
/** La finestra «Apri file» del PC per scegliere il log ADIF di un altro programma (#162): il percorso scelto o `cancelled`. */
export async function chooseExtAdif(): Promise<{ path: string } | { cancelled: true }> {
  return (await (await request('/ext-adif/choose', { method: 'POST' })).json()) as { path: string } | { cancelled: true };
}

export async function chooseLog4omDb(): Promise<Log4omDb | { cancelled: true }> {
  return (await (await request('/log4om-db/choose', { method: 'POST' })).json()) as Log4omDb | { cancelled: true };
}

export type LogSaveResult = { ok: true; cancelled: true } | { ok: true; cancelled: false; path: string; count: number };

/** Salva i QSO scelti (o tutti) con la finestra «Salva con nome» del programma Windows. */
export async function saveLogAdif(choice: { ids: number[] } | { all: true }, format: 'adif' | 'cabrillo' = 'adif'): Promise<LogSaveResult> {
  return (await (await request('/log/export-save', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ ...choice, format }) })).json()) as LogSaveResult;
}

export async function getStats(): Promise<StatsResponse> {
  return (await (await request('/stats')).json()) as StatsResponse;
}

export type ControlId =
  | 'autoseq' | 'tx_period' | 'single_qso' | 'answer_all' | 'jt_both' | 'ap_list' | 'mtd' | 'wait_call' | 'pounce' | 'answer_b4' | 'answer_b4_year' | 'ignore_b4_recent' | 'bypass' | 'skip_tx1' | 'rrr' | 'split' | 'show_wanted'
  | 'auto_tx' | 'enable_tx' | 'hound' | 'jt' | 'monitor' | 'swl' | 'sync' | 'agc' | 'filter' | 'decode' | 'erase' | 'stop_rx' | 'clear_dx' | 'gen_msgs' | 'rx_to_tx' | 'tx_to_rx' | 'hold_tx' | 'fox' | 'q65_gauss' | 'q65_clear_avg' | 'jt65_clear_avg' | 'q65_eme' | 'q65_drift' | 'q65_contest' | 'msk_sh' | 'msk144_period' | 'wspr_dbm' | 'wspr_pct' | 'wspr_type1' | 'tx_level_windows' | 'pwr_band_memory' | 'pwr_tune_memory';

/** Stato degli interruttori del motore (AutoSeq, 1 QSO, Abilita Tx...). */
export async function getControls(): Promise<Partial<Record<ControlId, boolean>>> {
  const body = (await (await request('/controls')).json()) as { controls?: Partial<Record<ControlId, boolean>>; values?: unknown; tx?: unknown };
  // la stessa lettura porta anche i sei messaggi Tx del motore e quello selezionato
  useEngineTx.getState().set(parseEngineTx(body.tx));
  // e i controlli a valore numerico (la deriva di Q65)
  useControlValues.getState().set(parseControlValues(body.values));
  return body.controls ?? {};
}

/** Porta un interruttore allo stato voluto, o preme un pulsante semplice (senza `on`). */
export async function postControl(id: ControlId, on?: boolean): Promise<void> {
  await request('/commands/control', jsonInit(on === undefined ? { id } : { id, on }));
}

/** Imposta un controllo a valore numerico del motore (la deriva massima di Q65, 0-50 a passi di 5). */
export async function postControlValue(id: ControlId, value: number): Promise<void> {
  await request('/commands/control', jsonInit({ id, value }));
  useControlValues.getState().set({ ...useControlValues.getState().values, [id]: value });
}

/** I rapporti degli errori (facoltativi, spenti di fabbrica): impostazioni, identificativo anonimo, coda e crash da segnalare. */
export interface ReportsState {
  ask_after_crash: boolean;
  auto_errors: boolean;
  /** Una volta al giorno «questa installazione e' aperta» (codice casuale, versione, sistema). */
  count_active?: boolean;
  install_id: string;
  /** L'indirizzo del servizio e' stato scritto nel programma (non e' il segnaposto): senza, non parte niente. */
  configured: boolean;
  endpoint: string;
  crash_pending: boolean;
  /** I rapporti che aspettano la rete, esattamente come partiranno. */
  queue: unknown[];
  waiting: number;
  sent_today: number;
  max_per_day: number;
  /** Un rapporto d'esempio con i dati di questa stazione, gia' ripulito. */
  sample: unknown;
}

/** I file del pacchetto senza dati personali, con il testo che partirebbe. */
export interface ReportsPreview {
  files: { name: string; bytes: number; text: string }[];
  bytes: number;
  configured: boolean;
  endpoint: string;
}

export async function getReports(): Promise<ReportsState> {
  return (await (await request('/reports')).json()) as ReportsState;
}

export async function putReports(input: { ask_after_crash?: boolean; auto_errors?: boolean; count_active?: boolean }): Promise<ReportsState> {
  return (await (await request('/reports', { ...jsonInit(input), method: 'PUT' })).json()) as ReportsState;
}

/** Un identificativo dell'installazione nuovo. */
export async function newReportsId(): Promise<ReportsState> {
  return (await (await request('/reports/install-id', { method: 'POST' })).json()) as ReportsState;
}

export async function previewCrashReport(): Promise<ReportsPreview> {
  return (await (await request('/reports/crash/preview', { method: 'POST' })).json()) as ReportsPreview;
}

export async function sendCrashReport(): Promise<{ ok: boolean; code: string }> {
  return (await (await request('/reports/crash/send', { method: 'POST' })).json()) as { ok: boolean; code: string };
}

export async function dismissCrashReport(): Promise<void> {
  await request('/reports/crash/dismiss', { method: 'POST' });
}

/** Manda a chi sviluppa Aurora il pacchetto senza dati personali; il codice breve si dice a chi aiuta. */
export async function sendSupportBundle(): Promise<{ ok: boolean; code: string }> {
  // prima i dati aggiornati dell'interfaccia (finestra, schermo, errori della pagina): finiscono nel pacchetto
  await sendUiSnapshot(2500);
  return (await (await request('/reports/bundle/send', { method: 'POST' })).json()) as { ok: boolean; code: string };
}

/** QMAP: da dove arriva l'I/Q e cosa cercare. */
export interface QmapConfig {
  source: 'off' | 'tci' | 'file';
  tci_address: string;
  sample_rate: number;
  file_path: string;
  center_hz: number;
  period_s: number;
  submodes: number[];
  span_hz: number;
  fading: boolean;
  /** Con 60 s cerca anche i Q65-30 nelle due meta' del minuto. */
  also_30: boolean;
  /** Media dei periodi per ogni segnale. */
  average: boolean;
}

/** Un messaggio Q65 trovato nella fetta. */
export interface QmapDecode {
  offset_hz: number;
  rf_hz: number | null;
  /** Frequenza «sked»: meno meta' del Doppler della propria eco. */
  sked_hz: number | null;
  period_s: number;
  submode: number;
  mode: string;
  /** Meta' del minuto per i Q65-30 (0 prima, 1 seconda). */
  iseq: number;
  /** Periodi sommati (1 = uno solo). */
  averaged: number;
  snr_db: number;
  dt_s: number;
  text: string;
  sync: number;
}

export interface QmapSnapshot {
  config: QmapConfig;
  state: 'off' | 'connecting' | 'receiving' | 'decoding' | 'error';
  message: string;
  sample_rate: number;
  center_hz: number | null;
  decodes: QmapDecode[];
  candidates: number;
  spectrum_db: number[];
  spectrum_low_hz: number;
  spectrum_high_hz: number;
  period_start_ms: number;
  updated_ms: number;
  /** Secondi di dati dell'ultimo passaggio. */
  pass_s: number;
  /** Segnali con una media in corso. */
  averaging: number;
  /** La Luna e il Doppler della propria eco (serve il locatore nelle impostazioni). */
  moon: QmapMoon | null;
}

export interface QmapMoon {
  az_deg: number;
  el_deg: number;
  self_doppler_hz: number;
  freq_mhz: number;
  echo_delay_s: number;
  dec_deg: number;
}

export async function getQmap(): Promise<QmapSnapshot> {
  return (await (await request('/qmap')).json()) as QmapSnapshot;
}

export async function putQmap(config: QmapConfig): Promise<QmapSnapshot> {
  return (await (await request('/qmap', { ...jsonInit(config), method: 'PUT' })).json()) as QmapSnapshot;
}

export async function postQmapDecode(): Promise<void> {
  await request('/qmap/decode', { method: 'POST' });
}

/** «Cancella media». */
export async function postQmapClearAverage(): Promise<void> {
  await request('/qmap/clear-average', { method: 'POST' });
}

/** Clic su un messaggio: Q65 con il suo periodo e sottomodo, radio con il tono 0 a 1000 Hz. */
export async function postQmapTune(rf_hz: number, period_s: number, submode: number): Promise<{ ok: boolean; dial_hz: number; mode: string }> {
  return (await (await request('/qmap/tune', jsonInit({ rf_hz, period_s, submode }))).json()) as { ok: boolean; dial_hz: number; mode: string };
}

// --- SSTV (crate mode-sstv) ---

export interface SstvModeInfo {
  id: string;
  name: string;
  width: number;
  height: number;
  vis: number;
  seconds: number;
  color: 'rgb' | 'yuv';
}

export interface SstvSettings {
  default_mode: string;
  auto_save: boolean;
  save_tx: boolean;
  auto_receive: boolean;
  lock_mode: string | null;
  folder: string;
  /** Cartella da cui si prendono le foto da trasmettere (vuota: nessuna). */
  tx_folder: string;
  rx_offset_hz: number;
  tx_offset_hz: number;
  slant_ppm: number;
  /** Il nominativo della stazione in FSK dopo ogni immagine (formato di MMSSTV). Assente con un motore vecchio. */
  fsk_id?: boolean;
  /** Modo riconosciuto anche senza VIS, dal periodo delle righe. Assente con un motore vecchio. */
  auto_sync?: boolean;
  /** Pulsanti del tono di accesso al ripetitore nella pagina SSTV (di fabbrica spenti). Assente con un motore vecchio. */
  repeater_tone?: boolean;
  /** Frequenza del tono di accesso (Hz, 300-3000, di fabbrica 1750). */
  repeater_tone_hz?: number;
  /** Durata del tono di accesso (secondi, 0,5-10, di fabbrica 3). */
  repeater_tone_s?: number;
  /** Analogico o digitale (HamDRM, senza VIS: si sceglie a mano). Assente con un motore vecchio = analogico. */
  family?: SstvFamily;
  /** Robustezza e banda della trasmissione digitale. */
  digital?: SstvDigitalSettings;
}

export type SstvFamily = 'analog' | 'digital';
/** Robustezza HamDRM: A piu' veloce, B normale, E piu' robusta. */
export type SstvRobustness = 'A' | 'B' | 'E';
/** Banda: stretta (~2,3 kHz) o larga (~2,5 kHz). */
export type SstvBandwidth = 'narrow' | 'wide';
export type SstvQam = 'qam4' | 'qam16' | 'qam64';
export type SstvInterleave = 'short' | 'long';
export type SstvProtection = 'high' | 'normal';
export type SstvReedSolomon = 'none' | 'rs1' | 'rs2' | 'rs3' | 'rs4';
export interface SstvDigitalSettings {
  robustness: SstvRobustness;
  bandwidth: SstvBandwidth;
  /** Opzioni avanzate (assenti con un motore vecchio: valgono 16-QAM, corto, alta, RS2). */
  qam?: SstvQam;
  interleave?: SstvInterleave;
  protection?: SstvProtection;
  rs?: SstvReedSolomon;
}
/** Id del modo digitale nella cronologia e nella trasmissione. */
export const SSTV_DIGITAL_MODE = 'hamdrm';

/** Ricezione digitale: aggancio, avanzamento del file e qualita'. */
export interface SstvDigitalRx {
  locked: boolean;
  robustness: SstvRobustness | null;
  bandwidth: SstvBandwidth | null;
  /** Parametri del MSC letti dal FAC (assenti con un motore vecchio). */
  qam?: SstvQam | null;
  interleave?: SstvInterleave | null;
  protection?: SstvProtection | null;
  /** Spie: FAC e MSC con CRC giusto nell'ultima supertrama / trama (tempo e trama = `locked`). */
  fac_ok?: boolean;
  msc_ok?: boolean;
  received: number;
  total: number;
  /** Segmenti noti: il totale, o il piu' alto visto + 1. */
  known?: number;
  quality: number;
  call: string | null;
  /** Segmenti mancanti del file in arrivo (o di quello rimasto incompleto) e i primi per numero. */
  missing?: number;
  missing_list?: number[];
  /** File rimasto incompleto: il BSR (richiesta di ripetizione) e' pronto da mandare. */
  bsr_ready?: boolean;
}

export interface SstvRxStatus {
  listening: boolean;
  receiving: boolean;
  mode: string | null;
  width: number;
  height: number;
  rows: number;
  sync: number;
  offset_hz: number;
  level_db: number;
  last_image: string | null;
  /** Come e' partita l'immagine: `vis`, `sync` (dal periodo delle righe, senza VIS) o `forced`. */
  source?: string | null;
  /** L'ultimo nominativo letto dall'FSK ID dopo un'immagine. */
  last_call?: string | null;
  /** Correzione di sintonia a mano (Hz, passi da 6,25; 0 = AFC). */
  tune_hz?: number;
  /** Istogramma dei livelli degli ultimi secondi: 256 cassetti da 6,25 Hz (1900 Hz = 128), valori 0-40. */
  hist?: number[];
  /** Solo con la famiglia digitale. */
  digital?: SstvDigitalRx | null;
}

export interface SstvTxStatus {
  state: string;
  mode: string | null;
  progress: number;
  elapsed_s: number;
  total_s: number;
  message: string | null;
}

export interface SstvSnapshot {
  rx: SstvRxStatus;
  tx: SstvTxStatus;
  settings: SstvSettings;
  folder: string;
  can_transmit: boolean;
  modes: SstvModeInfo[];
  /** L'SSTV digitale riceve / trasmette davvero (falso finche' il motore digitale non e' pronto o con un motore vecchio). */
  digital_rx_available?: boolean;
  digital_tx_available?: boolean;
  /** Byte massimi dell'immagine compressa con le impostazioni digitali attuali, e tempo massimo (s). */
  digital_capacity_bytes?: number | null;
  digital_max_seconds?: number | null;
}

export interface SstvImageEntry {
  id: string;
  file: string;
  direction: string;
  mode: string;
  width: number;
  height: number;
  time_ms: number;
  sync_quality?: number;
  offset_hz?: number;
  /** Scarto dell'orologio misurato su questa immagine (ppm). */
  clock_ppm?: number;
  complete: boolean;
  call?: string;
}

export async function getSstv(): Promise<SstvSnapshot> {
  return (await (await request('/sstv')).json()) as SstvSnapshot;
}

export async function putSstv(settings: SstvSettings): Promise<SstvSnapshot> {
  return (await (await request('/sstv', { ...jsonInit(settings), method: 'PUT' })).json()) as SstvSnapshot;
}

// i comandi dell'ascolto SSTV arrivano al core nell'ordine in cui sono partiti (uscire e rientrare subito nella pagina)
const sstvRxQueue = inOrder();

export async function sstvRx(action: 'start' | 'stop' | 'cancel'): Promise<void> {
  await sstvRxQueue(() => request(`/sstv/rx/${action}`, { method: 'POST' }));
}

/** La pagina SSTV `id` e' aperta (battito) o e' stata lasciata: il core spegne l'ascolto quando non ne resta nessuna. */
export async function sstvRxPage(action: 'hold' | 'release', id: string): Promise<void> {
  await sstvRxQueue(() => request(`/sstv/rx/${action}?id=${encodeURIComponent(id)}`, { method: 'POST', keepalive: true }));
}

const sstvCleanQueue = inOrder();

/**
 * La vista «Pulita» in diretta per la pagina `id`: `on` accende o rinnova (battito ogni 5 s) con ordine e levigatezza, `false` la spegne.
 * Le righe pulite arrivano spinte dal core con l'evento `rx_clean_rows`. Le richieste partono in ordine (uno spegnimento non scavalca
 * la riaccensione).
 */
export async function sstvCleanLive(id: string, order: number, smooth: number, on: boolean): Promise<void> {
  await sstvCleanQueue(() => request(`/sstv/rx/clean/live?id=${encodeURIComponent(id)}&order=${order}&smooth=${smooth}&on=${on}`, { method: 'POST', keepalive: true }));
}

/** Correzione di sintonia a mano in passi da 6,25 Hz (da -32 a +32): l'immagine si ridisegna subito. */
export async function sstvTune(steps: number): Promise<void> {
  await request('/sstv/rx/tune', jsonInit({ steps }));
}

export async function sstvForce(mode: string): Promise<void> {
  await request('/sstv/rx/force', jsonInit({ mode }));
}

export async function getSstvImages(): Promise<SstvImageEntry[]> {
  return ((await (await request('/sstv/images')).json()) as { images: SstvImageEntry[] }).images;
}

/** Indirizzo del PNG di un'immagine dell'archivio (per <img>). */
/** Le foto della cartella scelta per la trasmissione (solo dal PC di Aurora). */
export async function getSstvTxFolder(): Promise<{ folder: string; files: { name: string; size: number }[] }> {
  return (await (await request('/sstv/tx-folder')).json()) as { folder: string; files: { name: string; size: number }[] };
}

export async function getSstvTxPhoto(name: string): Promise<Blob> {
  return await (await request('/sstv/tx-folder/file?name=' + encodeURIComponent(name))).blob();
}

/** Cancella piu' immagini dell'archivio in una volta. */
export async function deleteSstvImages(ids: string[]): Promise<number> {
  const res = await request('/sstv/images/delete', jsonInit({ ids }));
  return ((await res.json()) as { deleted: number }).deleted;
}

/** Cancella delle foto dalla cartella da cui si trasmette (solo dal PC di Aurora; vanno via dal disco). */
export async function deleteSstvTxPhotos(names: string[]): Promise<number> {
  const res = await request('/sstv/tx-folder/delete', jsonInit({ names }));
  return ((await res.json()) as { deleted: number }).deleted;
}

export function sstvTxPhotoUrl(name: string): string {
  return `${BASE}/sstv/tx-folder/file?name=${encodeURIComponent(name)}`;
}

export function sstvImageUrl(id: string): string {
  return `${BASE}/sstv/images/${encodeURIComponent(id)}`;
}

/** L'immagine pulita dal rumore (ordine 1..6, levigatezza 0,05..2); l'originale non cambia. */
export function sstvImageCleanUrl(id: string, order: number, smooth: number): string {
  return `${BASE}/sstv/images/${encodeURIComponent(id)}/clean?order=${order}&smooth=${smooth}`;
}

/** Salva una foto dell'archivio con la finestra «Salva con nome» del programma Windows: il motore scrive i byte dell'immagine (pulita con `order` e `smooth`, o l'originale). Solo dal PC: altrove risponde 403/404 e si ripiega sul collegamento. */
export async function saveSstvImage(id: string, clean: { order: number; smooth: number } | null): Promise<{ cancelled: boolean; path?: string }> {
  const body = clean ? { clean: true, order: clean.order, smooth: clean.smooth } : { clean: false };
  return (await (await request(`/sstv/images/${encodeURIComponent(id)}/save`, jsonInit(body))).json()) as { cancelled: boolean; path?: string };
}

export async function getSstvImageCleanBlob(id: string, order: number, smooth: number): Promise<Blob> {
  return (await request(`/sstv/images/${encodeURIComponent(id)}/clean?order=${order}&smooth=${smooth}`)).blob();
}

export async function getSstvImageBlob(id: string): Promise<Blob> {
  return (await request(`/sstv/images/${encodeURIComponent(id)}`)).blob();
}

/** L'immagine in arrivo (o l'ultima finita) pulita dal rumore; `v` cambia l'indirizzo quando l'immagine cambia. */
export function sstvCurrentCleanUrl(order: number, smooth: number, v: number): string {
  return `${BASE}/sstv/rx/current/clean?order=${order}&smooth=${smooth}&v=${v}`;
}

export async function getSstvCurrentCleanBlob(order: number, smooth: number): Promise<Blob> {
  return (await request(`/sstv/rx/current/clean?order=${order}&smooth=${smooth}`)).blob();
}

export async function getSstvCurrentBlob(): Promise<Blob> {
  return (await request('/sstv/rx/current')).blob();
}

export async function deleteSstvImage(id: string): Promise<void> {
  await request(`/sstv/images/${encodeURIComponent(id)}`, { method: 'DELETE' });
}

/** Trasmette l'immagine composta (PNG alla risoluzione del modo); con `tone` prima va il tono di accesso al ripetitore. */
export async function sstvTransmit(mode: string, png: Blob, call?: string | null, tone = false): Promise<SstvTxStatus> {
  const q = new URLSearchParams({ mode });
  if (call) q.set('call', call);
  if (tone) q.set('tone', 'true');
  const res = await request(`/sstv/tx?${q.toString()}`, { method: 'POST', headers: { 'content-type': 'image/png' }, body: png });
  return ((await res.json()) as { tx: SstvTxStatus }).tx;
}

/** SSTV digitale: manda al corrispondente il BSR (segmenti mancanti) dell'ultimo file rimasto incompleto. */
export async function sstvTransmitBsr(): Promise<SstvTxStatus> {
  const res = await request(`/sstv/tx?mode=${SSTV_DIGITAL_MODE}&bsr=true`, { method: 'POST' });
  return ((await res.json()) as { tx: SstvTxStatus }).tx;
}

/** Trasmette il solo tono di accesso al ripetitore delle impostazioni SSTV. */
export async function sstvTransmitTone(): Promise<SstvTxStatus> {
  const res = await request('/sstv/tx/tone', { method: 'POST' });
  return ((await res.json()) as { tx: SstvTxStatus }).tx;
}

export async function sstvAbort(): Promise<void> {
  await request('/sstv/tx/abort', { method: 'POST' });
}

// ---- Modi testuali (PSK31/PSK63, RTTY): vedi docs/api.md ----

/** Una macro: `name` e' il tasto («F5», «Ctrl-F5»...) o un evento, `color` lo sfondo (0xRRGGBB). */
export interface DigiMacro {
  name: string;
  label: string;
  text: string;
  color: number | null;
}

export type RttyCharset = 'ita2' | 'lowercase' | 'cyrillic' | 'swedish';

/** Un profilo RTTY (Set 1-4): spostamento, velocita', Rev, ricevitore, set di caratteri, AFC, Snap, Squelch, UOS e soglia. */
export interface RttyProfile {
  shift_hz: number;
  baud: number;
  reverse: boolean;
  receiver: 'auto' | 'filters' | 'discriminator';
  charset: RttyCharset;
  afc: boolean;
  snap: boolean;
  squelch: boolean;
  uos: boolean;
  squelch_snr_db: number;
}

/** Olivia o Contestia: toni (4-64), banda (250-2000 Hz, centrata sulla frequenza di ricezione e di trasmissione), sincronismo e squelch. */
export interface OliviaSettings {
  tones: number;
  bandwidth_hz: number;
  /** Di quanti bin si cerca il segnale attorno alla frequenza scelta (2-32, 8 di base). */
  sync_margin: number;
  /** Su quanti blocchi si integra il sincronismo (2-32, 4 di base). */
  sync_integration: number;
  /** Soglia dello squelch sul rapporto segnale/rumore del sincronismo (dB, 0-40, 12 di base). */
  squelch_snr_db: number;
}

/** Le varianti di Throb: 1, 2, 4 simboli al secondo; ThrobX con 11 toni (ThrobX4 e' fuori standard, come in fldigi). */
export type ThrobVariant = 'throb1' | 'throb2' | 'throb4' | 'throbx1' | 'throbx2' | 'throbx4';

/** Le varianti di MT63: banda di 500, 1000 o 2000 Hz con interleaving corto (s) o lungo (l). */
export type Mt63Variant = 'mt63_500s' | 'mt63_500l' | 'mt63_1000s' | 'mt63_1000l' | 'mt63_2000s' | 'mt63_2000l';

export interface DigiSettings {
  /** `ssb`: fonia, senza decodifica ne' testo trasmesso (log e contest). */
  mode: 'psk31' | 'psk63' | 'rtty' | 'cw' | 'ssb' | 'olivia' | 'contestia' | 'qpsk31' | 'throb' | 'amtor' | 'mt63' | 'jtty' | 'navtex';
  /** Olivia: 8 toni in 250 Hz di base (assente nei motori di prima). */
  olivia?: OliviaSettings;
  /** Contestia: 16 toni in 500 Hz di base (assente nei motori di prima). */
  contestia?: OliviaSettings;
  /** Throb: la variante (assente nei motori di prima: vale `throb2`). */
  throb?: ThrobVariant;
  /** MT63: la variante (assente nei motori di prima: vale `mt63_1000l`). */
  mt63?: Mt63Variant;
  /** MT63: integrazione lunga del sincronismo (32 simboli invece di 16: segnali deboli, aggancio piu' lento). */
  mt63_long_integ?: boolean;
  /** Velocita' della CW in parole al minuto. */
  cw_wpm: number;
  /** CW: la velocita' di trasmissione segue quella misurata in ricezione (interruttore «TX = RX»). */
  cw_wpm_follow_rx?: boolean;
  /** CW: il clic sul segnale porta anche la radio sul tono di 700 Hz (spento di base). */
  cw_click_tune?: boolean;
  /** CW: banda del filtro di ricezione (50, 100, 150, 250 o 500 Hz). */
  cw_bandwidth_hz: number;
  /** CW: soglia dello squelch sul rapporto segnale/rumore (dB in 3 kHz, -30..+20). */
  cw_squelch_snr_db: number;
  /** CW: decodifica SOM di fldigi (per il tasto a mano). */
  cw_som: boolean;
  /** CW: ricevitore preciso, o veloce con testo provvisorio corretto dal preciso. */
  cw_receiver?: 'precise' | 'fast';
  /** CW: uscita della trasmissione, audio della scheda o manipolatore esterno WinKeyer. */
  cw_output?: 'audio' | 'winkeyer' | 'tci';
  /** CW: impostazioni del WinKeyer. */
  winkeyer?: WinKeyerSettings;
  /** Anti-click della cascata mentre la pagina ascolta (acceso di base). */
  wf_anticlick: boolean;
  /** PSK: soglia dello squelch sulla qualita' della fase (0-100, come fldigi). */
  psk_squelch: number;
  rx_freq_hz: number;
  tx_follow_rx: boolean;
  tx_freq_hz: number;
  rtty_shift_hz: number;
  rtty_baud: number;
  /** RTTY: mark e space scambiati a mano («Rev»); con la radio in LSB il motore li inverte gia' da solo. */
  rtty_reverse: boolean;
  /** RTTY: UOS, dopo uno spazio si torna alle lettere (acceso di base, come fldigi). */
  rtty_uos: boolean;
  /** RTTY: soglia dello squelch sul rapporto segnale/rumore (dB, 0-40). */
  rtty_squelch_snr_db: number;
  /** RTTY: ricevitore a due filtri, a discriminatore di frequenza o scelto dallo spostamento (`auto`: discriminatore sotto i 40 Hz). */
  rtty_receiver: 'auto' | 'filters' | 'discriminator';
  /** RTTY: set di caratteri (ITA2 maiuscolo di base, minuscole, cirillico MTK-2, svedese). */
  rtty_charset: RttyCharset;
  /** RTTY: in attesa di testo si manda il «diddle» (LTRS) come MMTTY e fldigi; spento solo il tono di riposo. Acceso di base. */
  rtty_diddle: boolean;
  /** RTTY: i quattro profili della finestra «Impostazioni RTTY» e quello scelto (0-3), gia' copiato nei campi qui sopra. */
  rtty_profile: number;
  rtty_profiles: RttyProfile[];
  afc_on: boolean;
  /** Squelch acceso: la soglia e' quella del modo (`psk_squelch`, `rtty_squelch_snr_db`, `cw_squelch_snr_db`), sempre relativa. */
  squelch_on: boolean;
  snap_on: boolean;
  auto_receive: boolean;
  macros: DigiMacro[];
  /** Le macro di un modo (`psk31`, `psk63`, `rtty`): sostituiscono quelle di base con lo stesso nome. */
  mode_macros: Record<string, DigiMacro[]>;
  /** Per modo: `false` = le macro del modo sostituiscono quelle di base (opzione «Merge»); senza voce si uniscono. */
  merge_macros: Record<string, boolean>;
  /** CW: si decodificano tutti i segnali della banda audio (pannello «Segnali»). */
  band_cw?: boolean;
  /** PSK31 e PSK63: tutti i segnali della banda audio («browser», pannello «Segnali»). */
  band_psk?: boolean;
  /** RTTY: Radar, tutti i segnali RTTY della banda. */
  band_rtty?: boolean;
  /** Tutta la banda: i nominativi verificati come spot locali nel pannello del DX Cluster di Aurora (mai in rete). */
  local_spots?: boolean;
  /** Tutta la banda: spot locali solo di chi chiama CQ. */
  band_spots_cq_only?: boolean;
  /** Tutta la banda: convalida dei nominativi (`minimal`, `normal`, `strict`, `maximum`). */
  band_validation?: string;
  /** Tutta la banda (BIGScan): sensibilita' della soglia che apre i canali (`high`, `medium`, `low`; di base `medium`). CW e PSK. */
  band_sensitivity?: 'high' | 'medium' | 'low';
  /** Tutta la banda: risparmio energia (`auto` di base, `on`, `off`). Acceso: al massimo 16 canali e meno CPU. */
  power_save?: 'auto' | 'on' | 'off';
  /** Risparmio automatico: la pagina aperta sul PC lo giudica debole (meno di 6 processori logici o meno di 4 GB). */
  power_save_weak_pc?: boolean;
  /** Passabanda «a coltello» intorno alla frequenza di ricezione, davanti al ricevitore. */
  passband_on?: boolean;
  /** Larghezza del passabanda (Hz, 20-1000); 0 = quella di base del modo. */
  passband_hz?: number;
}

/** Un notch della ricezione: frequenza audio e larghezza della zona tolta (Hz). Non si salva. */
export interface DigiNotch {
  hz: number;
  width_hz: number;
}

/** Una finestra RX in piu': numero e frequenza audio (Hz). */
export interface ExtraRx {
  id: number;
  freq_hz: number;
  /** L'AFC di questa finestra (suo, non quello della ricezione principale). */
  afc?: boolean;
}

/** Le finestre RX in piu' (fino a 4); il loro testo arriva negli eventi `rx_text` con `rx_id`. */
export async function getExtraRx(): Promise<ExtraRx[]> {
  const body = (await (await request('/digi/extra-rx')).json()) as { extra?: ExtraRx[] };
  return body.extra ?? [];
}

export async function putExtraRx(extra: ExtraRx[]): Promise<ExtraRx[]> {
  const body = (await (await request('/digi/extra-rx', { ...jsonInit({ extra }), method: 'PUT' })).json()) as { extra?: ExtraRx[] };
  return body.extra ?? [];
}

export async function getDigiNotches(): Promise<DigiNotch[]> {
  const body = (await (await request('/digi/notches')).json()) as { notches?: DigiNotch[] };
  return Array.isArray(body.notches) ? body.notches : [];
}

/** Sostituisce tutti i notch (`[]` li toglie). */
export async function putDigiNotches(notches: DigiNotch[]): Promise<DigiNotch[]> {
  const body = (await (await request('/digi/notches', { ...jsonInit({ notches }), method: 'PUT' })).json()) as { notches?: DigiNotch[] };
  return Array.isArray(body.notches) ? body.notches : [];
}

/** I segnali di tutta la banda con lo storico di 60 s di ciascuno. */
export async function getDigiBand(): Promise<DigiSignal[]> {
  const body = (await (await request('/digi/band')).json()) as { signals?: unknown };
  const parsed = DigiSignalSchema.array().safeParse(body.signals ?? []);
  return parsed.success ? parsed.data : [];
}

/** Svuota tutta la banda: nel core i canali, il loro storico e i nominativi ripartono da zero. */
export async function clearDigiBand(): Promise<void> {
  await request('/digi/band/clear', { method: 'POST' });
}

export interface DigiSnapshot {
  /** `snr_db`: rapporto segnale/rumore del modo (RTTY quello dello squelch, PSK come fldigi, CW in 3 kHz, Olivia e Contestia quello del sincronismo); `imd_db` e `quality` (0-100) solo
   * in PSK; `wpm` la velocita' capita in CW; `radio_lsb`: la radio e' in LSB (RTTY invertito da solo). */
  rx: { listening: boolean; level_db: number; freq_hz: number; squelch_open: boolean; /** Segnale presente sulla frequenza di ricezione (indipendente dallo squelch). */ carrier?: boolean; /** JTTY: i messaggi degli ultimi 60 s con la frequenza del tono piu' basso. */ jtty_lines?: { text: string; freq_hz: number; complete: boolean; age_s: number }[]; snr_db?: number; imd_db?: number; quality?: number; wpm?: number; radio_lsb?: boolean };
  /** `open`: trasmissione aperta a levetta (resta in trasmissione, il testo scritto parte mentre si scrive). */
  tx: { state: string; progress: number; elapsed_s: number; total_s: number; message: string | null; open?: boolean };
  settings: DigiSettings;
  can_transmit: boolean;
  modes: { id: string; name: string }[];
  /** Il WinKeyer (core recenti). */
  keyer?: KeyerStatus;
}

export async function getDigi(): Promise<DigiSnapshot> {
  return (await (await request('/digi')).json()) as DigiSnapshot;
}

export async function putDigi(settings: DigiSettings): Promise<DigiSnapshot> {
  return (await (await request('/digi', { ...jsonInit(settings), method: 'PUT' })).json()) as DigiSnapshot;
}

// i comandi dell'ascolto dei modi testuali arrivano al core nell'ordine in cui sono partiti (uscire e rientrare subito nella pagina)
const digiRxQueue = inOrder();

export async function digiRx(action: 'start' | 'stop'): Promise<void> {
  await digiRxQueue(() => request(`/digi/rx/${action}`, { method: 'POST' }));
}

/** La pagina dei modi testuali `id` e' aperta (battito) o e' stata lasciata: il core spegne l'ascolto quando non ne resta nessuna. */
export async function digiRxPage(action: 'hold' | 'release', id: string): Promise<void> {
  await digiRxQueue(() => request(`/digi/rx/${action}?id=${encodeURIComponent(id)}`, { method: 'POST', keepalive: true }));
}

export async function digiTransmit(text: string): Promise<void> {
  await request('/digi/tx', jsonInit({ text }));
}

/** Una macro ripremuta: il testo non ancora partito si butta e `text` ricomincia da capo senza togliere il PTT; `open`: finito il
 * testo si resta in trasmissione. Restituisce quanti caratteri della trasmissione restano (gia' modulati). */
export async function digiTransmitRestart(text: string, open: boolean): Promise<number> {
  return ((await (await request('/digi/tx', jsonInit({ text, restart: true, open }))).json()) as { kept?: number }).kept ?? 0;
}

export interface DigiImported {
  folder: string;
  default_count: number;
  default_file: string | null;
  modes: Record<string, number>;
  skipped: number;
}

/** Importa le macro dai file di una cartella dell'utente, oppure (`defaults`) rimette quelle di Aurora; solo dal PC di Aurora. */
export async function importMacros(how: 'replace' | 'add' | 'defaults' = 'replace', folder?: string): Promise<{ imported: DigiImported; snapshot: DigiSnapshot }> {
  return (await (await request('/digi/import-macros', jsonInit({ how, ...(folder ? { folder } : {}) }))).json()) as { imported: DigiImported; snapshot: DigiSnapshot };
}

/** Una stringa CAT mandata alla radio cosi' com'e' (macro `<CATCMD:...>`); solo dal PC di Aurora e con Hamlib. */
export async function digiCat(cmd: string): Promise<void> {
  await request('/digi/cat', jsonInit({ cmd }));
}

/** Il testo di un file della cartella dei testi delle macro (macro `<TEXTFILE:nome>`); solo dal PC di Aurora. */
export async function digiTextFile(name: string): Promise<string> {
  return ((await (await request('/digi/textfile?name=' + encodeURIComponent(name))).json()) as { text: string }).text;
}

export async function digiAbort(): Promise<void> {
  await request('/digi/tx/abort', { method: 'POST' });
}

/** Le impostazioni del WinKeyer (K1EL WK2/WK3 e compatibili). */
export interface WinKeyerSettings {
  port: string;
  use_pot: boolean;
  pot_min_wpm: number;
  pot_range_wpm: number;
  weight: number;
  lead_ms: number;
  tail_ms: number;
  paddle: 'iambic_b' | 'iambic_a' | 'ultimatic' | 'bug';
  paddle_swap: boolean;
  ptt: boolean;
  sidetone: boolean;
  sidetone_hz: number;
  /** Rapporto punto/linea (33-66, 50 = 1:3). */
  ratio: number;
  /** Attesa del PTT dopo il paddle: 0 = 1 spazio di parola, 1 = 1,33, 2 = 1,67, 3 = 2. */
  hang_time: number;
  autospace: boolean;
  contest_spacing: boolean;
  key_comp_ms: number;
  first_extension_ms: number;
  /** 0 = spento. */
  farnsworth_wpm: number;
  /** Il paddle toccato durante una macro svuota il buffer e ferma la trasmissione. */
  paddle_breakin: boolean;
}

/** Lo stato del WinKeyer: collegato, porta, firmware (23 = WK2.3, 31 = WK3.1), velocita' del potenziometro. */
export interface KeyerStatus {
  connected: boolean;
  port: string;
  version: number;
  pot_wpm: number | null;
}

export const WINKEYER_DEFAULTS: WinKeyerSettings = {
  port: '',
  use_pot: false,
  pot_min_wpm: 10,
  pot_range_wpm: 25,
  weight: 50,
  lead_ms: 50,
  tail_ms: 100,
  paddle: 'iambic_b',
  paddle_swap: false,
  ptt: true,
  sidetone: true,
  sidetone_hz: 800,
  ratio: 50,
  hang_time: 0,
  autospace: false,
  contest_spacing: false,
  key_comp_ms: 0,
  first_extension_ms: 0,
  farnsworth_wpm: 0,
  paddle_breakin: true,
};

/** «Prova» del WinKeyer: manda «VVV»; risponde con la versione del firmware. */
export async function digiWinKeyerTest(): Promise<number> {
  return ((await (await request('/digi/winkeyer/test', { method: 'POST' })).json()) as { version: number }).version;
}

/** Apre la trasmissione (levetta RX/TX): resta in trasmissione finche' non si chiude; `text` e' il testo gia' scritto. */
/** Macro `<WKTEXT:...>` e `<WKHEX:...>`: testo o byte di comando al WinKeyer. */
export async function digiWinKeyerSend(body: { text?: string; hex?: string }): Promise<void> {
  await request('/digi/winkeyer/send', jsonInit(body));
}

/** Macro `<WAVE:nome>`, `<DTMF:cifre>`, `<TUNE:s>`, `<STARTPLAY:nome>`: un audio in trasmissione. */
export async function digiMacroPlay(body: { wave?: string; dtmf?: string; tune_s?: number; play?: string }): Promise<void> {
  await request('/digi/play', jsonInit(body));
}

/** Macro `<STARTRECORD>`, `<STOPRECORD>`, `<REPLAY:n>`: registrazione dell'audio ricevuto e rilettura degli ultimi secondi. */
export async function digiMacroRecord(body: { action: 'start' | 'stop' | 'replay'; name?: string; seconds?: number }): Promise<{ file?: string | null; samples?: number }> {
  return (await (await request('/digi/record', jsonInit(body))).json()) as { file?: string | null; samples?: number };
}

export async function digiTxOpen(text: string): Promise<void> {
  await request('/digi/tx/open', jsonInit({ text }));
}

/** Testo scritto durante la trasmissione: si accoda a quello che sta partendo. */
export async function digiTxType(text: string): Promise<void> {
  await request('/digi/tx/type', jsonInit({ text }));
}

/** Toglie fino a `count` caratteri non ancora partiti dalla fine del testo in coda; restituisce quanti ne ha tolti. */
export async function digiTxUnsend(count: number): Promise<number> {
  return ((await (await request('/digi/tx/unsend', jsonInit({ count }))).json()) as { removed: number }).removed;
}

/** Sostituisce il testo in coda dalla posizione `from` con `text` senza fermare la trasmissione; falso se `from` e' gia' modulato. */
export async function digiTxReplace(from: number, text: string): Promise<boolean> {
  return ((await (await request('/digi/tx/replace', jsonInit({ from, text }))).json()) as { replaced: boolean }).replaced;
}

/** Chiude la trasmissione aperta: finito il testo gia' scritto si torna in ricezione. */
export async function digiTxClose(): Promise<void> {
  await request('/digi/tx/close', { method: 'POST' });
}

// ---- Satelliti (orbite, passaggi, Doppler sulla radio e rotore): vedi docs/api.md ----

export interface SatTransponder {
  name: string;
  mode: string;
  up_low_hz: number;
  up_high_hz: number;
  down_low_hz: number;
  down_high_hz: number;
  inverting: boolean;
  tone_hz: number | null;
}

export interface SatInfo {
  norad: number;
  name: string;
  transponders: SatTransponder[];
  notes: string;
}

export interface SatSettings {
  selected: number | null;
  tracked: number[];
  transponder: number;
  down_hz: number | null;
  tx_offset_hz: number;
  doppler_on: boolean;
  rotor_on: boolean;
  rotor_preposition: boolean;
  /** Il rotore non riceve un nuovo comando sotto questo spostamento (gradi). */
  rotor_min_move_deg: number;
  /** Correzione dell'azimut mandato al rotore (gradi). */
  rotor_az_offset_deg: number;
  min_el_deg: number;
  /** Ripiego «due VFO» per le radio senza split da CAT: sperimentale, spento di fabbrica. */
  uplink_two_vfo: boolean;
  /** IC-820H: trasmissione con comandi CI-V diretti dopo una prova automatica (sperimentale, spento di fabbrica). */
  uplink_civ_ic820h?: boolean;
  /** Girando la manopola della radio la nuova ricezione diventa quella scelta e la trasmissione la segue (acceso di fabbrica). */
  follow_knob?: boolean;
  /** Doppler anche fuori dalla pagina dei satelliti, finche' il satellite e' su (spento di fabbrica, #165). */
  doppler_background?: boolean;
  uplink_interval_s: number;
  uplink_threshold_hz: number;
  /** Modo di ricezione e di trasmissione: Auto, USB, LSB, FM o CW. */
  rx_mode: string;
  tx_mode: string;
  /** Rotore, prima: secondi di anticipo sul sorgere (0 = solo all'AOS). */
  rotor_lead_s: number;
  /** Rotore, durante: elevazione da cui inizia a seguire, secondi tra due comandi. */
  rotor_start_el_deg: number;
  rotor_interval_s: number;
  /** Rotore, dopo il LOS: `stay`, `park` o `next`; posizione di parcheggio e ritardo in secondi. */
  rotor_after: 'stay' | 'park' | 'next';
  rotor_park_az_deg: number;
  rotor_park_el_deg: number;
  rotor_after_delay_s: number;
  map: string;
  /** I server da cui si scaricano i dati delle orbite. */
  tle_sources: string[];
  /** Ogni quante ore si aggiornano da soli; 0 = solo a mano. */
  tle_update_hours: number;
}

export interface SatLook {
  az_deg: number;
  el_deg: number;
  range_km: number;
  range_rate_kms: number;
  lat_deg: number;
  lon_deg: number;
  alt_km: number;
  speed_kms: number;
  rising: boolean;
}

export interface SatPass {
  aos_unix: number;
  los_unix: number;
  max_el_deg: number;
  max_el_unix: number;
  aos_az_deg: number;
  los_az_deg: number;
  max_az_deg: number;
  duration_s: number;
}

export interface SatPlan {
  down_nominal_hz: number;
  up_nominal_hz: number;
  rx_hz: number;
  tx_hz: number;
  rx_shift_hz: number;
  tx_shift_hz: number;
}

export interface SatNow {
  time_unix: number;
  norad: number | null;
  name: string;
  look: SatLook | null;
  visible: boolean;
  plan: SatPlan | null;
  radio: { ready: boolean; error: string | null; note?: string | null };
  radio_active: boolean;
  /** Il Doppler sta muovendo la radio con la pagina dei satelliti chiusa (#165). */
  radio_background?: boolean;
  rotor: { ready: boolean; active: boolean; az_deg: number; el_deg: number; error: string | null };
  next_pass: SatPass | null;
  next_path: [number, number][];
}

export interface SatSnapshot {
  observer: { lat_deg: number; lon_deg: number } | null;
  tle: { count: number; age_s: number | null; presets?: { name: string; url: string }[] };
  listing: { norad: number; name: string; has_tle: boolean }[];
  catalog: SatInfo[];
  settings: SatSettings;
  now: SatNow;
  sky: { sun_lat_deg: number; sun_lon_deg: number; moon_lat_deg: number; moon_lon_deg: number; time_unix: number };
  details: { norad: number; name: string; inclination_deg: number; eccentricity: number; revs_per_day: number; period_min: number; epoch_unix: number } | null;
  maps: string[];
}

export interface SatPosition {
  norad: number;
  name: string;
  lat_deg: number;
  lon_deg: number;
  alt_km: number;
  az_deg: number;
  el_deg: number;
  footprint_km: number;
  visible: boolean;
}

/** La lettura viene dalla pagina dei satelliti aperta davanti all'operatore (solo cosi' il Doppler in secondo piano puo' partire, #165). */
export async function getSatPage(): Promise<SatSnapshot> {
  return (await (await request('/sat?page=1')).json()) as SatSnapshot;
}

export async function getSat(): Promise<SatSnapshot> {
  return (await (await request('/sat')).json()) as SatSnapshot;
}

/** Stato del Doppler per le altre pagine (spia «DOPPLER»): non tiene aperta la pagina dei satelliti. */
export interface SatDopplerState {
  doppler_on: boolean;
  background: boolean;
  active: boolean;
  name: string;
}

export async function getSatDoppler(): Promise<SatDopplerState> {
  return (await (await request('/sat/doppler')).json()) as SatDopplerState;
}

export async function putSat(settings: SatSettings): Promise<SatSnapshot> {
  return (await (await request('/sat', { ...jsonInit(settings), method: 'PUT' })).json()) as SatSnapshot;
}

export async function satRefreshTle(): Promise<number> {
  return ((await (await request('/sat/tle/refresh', { method: 'POST' })).json()) as { count: number }).count;
}

export async function getSatPasses(norad: number, hours: number, minEl: number): Promise<SatPass[]> {
  return ((await (await request(`/sat/passes?norad=${norad}&hours=${hours}&min_el=${minEl}`)).json()) as { passes: SatPass[] }).passes;
}

/** Un passaggio con il satellite a cui appartiene (elenco unico di tutti i satelliti spuntati). */
export interface SatPassAll extends SatPass {
  norad: number;
  name: string;
}

export async function getSatPassesAll(hours: number, minEl: number): Promise<SatPassAll[]> {
  return ((await (await request(`/sat/passes-all?hours=${hours}&min_el=${minEl}`)).json()) as { passes: SatPassAll[] }).passes;
}

export async function getSatTrack(norad: number, minutes: number): Promise<[number, number][]> {
  return ((await (await request(`/sat/track?norad=${norad}&minutes=${minutes}`)).json()) as { points: [number, number][] }).points;
}

export async function getSatPositions(): Promise<SatPosition[]> {
  return ((await (await request('/sat/positions')).json()) as { positions: SatPosition[] }).positions;
}

/** Coordinate della Luna in cielo (gradi): geocentriche dal centro della Terra, topocentriche dalla stazione, con gli angoli orari. */
export interface MoonCoords {
  geo_ra_deg: number;
  geo_dec_deg: number;
  gha_deg: number;
  topo_ra_deg: number;
  topo_dec_deg: number;
  lha_deg: number;
  parallactic_deg: number;
}

/** La Luna vista dal locatore della stazione (gradi, km; sorgere e tramonto in secondi Unix, null se non entro 36 ore). */
export interface MoonNow {
  az_deg: number;
  el_deg: number;
  distance_km: number;
  rise_unix: number | null;
  set_unix: number | null;
  time_unix: number;
  sun_az_deg: number;
  sun_el_deg: number;
  /** Frequenza di base usata per Doppler e perdita (Hz). */
  freq_hz: number;
  /** Perdita del percorso Terra-Luna-Terra (dB). */
  path_loss_db: number;
  diameter_deg: number;
  /** Doppler della propria eco (Hz). */
  self_doppler_hz: number;
  /** Con il locatore del corrispondente: la Luna vista da lui e il Doppler verso di lui (Hz). */
  /** Longitudine della stazione (gradi, est positivo). */
  lon_deg: number;
  /** Coordinate della Luna: geocentriche e topocentriche (gradi). */
  coords: MoonCoords;
  dx: {
    grid: string;
    lon_deg: number;
    az_deg: number;
    el_deg: number;
    rise_unix: number | null;
    set_unix: number | null;
    doppler_hz: number;
    dx_self_doppler_hz: number;
    reciprocal_doppler_hz: number;
    /** Offset di polarizzazione spaziale rispetto alla stazione (-90..90 gradi). */
    polarization_offset_deg: number;
  } | null;
}

/** La Luna adesso per la stazione (frequenza di base in Hz, di base 144 MHz; locatore del corrispondente facoltativo); null senza locatore. */
export async function getSatMoon(freqHz?: number, dxGrid?: string): Promise<MoonNow | null> {
  const q = new URLSearchParams();
  if (freqHz !== undefined) q.set('freq_hz', String(freqHz));
  if (dxGrid) q.set('dx_grid', dxGrid);
  const qs = q.toString();
  return ((await (await request(qs ? `/sat/moon?${qs}` : '/sat/moon')).json()) as { moon: MoonNow | null }).moon;
}

/** Un giorno del calendario della Luna (orari in secondi Unix, null se quel giorno UTC non c'e'). */
export interface MoonDay {
  day: number;
  rise_unix: number | null;
  set_unix: number | null;
  max_el_deg: number;
}

/** Sorgere e tramonto della Luna per ogni giorno del mese (mese 1-12); null senza locatore. */
export async function getSatMoonCalendar(year: number, month: number): Promise<MoonDay[] | null> {
  return ((await (await request(`/sat/moon/calendar?year=${year}&month=${month}`)).json()) as { days: MoonDay[] | null }).days;
}

/** L'indirizzo di una mappa del mondo (per <img>). */
export function satMapUrl(name: string): string {
  return `${BASE}/sat/maps/${encodeURIComponent(name)}`;
}

export async function satUploadMap(name: string, file: Blob): Promise<string[]> {
  return ((await (await request(`/sat/maps?name=${encodeURIComponent(name)}`, { method: 'POST', body: file })).json()) as { maps: string[] }).maps;
}

/** Un campione della storia delle risorse (uno ogni 5 s, ultimi 10 minuti). */
export interface ResourceSample {
  t: number;
  cpu_pct: number;
  decode_ms: number;
  period_ms: number;
}

/** Risorse di Aurora per la spia di salute (`GET /api/v1/health/resources`). */
export interface HealthResources {
  cpu_pct: number;
  mem_mb: number | null;
  cores: number;
  decode_threads: number | null;
  last_decode_ms: number | null;
  period_ms: number | null;
  last_decode_at: number | null;
  history: ResourceSample[];
}

/** I file di Aurora tolti dall'antivirus, secondo il controllo all'avvio (solo il PC li mostra). */
export async function getFilesCheck(): Promise<FilesCheck> {
  return FilesCheckSchema.parse(await (await request('/health/files')).json());
}

export async function getHealthResources(): Promise<HealthResources> {
  return (await (await request('/health/resources')).json()) as HealthResources;
}

// --- WEFAX (crate mode-wefax) ---

export interface WefaxSettings {
  ioc: number;
  lpm_576: number;
  lpm_288: number;
  filter: string;
  manual: boolean;
  auto_lpm: boolean;
  auto_center: boolean;
  /** IOC riconosciuto dal tono d'inizio (300 Hz: 576, 675 Hz: 288). Assente con un motore vecchio (si intende acceso). */
  auto_ioc?: boolean;
  /** Inclinazione corretta da sola dal contenuto delle prime 400 righe. Assente con un motore vecchio (si intende accesa). */
  auto_slant?: boolean;
  /** Errore di orologio della scheda audio ricordato tra una cartina e l'altra (ppm): lo scrive il ricevitore, si azzera con `wefaxRx('reset_learned')`. */
  learned_ppm?: number;
  auto_save: boolean;
  auto_receive: boolean;
  center_hz: number;
  shift_hz: number;
  slant_ppm: number;
  max_rows: number;
  correlation: number;
  folder: string;
  /** AFC: la sottoportante di ricezione segue il segnale. */
  afc: boolean;
  /** Limite globale dell'AFC in Hz dall'ultima sottoportante scelta (20..400, 150 di base). Assente con un motore vecchio. */
  afc_range_hz?: number;
  /** «AFC corregge la radio»: lo scarto dell'AFC si porta sulla frequenza della radio tra una cartina e l'altra (spento di base). */
  afc_radio?: boolean;
  /** Squelch: l'immagine parte col segnale sopra `squelch_level` e si chiude dopo 3 s sotto. */
  squelch: boolean;
  /** Soglia dello squelch (0..100; 100 = 20 dB sopra il rumore). */
  squelch_level: number;
  /** Registra l'audio di ogni cartina in un WAV (cartella `audio`). Assente con un motore vecchio. */
  record_audio?: boolean;
  /** Giorni per cui si tengono le registrazioni (0: per sempre). */
  audio_keep_days?: number;
}

export interface WefaxRxStatus {
  listening: boolean;
  receiving: boolean;
  /** `apt`, `phasing` o `image`. */
  state: string;
  ioc: number;
  lpm: number;
  width: number;
  rows: number;
  sync: number;
  level_db: number;
  /** Livello del segnale per lo squelch (0..100). */
  signal?: number;
  /** Correzione dell'AFC (Hz sopra `center_hz`). */
  afc_hz?: number;
  /** Blocchi audio persi perche' il ricevitore non teneva il passo (dall'accensione dell'ascolto). Assente con un motore vecchio. */
  dropped_blocks?: number;
  /** Una registrazione (file WAV) e' in decodifica: l'ascolto dal vivo e' sospeso. Assente con un motore vecchio. */
  decoding_file?: boolean;
  /** Avanzamento della decodifica del file (0..100). */
  file_percent?: number;
  /** L'audio della cartina in arrivo si sta registrando. */
  recording?: boolean;
  last_image: string | null;
  source?: string | null;
}

export interface WefaxIocInfo {
  ioc: number;
  width: number;
  apt_start_hz: number;
  default_lpm: number;
}

export interface WefaxSnapshot {
  rx: WefaxRxStatus;
  settings: WefaxSettings;
  folder: string;
  /** Cartella delle registrazioni WAV. Assente con un motore vecchio. */
  audio_folder?: string;
  /** L'interfaccia e' sul PC dove gira Aurora (le cartelle si aprono solo da li'). */
  local?: boolean;
  iocs: WefaxIocInfo[];
  lpm_values: number[];
  filters: string[];
}

export interface WefaxImageEntry {
  id: string;
  file: string;
  ioc: number;
  lpm: number;
  width: number;
  height: number;
  time_ms: number;
  correlation?: number;
  reason?: string;
  source?: string;
  complete: boolean;
  /** La registrazione WAV della cartina c'e' (`getWefaxImageAudio`). */
  has_audio?: boolean;
  /** Nome del file WAV. */
  audio?: string;
}

/** Apre in Esplora file la cartella delle cartine o delle registrazioni (solo sul PC dove gira Aurora: altrimenti 403 `local_only`). */
export async function openWefaxFolder(which: 'images' | 'audio'): Promise<void> {
  await request(`/wefax/folder/open?which=${which}`, { method: 'POST' });
}

/** La registrazione WAV di una cartina (404 se non c'e'). */
export async function getWefaxImageAudio(id: string): Promise<Blob> {
  return (await request(`/wefax/images/${encodeURIComponent(id)}/audio`)).blob();
}

export async function getWefax(): Promise<WefaxSnapshot> {
  return (await (await request('/wefax')).json()) as WefaxSnapshot;
}

export async function putWefax(settings: WefaxSettings): Promise<WefaxSnapshot> {
  return (await (await request('/wefax', { ...jsonInit(settings), method: 'PUT' })).json()) as WefaxSnapshot;
}

// i comandi dell'ascolto WEFAX arrivano al core nell'ordine in cui sono partiti
const wefaxRxQueue = inOrder();

export async function wefaxRx(action: 'start' | 'stop' | 'force' | 'finish' | 'cancel' | 'reset_learned'): Promise<void> {
  await wefaxRxQueue(() => request(`/wefax/rx/${action}`, { method: 'POST' }));
}

/** Battito (`hold`) e uscita (`release`) della pagina `id`, come per l'SSTV. */
export async function wefaxRxPage(action: 'hold' | 'release', id: string): Promise<void> {
  await wefaxRxQueue(() => request(`/wefax/rx/${action}?id=${encodeURIComponent(id)}`, { method: 'POST', keepalive: true }));
}

/** Due punti cliccati sull'immagine (colonna `x`, riga `y`, pixel dell'immagine) ai capi di una linea che dovrebbe essere verticale. */
export interface WefaxSlantPoints {
  x1: number;
  y1: number;
  x2: number;
  y2: number;
}

export interface WefaxSlantResult {
  /** La correzione applicata (ppm, positivo: righe piu' lunghe). */
  ppm: number;
  /** Correzione a mano totale dopo la somma (solo senza `id`). */
  slant_ppm?: number;
  /** La cartina salvata raddrizzata (solo con `id`). */
  image?: WefaxImageEntry;
}

/**
 * Corregge l'inclinazione con `ppm` o con due punti. Senza `id` vale subito sulla cartina in corso (righe nuove e gia' scritte) e sulle
 * prossime; con `id` raddrizza quella cartina salvata, come nuova copia o (`replace`) al posto dell'originale.
 */
export async function postWefaxSlant(body: { ppm?: number; points?: WefaxSlantPoints; id?: string; replace?: boolean }): Promise<WefaxSlantResult> {
  return (await (await request('/wefax/slant', jsonInit(body))).json()) as WefaxSlantResult;
}

/** «Imposta inizio riga»: la colonna `x` (pixel dell'immagine) diventa l'inizio delle righe. Senza `id` vale per l'immagine in corso e le prossime righe;
 *  con `id` sposta quella cartina salvata (nuova versione, o al posto dell'originale con `replace`). */
export async function postWefaxLineStart(body: { x: number; id?: string; replace?: boolean }): Promise<{ ok?: boolean; image?: WefaxImageEntry }> {
  return (await (await request('/wefax/line-start', jsonInit(body))).json()) as { ok?: boolean; image?: WefaxImageEntry };
}

/** Dimensione massima di un file da decodificare (come nel core). */
export const WEFAX_FILE_MAX_BYTES = 200 * 1024 * 1024;

/** Manda un file WAV da decodificare (il corpo e' il file). Torna subito: l'avanzamento sta nello stato (`rx.decoding_file`, `rx.file_percent`). */
export async function postWefaxFile(file: Blob): Promise<void> {
  await request('/wefax/file', { method: 'POST', headers: { 'content-type': 'audio/wav' }, body: file });
}

/** Ferma la decodifica del file in corso. */
export async function stopWefaxFile(): Promise<void> {
  await request('/wefax/file/stop', { method: 'POST' });
}

export async function getWefaxCurrentBlob(): Promise<Blob> {
  return (await request('/wefax/rx/current')).blob();
}

export async function getWefaxImages(): Promise<WefaxImageEntry[]> {
  return ((await (await request('/wefax/images')).json()) as { images: WefaxImageEntry[] }).images;
}

export async function deleteWefaxImage(id: string): Promise<void> {
  await request(`/wefax/images/${encodeURIComponent(id)}`, { method: 'DELETE' });
}

/** Ruota di 90 gradi una cartina salvata (`left` antiorario, `right` orario) e la riscrive al posto dell'originale: torna la voce aggiornata. */
export async function postWefaxRotate(id: string, dir: 'left' | 'right'): Promise<WefaxImageEntry> {
  const r = (await (await request(`/wefax/images/${encodeURIComponent(id)}/rotate`, jsonInit({ dir }))).json()) as { image: WefaxImageEntry };
  return r.image;
}

export function wefaxImageUrl(id: string): string {
  return `${BASE}/wefax/images/${encodeURIComponent(id)}`;
}

/** L'audio WAV registrato durante la ricezione della cartina (solo se `has_audio`). */
export function wefaxAudioUrl(id: string): string {
  return `${BASE}/wefax/images/${encodeURIComponent(id)}/audio`;
}

/** Lo stato dello scarico delle conferme da LoTW (pagina «LoTW» delle Impostazioni). Tempi in secondi Unix (0 = mai). */
export interface LotwDownloadStatus {
  lastAttempt: number;
  lastOk: number;
  /** `ok`, `login`, `network`, `error` o vuoto (mai). */
  result: string;
  message: string;
  received: number;
  newConfirmed: number;
  unmatched: number;
  running: boolean;
  configured: boolean;
  auto: boolean;
  manualWaitSecs: number;
  /** Intervallo fisso dello scarico automatico, in minuti (30). */
  intervalMin?: number;
  /** Prossimo scarico automatico (secondi Unix), solo con lo scarico automatico acceso. */
  nextAuto?: number | null;
}

export async function getLotwDownload(): Promise<LotwDownloadStatus> {
  return (await (await request('/lotw-download')).json()) as LotwDownloadStatus;
}

/** «Scarica ora»: un errore (troppo presto, accesso rifiutato) arriva come `ApiError` con il testo in `detail`. */
export async function postLotwDownloadRun(): Promise<string> {
  const v = (await (await request('/lotw-download/run', { method: 'POST' })).json()) as { message?: string };
  return v.message ?? '';
}

/** «Prova accesso»: solo l'accesso, nessun QSO. */
export async function postLotwDownloadTest(): Promise<string> {
  const v = (await (await request('/lotw-download/test', { method: 'POST' })).json()) as { message?: string };
  return v.message ?? '';
}
