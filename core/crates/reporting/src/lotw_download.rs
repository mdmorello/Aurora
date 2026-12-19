//! Scarico delle conferme da LoTW (Logbook of The World) con l'interfaccia ufficiale ARRL «Query QSOs/QSLs»
//! (`https://lotw.arrl.org/lotwuser/lotwreport.adi`, https://lotw.arrl.org/lotw-help/developer-query-qsos-qsls/).
//!
//! - Richiesta: GET con `login`, `password`, `qso_query=1`, `qso_qsl=yes` (solo le conferme), `qso_qslsince=AAAA-MM-GG[ HH:MM:SS]` (solo
//!   quelle arrivate da allora), `qso_withown=yes`. L'interfaccia accetta solo GET: utente e password stanno nella query string come
//!   vuole ARRL e l'indirizzo non si scrive **mai** nel registro ne' nei messaggi (gli errori di rete diventano un testo senza indirizzo).
//! - Risposta: un file ADIF con intestazione (`APP_LoTW_LASTQSL` = la conferma piu' recente del file, da usare come prossimo
//!   `qso_qslsince`; `APP_LoTW_NUMREC`) e record con `CALL`, `BAND`, `MODE`/`SUBMODE`, `QSO_DATE`, `TIME_ON`, `QSL_RCVD`, `QSLRDATE`;
//!   finisce con `<APP_LoTW_EOF>`. Senza `qso_query` il file ha solo l'intestazione: e' la «Prova accesso».
//! - Errori: una query non riuscita (password sbagliata compresa) torna una **pagina HTML** senza `<eoh>`.
//!
//! Il cursore (`qso_qslsince`) si tiene in un file nostro e avanza solo dopo uno scarico completo e abbinato: non si usa il valore che
//! il server ricorda, perche' altri programmi sullo stesso account lo spostano. Per non caricare il server di LoTW: scarico automatico
//! spento di fabbrica e, acceso, [`SYNC_INTERVAL_MIN`] minuti dopo l'avvio e poi ogni [`SYNC_INTERVAL_MIN`] minuti (valore fisso), a mano al massimo uno ogni [`MANUAL_GAP_SECS`] secondi, dopo un errore
//! pause sempre piu' lunghe; dentro uno scarico al piu' due nuovi tentativi, con pausa crescente.

use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::Duration,
};

use aurora_core::adif::{parse_qsos, AdifQso};
use serde::{Deserialize, Serialize};

use crate::upload::agent;

pub const URL: &str = "https://lotw.arrl.org/lotwuser/lotwreport.adi";
/// Il nome della password di LoTW nella protezione dei segreti.
pub const SECRET: &str = "lotw";
/// Intervallo fisso dello scarico automatico, in minuti: il primo scarico parte questo tempo dopo l'avvio, poi uno ogni intervallo
/// dall'ultimo tentativo. Non si regola.
pub const SYNC_INTERVAL_MIN: u64 = 30;
/// Pausa minima fra due scarichi chiesti a mano (e fra uno automatico e uno a mano).
pub const MANUAL_GAP_SECS: u64 = 5 * 60;
/// Pausa minima fra due «Prova accesso».
pub const TEST_GAP_SECS: u64 = 60;
/// Il primo scarico chiede tutte le conferme (data piu' vecchia di qualunque QSO su LoTW).
pub const FIRST_SINCE: &str = "1945-01-01";
/// Attesa massima di una risposta: il primo scarico di un log grande puo' essere lungo.
pub const TIMEOUT: Duration = Duration::from_secs(180);
/// Dimensione massima della risposta.
pub const MAX_BYTES: u64 = 128 * 1024 * 1024;
/// Nome del file dello stato (senza password) nella cartella dei dati.
pub const STATE_FILE: &str = "lotw_download.json";

/// Perche' uno scarico non e' riuscito.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchError {
    /// LoTW ha risposto con una pagina d'errore (di solito utente o password sbagliati).
    Login(String),
    /// Rete, tempo scaduto, risposta HTTP non 200: si puo' riprovare.
    Network(String),
    /// File ADIF incompleto o illeggibile.
    Service(String),
}

impl FetchError {
    pub fn message(&self) -> String {
        match self {
            FetchError::Login(m) => format!("accesso rifiutato da LoTW ({m})"),
            FetchError::Network(m) => format!("LoTW non raggiungibile ({m})"),
            FetchError::Service(m) => m.clone(),
        }
    }
}

/// Il file scaricato, letto.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// I QSO del file (solo quelli con `QSL_RCVD=Y` contano come conferme).
    pub qsos: Vec<AdifQso>,
    /// `APP_LoTW_LASTQSL` dell'intestazione: il prossimo `qso_qslsince`.
    pub last_qsl: Option<String>,
}

/// Il valore di un campo dell'intestazione ADIF (nome senza distinzione di maiuscole).
fn header_field(header: &str, name: &str) -> Option<String> {
    let lower = header.to_ascii_lowercase();
    let at = lower.find(&format!("<{}:", name.to_ascii_lowercase()))?;
    let rest = &header[at + name.len() + 2..];
    let close = rest.find('>')?;
    let len: usize = rest[..close].split(':').next()?.trim().parse().ok()?;
    let value = rest.get(close + 1..close + 1 + len)?;
    Some(value.trim().to_string())
}

/// Un testo da mostrare tolto da una pagina HTML d'errore (il primo testo utile, corto e senza tag).
fn html_message(text: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in text.chars() {
        match c {
            '<' => {
                in_tag = true;
                out.push(' ');
            }
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    let words: Vec<&str> = out.split_whitespace().collect();
    let joined = words.join(" ");
    let lower = joined.to_ascii_lowercase();
    if lower.contains("password") || lower.contains("username") || lower.contains("login") {
        return "utente o password sbagliati".to_string();
    }
    if joined.is_empty() { "pagina d'errore senza testo".to_string() } else { joined.chars().take(120).collect() }
}

/// Lo «Status Report» che LoTW restituisce per la prova d'accesso (solo `login`/`password`,
/// senza `qso_query`): niente `<eoh>`, ma il rapporto generato per l'utente con `<APP_LoTW_EOF>`.
/// Una credenziale sbagliata torna invece una pagina HTML d'errore, senza quei marcatori.
fn is_access_status_report(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("status report")
        && lower.contains("generated at")
        && lower.contains("<programid:4>lotw")
        && lower.contains("<app_lotw_eof>")
}

/// Legge la risposta di LoTW: ADIF con `<eoh>` (e con `qso_query` anche `<APP_LoTW_EOF>`), altrimenti la pagina d'errore.
/// Per la prova d'accesso basta lo «Status Report» con `<APP_LoTW_EOF>`: LoTW non mette `<eoh>` senza `qso_query`.
pub fn parse_report(text: &str, with_records: bool) -> Result<Report, FetchError> {
    let lower = text.to_ascii_lowercase();
    let Some(eoh) = lower.find("<eoh>") else {
        if !with_records && is_access_status_report(text) {
            return Ok(Report { qsos: Vec::new(), last_qsl: None });
        }
        return Err(FetchError::Login(html_message(text)));
    };
    if with_records && !lower.contains("<app_lotw_eof>") {
        return Err(FetchError::Service("file di LoTW incompleto (manca la fine): nuovo tentativo al prossimo scarico".into()));
    }
    let header = &text[..eoh];
    let last_qsl = header_field(header, "APP_LoTW_LASTQSL").filter(|v| !v.is_empty());
    Ok(Report { qsos: if with_records { parse_qsos(&text[eoh..]) } else { Vec::new() }, last_qsl })
}

/// Una richiesta a LoTW (bloccante). `since = None` = «Prova accesso» (niente record).
pub fn fetch(url: &str, user: &str, password: &str, since: Option<&str>, timeout: Duration, user_agent: &str) -> Result<Report, FetchError> {
    let mut req = agent(timeout, user_agent).get(url).query("login", user).query("password", password);
    if let Some(since) = since {
        req = req.query("qso_query", "1").query("qso_qsl", "yes").query("qso_qslsince", since).query("qso_withown", "yes");
    }
    // l'errore di ureq puo' contenere l'indirizzo con la password: solo il tipo di problema
    let mut response = req.call().map_err(|e| FetchError::Network(crate::eqsl::describe(&e)))?;
    let code = response.status().as_u16();
    let text = response.body_mut().with_config().limit(MAX_BYTES).read_to_string().map_err(|_| FetchError::Network("risposta interrotta".into()))?;
    if code != 200 {
        return Err(FetchError::Network(format!("risposta {code}")));
    }
    parse_report(&text, since.is_some())
}

/// Lo stato dello scarico, salvato accanto alle impostazioni (mai la password).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Status {
    /// Ultimo tentativo (secondi Unix, 0 = mai).
    pub last_attempt: u64,
    /// Ultimo scarico riuscito.
    pub last_ok: u64,
    /// Esito dell'ultimo tentativo: `ok`, `login`, `network`, `error` (vuoto = mai).
    pub result: String,
    /// Messaggio dell'ultimo tentativo.
    pub message: String,
    /// Conferme ricevute e QSO confermati adesso nell'ultimo scarico riuscito.
    pub received: usize,
    pub new_confirmed: usize,
    /// Conferme senza un QSO nel log.
    pub unmatched: usize,
    /// Il prossimo `qso_qslsince` (vuoto = primo scarico).
    pub since: String,
    /// L'utente LoTW per cui vale `since` (cambiato l'utente si riparte da capo).
    pub user: String,
    /// Errori di fila (per la pausa crescente).
    pub failures: u32,
    /// Ultima «Prova accesso».
    pub last_test: u64,
    /// Uno scarico in corso adesso.
    #[serde(skip_deserializing)]
    pub running: bool,
}

/// Pausa dello scarico automatico dopo `failures` errori di fila: l'intervallo fisso raddoppia fino a otto volte (dopo un accesso
/// rifiutato si salta subito a otto volte, per non bloccare l'account).
pub fn auto_wait_secs(failures: u32) -> u64 {
    (SYNC_INTERVAL_MIN * 60).saturating_mul(1u64 << failures.min(3))
}

/// Il momento (secondi Unix) del prossimo scarico automatico: non prima di [`SYNC_INTERVAL_MIN`] minuti dall'avvio (`started`) e non
/// prima dell'intervallo (con la pausa crescente) dall'ultimo tentativo.
pub fn next_auto_at(started: u64, last_attempt: u64, failures: u32) -> u64 {
    let after_start = started.saturating_add(SYNC_INTERVAL_MIN * 60);
    if last_attempt == 0 { after_start } else { after_start.max(last_attempt.saturating_add(auto_wait_secs(failures))) }
}

/// Il servizio di scarico: uno per volta, con le pause.
pub struct Downloader {
    url: Mutex<String>,
    user_agent: String,
    timeout: Duration,
    /// Pause fra i tentativi dentro uno scarico (vuoto = un tentativo solo).
    retry_pauses: Mutex<Vec<Duration>>,
    path: Option<PathBuf>,
    state: Mutex<Status>,
    running: AtomicBool,
    /// Quando e' stato creato il servizio (avvio di Aurora, secondi Unix): il primo scarico automatico parte 30 minuti dopo.
    started: u64,
}

impl Downloader {
    /// `path` = file dello stato (`None` in memoria, per le prove).
    pub fn new(url: &str, user_agent: &str, timeout: Duration, path: Option<PathBuf>) -> Downloader {
        let state = path.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str::<Status>(&t).ok()).unwrap_or_default();
        Downloader {
            url: Mutex::new(url.to_string()),
            user_agent: user_agent.to_string(),
            timeout,
            retry_pauses: Mutex::new(vec![Duration::from_secs(20), Duration::from_secs(60)]),
            path,
            state: Mutex::new(state),
            running: AtomicBool::new(false),
            started: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()),
        }
    }

    /// L'avvio del servizio (secondi Unix).
    pub fn started(&self) -> u64 {
        self.started
    }

    /// Cambia l'indirizzo (prove con un server finto).
    pub fn set_url(&self, url: &str) {
        if let Ok(mut u) = self.url.lock() {
            *u = url.to_string();
        }
    }

    /// Cambia le pause fra i tentativi (prove).
    pub fn set_retry_pauses(&self, pauses: Vec<Duration>) {
        if let Ok(mut p) = self.retry_pauses.lock() {
            *p = pauses;
        }
    }

    pub fn status(&self) -> Status {
        let mut s = self.state.lock().map(|s| s.clone()).unwrap_or_default();
        s.running = self.running.load(Ordering::SeqCst);
        s
    }

    fn save(&self, s: &Status) {
        if let Some(path) = &self.path {
            if let Ok(text) = serde_json::to_string_pretty(s) {
                if let Err(e) = std::fs::write(path, text) {
                    tracing::warn!("stato dello scarico da LoTW non salvato: {e}");
                }
            }
        }
    }

    /// Dimentica il cursore (utente cambiato: il prossimo scarico riparte da capo).
    pub fn reset_since(&self) {
        if let Ok(mut s) = self.state.lock() {
            s.since.clear();
            s.failures = 0;
            let copy = s.clone();
            drop(s);
            self.save(&copy);
        }
    }

    /// Quanti secondi mancano prima che si possa scaricare a mano (0 = si puo').
    pub fn manual_wait_secs(&self, now: u64) -> u64 {
        let last = self.status().last_attempt;
        (last + MANUAL_GAP_SECS).saturating_sub(now).min(MANUAL_GAP_SECS)
    }

    /// Il prossimo scarico automatico (secondi Unix) per un motore avviato a `started`.
    pub fn next_auto_at(&self, started: u64) -> u64 {
        let s = self.status();
        next_auto_at(started, s.last_attempt, s.failures)
    }

    /// E' ora dello scarico automatico (motore avviato a `started`).
    pub fn auto_due(&self, now: u64, started: u64) -> bool {
        now >= self.next_auto_at(started)
    }

    /// «Prova accesso»: solo l'intestazione, nessun QSO. Al piu' una ogni [`TEST_GAP_SECS`].
    pub fn test(&self, user: &str, password: &str, now: u64) -> Result<String, String> {
        {
            let mut s = self.state.lock().map_err(|_| "stato non disponibile".to_string())?;
            let wait = (s.last_test + TEST_GAP_SECS).saturating_sub(now).min(TEST_GAP_SECS);
            if wait > 0 {
                return Err(format!("troppo presto: riprova fra {wait} secondi"));
            }
            s.last_test = now;
        }
        let url = self.url.lock().map(|u| u.clone()).unwrap_or_default();
        match fetch(&url, user, password, None, self.timeout.min(Duration::from_secs(30)), &self.user_agent) {
            Ok(_) => Ok("accesso a LoTW riuscito".to_string()),
            Err(e) => Err(e.message()),
        }
    }

    /// Uno scarico (bloccante): chiede le conferme dall'ultimo scarico riuscito, le abbina ai QSO del log con `apply` (che ritorna
    /// conferme ricevute, QSO confermati adesso e conferme senza QSO) e salva l'esito. `manual` = chiesto col pulsante (pausa minima).
    pub fn run(&self, user: &str, password: &str, now: u64, manual: bool, apply: &dyn Fn(&[AdifQso]) -> Result<(usize, usize, usize), String>) -> Result<Status, String> {
        if manual {
            let wait = self.manual_wait_secs(now);
            if wait > 0 {
                return Err(format!("troppo presto: l'ultimo scarico e' di poco fa, riprova fra {} minuti", wait.div_ceil(60)));
            }
        }
        if self.running.swap(true, Ordering::SeqCst) {
            return Err("uno scarico e' gia' in corso".to_string());
        }
        let result = self.run_once(user, password, now, apply);
        self.running.store(false, Ordering::SeqCst);
        result
    }

    fn run_once(&self, user: &str, password: &str, now: u64, apply: &dyn Fn(&[AdifQso]) -> Result<(usize, usize, usize), String>) -> Result<Status, String> {
        let since = {
            let mut s = self.state.lock().map_err(|_| "stato non disponibile".to_string())?;
            s.last_attempt = now;
            if s.since.is_empty() || !s.user.eq_ignore_ascii_case(user) { FIRST_SINCE.to_string() } else { s.since.clone() }
        };
        let url = self.url.lock().map(|u| u.clone()).unwrap_or_default();
        let pauses = self.retry_pauses.lock().map(|p| p.clone()).unwrap_or_default();
        let mut outcome = fetch(&url, user, password, Some(&since), self.timeout, &self.user_agent);
        for pause in &pauses {
            match &outcome {
                Err(FetchError::Network(_)) | Err(FetchError::Service(_)) => {
                    std::thread::sleep(*pause);
                    outcome = fetch(&url, user, password, Some(&since), self.timeout, &self.user_agent);
                }
                _ => break,
            }
        }
        let applied = outcome.and_then(|report| apply(&report.qsos).map(|counts| (report, counts)).map_err(FetchError::Service));
        let mut s = self.state.lock().map(|s| s.clone()).unwrap_or_default();
        s.last_attempt = now;
        let result = match applied {
            Ok((report, (received, new_confirmed, unmatched))) => {
                s.last_ok = now;
                s.result = "ok".into();
                s.message = format!("{received} conferme ricevute, {new_confirmed} QSO confermati adesso");
                s.received = received;
                s.new_confirmed = new_confirmed;
                s.unmatched = unmatched;
                s.failures = 0;
                if !s.user.eq_ignore_ascii_case(user) {
                    s.user = user.to_string();
                    s.since.clear();
                }
                if let Some(next) = report.last_qsl {
                    s.since = next;
                }
                tracing::info!("LoTW: {}", s.message);
                Ok(s.clone())
            }
            Err(e) => {
                s.result = match e {
                    FetchError::Login(_) => "login",
                    FetchError::Network(_) => "network",
                    FetchError::Service(_) => "error",
                }
                .into();
                s.message = e.message();
                s.failures = s.failures.saturating_add(if matches!(e, FetchError::Login(_)) { 3 } else { 1 });
                tracing::warn!("LoTW: scarico delle conferme non riuscito: {}", s.message);
                Err(s.message.clone())
            }
        };
        if let Ok(mut state) = self.state.lock() {
            let last_test = state.last_test;
            *state = Status { last_test, ..s.clone() };
        }
        self.save(&s);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_gives_the_next_since_and_the_html_page_is_an_error() {
        let ok = "ARRL Logbook of the World Status Report\n<PROGRAMID:4>LoTW\n<APP_LoTW_LASTQSL:19>2026-12-01 10:11:12\n<APP_LoTW_NUMREC:1>1\n<eoh>\n<CALL:6>IU3ABC<BAND:3>20M<MODE:3>FT8<QSO_DATE:8>20261120<TIME_ON:6>100000<QSL_RCVD:1>Y<eor>\n<APP_LoTW_EOF>\n";
        let r = parse_report(ok, true).unwrap();
        assert_eq!(r.last_qsl.as_deref(), Some("2026-12-01 10:11:12"));
        assert_eq!(r.qsos.len(), 1);
        assert_eq!(r.qsos[0].confirmed, Some(true));
        let html = "<html><body><h1>LoTW</h1><p>Username/password incorrect</p></body></html>";
        assert_eq!(parse_report(html, true), Err(FetchError::Login("utente o password sbagliati".into())));
        // senza la fine del file: incompleto, il cursore non avanza
        assert!(matches!(parse_report(&ok.replace("<APP_LoTW_EOF>", ""), true), Err(FetchError::Service(_))));
        // la prova senza record: basta l'intestazione
        assert!(parse_report("<PROGRAMID:4>LoTW<eoh>", false).is_ok());
        // senza `qso_query` LoTW risponde con lo Status Report senza `<eoh>`: per la prova va bene cosi',
        // per lo scarico vero resta un errore di login
        let status = "ARRL Logbook of the World Status Report\r\nGenerated at 2026-12-13 20:39:36\r\nfor PU2XYV\r\nQuery:\r\n    QSL ONLY: YES\r\nQSL RX SINCE: 2026-12-05 01:55:06 (system supplied default)\r\n\r\n<PROGRAMID:4>LoTW\r\n<APP_LoTW_EOF>\r\n";
        assert!(parse_report(status, false).is_ok());
        assert!(matches!(parse_report(status, true), Err(FetchError::Login(_))));
    }

    #[test]
    fn the_automatic_pause_is_thirty_minutes_and_grows_after_errors() {
        assert_eq!(auto_wait_secs(0), 30 * 60);
        assert_eq!(auto_wait_secs(1), 60 * 60);
        assert_eq!(auto_wait_secs(9), 4 * 3600);
    }

    #[test]
    fn the_first_automatic_download_is_thirty_minutes_after_start_then_every_thirty() {
        let start = 100_000;
        // mai scaricato: a avvio + 30 minuti, non subito
        assert_eq!(next_auto_at(start, 0, 0), start + 1800);
        // ultimo tentativo molto prima dell'avvio: sempre avvio + 30 minuti
        assert_eq!(next_auto_at(start, 1_000, 0), start + 1800);
        // ultimo tentativo poco prima dell'avvio: avvio + 30 minuti comunque
        assert_eq!(next_auto_at(start, start - 60, 0), start + 1800);
        // dopo uno scarico (riuscito o tentato) a avvio + 30: il prossimo 30 minuti dopo
        assert_eq!(next_auto_at(start, start + 1800, 0), start + 3600);
        // dopo un errore la pausa raddoppia
        assert_eq!(next_auto_at(start, start + 1800, 1), start + 1800 + 3600);
        let d = Downloader::new(URL, "prova", TIMEOUT, None);
        assert!(!d.auto_due(start, start));
        assert!(!d.auto_due(start + 1799, start));
        assert!(d.auto_due(start + 1800, start));
    }
}
