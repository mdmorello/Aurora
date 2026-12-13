mod common;

use std::sync::{Arc, Mutex};

use axum::http::{Method, StatusCode};
use common::*;
use remote_api::{
    AppState,
    sdr_api::{SdrAgc, SdrApplied, SdrCheck, SdrControl, SdrSettings, SdrStatus, SdrTestReport},
};

/// Un gestore finto: tiene le impostazioni in memoria e conta prove e scritture.
#[derive(Default)]
struct FakeSdr {
    settings: Mutex<SdrSettings>,
    writes: Mutex<Vec<SdrSettings>>,
    tests: Mutex<usize>,
    scans: Mutex<usize>,
    running: Mutex<Vec<bool>>,
}

impl SdrControl for FakeSdr {
    fn status(&self) -> SdrStatus {
        SdrStatus::default()
    }
    fn settings(&self) -> SdrSettings {
        self.settings.lock().unwrap().clone()
    }
    fn set_settings(&self, settings: SdrSettings) -> Result<SdrApplied, String> {
        let reopened = settings.offset_hz != self.settings.lock().unwrap().offset_hz;
        self.writes.lock().unwrap().push(settings.clone());
        *self.settings.lock().unwrap() = settings;
        Ok(SdrApplied { live: !reopened, reopened })
    }
    fn test(&self) -> SdrTestReport {
        *self.tests.lock().unwrap() += 1;
        SdrTestReport {
            found: SdrCheck::Ok,
            opened: SdrCheck::Ok,
            samples: SdrCheck::Ok,
            level: SdrCheck::Ok,
            level_hint: Some("good".into()),
            level_dbfs: Some(-25.0),
            clipped: Some(0.0),
            device: Some("RTL-SDR Blog V4 (R828D)".into()),
            branch: None,
            rate: Some(2_400_000),
            live: false,
            message: None,
        }
    }
    fn scan(&self) {
        *self.scans.lock().unwrap() += 1;
    }
    fn set_running(&self, run: bool) {
        self.running.lock().unwrap().push(run);
    }
    fn diagnostics(&self) -> serde_json::Value {
        serde_json::json!({ "driver": "finto" })
    }
}

fn with_sdr() -> (AppState, Arc<FakeSdr>) {
    let fake = Arc::new(FakeSdr::default());
    (state().with_sdr(fake.clone()), fake)
}

fn put(cookie: &str, body: &str) -> Req {
    req(Method::PUT, "/api/v1/sdr/settings").via_loopback().cookie(cookie).json(body)
}

#[tokio::test]
async fn without_the_receiver_the_routes_answer_not_found() {
    let s = state();
    let cookie = cookie_for(&s);
    for r in [req(Method::GET, "/api/v1/sdr/settings").cookie(&cookie), put(&cookie, "{}"), req(Method::POST, "/api/v1/sdr/test").via_loopback().cookie(&cookie)] {
        let resp = call(&router(&s), r).await;
        status_is(&resp, StatusCode::NOT_FOUND);
        assert_eq!(body_json(resp).await["error"], "sdr_unavailable");
    }
    status_is(&call(&router(&s), req(Method::GET, "/api/v1/sdr/settings")).await, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn reads_the_settings_with_the_defaults() {
    let (s, _) = with_sdr();
    let cookie = cookie_for(&s);
    let resp = call(&router(&s), req(Method::GET, "/api/v1/sdr/settings").cookie(&cookie)).await;
    status_is(&resp, StatusCode::OK);
    let doc = body_json(resp).await;
    assert_eq!(doc["settings"]["gain_db"], serde_json::Value::Null);
    assert_eq!(doc["settings"]["offset_hz"], 50_000);
    assert_eq!(doc["defaults"]["groups"]["voice"]["agc"], "slow");
    assert_eq!(doc["defaults"]["groups"]["digital"]["high_hz"], 4_000);
    // spento di fabbrica, con i valori di base sicuri delle voci nuove
    assert_eq!(doc["defaults"]["enabled"], false);
    assert_eq!(doc["defaults"]["autostart"], true);
    assert_eq!(doc["defaults"]["sample_rate"], 2_400_000);
    assert_eq!(doc["defaults"]["direct_sampling"], "auto");
    assert_eq!(doc["defaults"]["cw"]["enabled"], false);
    assert_eq!(doc["defaults"]["squelch"]["enabled"], false);
    assert_eq!(doc["defaults"]["fm"]["wide"], false);
    assert_eq!(doc["defaults"]["monitor"]["enabled"], false);
}

#[tokio::test]
async fn refresh_run_and_report_routes() {
    let (s, fake) = with_sdr();
    let cookie = cookie_for(&s);
    let resp = call(&router(&s), req(Method::POST, "/api/v1/sdr/scan").cookie(&cookie)).await;
    status_is(&resp, StatusCode::OK);
    assert_eq!(*fake.scans.lock().unwrap(), 1);
    let resp = call(&router(&s), req(Method::POST, "/api/v1/sdr/rx").via_loopback().cookie(&cookie).json(r#"{"run": false}"#)).await;
    status_is(&resp, StatusCode::OK);
    assert_eq!(*fake.running.lock().unwrap(), vec![false]);
    let mut remote = req(Method::POST, "/api/v1/sdr/rx").via_loopback().cookie(&cookie).json(r#"{"run": true}"#);
    remote.peer = axum::extract::ConnectInfo("8.8.8.8:50000".parse().unwrap());
    status_is(&call(&router(&s), remote).await, StatusCode::FORBIDDEN);
    // senza il servizio dei rapporti il rapporto SDR non parte
    let resp = call(&router(&s), req(Method::POST, "/api/v1/sdr/report").via_loopback().cookie(&cookie)).await;
    status_is(&resp, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn writes_valid_settings_and_says_what_was_applied() {
    let (s, fake) = with_sdr();
    let cookie = cookie_for(&s);
    let resp = call(&router(&s), put(&cookie, r#"{"gain_db": 32.8, "ppm": -3, "bias_tee": true, "serial": " 00000002 ", "groups": {"voice": {"agc": "fast", "low_hz": 150, "high_hz": 3000}}}"#)).await;
    status_is(&resp, StatusCode::OK);
    let doc = body_json(resp).await;
    assert_eq!(doc["applied"]["live"], true);
    assert_eq!(doc["settings"]["serial"], "00000002", "numero di serie ripulito");
    let saved = fake.settings();
    assert_eq!(saved.gain_db, Some(32.8));
    assert_eq!(saved.groups.voice.agc, SdrAgc::Fast);
    assert_eq!(saved.groups.digital, SdrSettings::default().groups.digital, "i gruppi mancanti prendono i valori di base");
    let resp = call(&router(&s), put(&cookie, r#"{"offset_hz": -100000}"#)).await;
    assert_eq!(body_json(resp).await["applied"]["reopened"], true);
}

#[tokio::test]
async fn refuses_bad_values_and_remote_peers_without_touching_the_receiver() {
    let (s, fake) = with_sdr();
    let cookie = cookie_for(&s);
    for (body, field) in [
        (r#"{"gain_db": 49.7}"#, "gain_db"),
        (r#"{"gain_db": -0.5}"#, "gain_db"),
        (r#"{"ppm": 201}"#, "ppm"),
        (r#"{"offset_hz": 1500000}"#, "offset_hz"),
        (r#"{"digital_gain_db": 41}"#, "digital_gain_db"),
        (r#"{"serial": "a\nb"}"#, "serial"),
        (r#"{"groups": {"digital": {"agc": "off", "low_hz": 3000, "high_hz": 3100}}}"#, "groups.digital"),
        (r#"{"sample_rate": 2048000}"#, "sample_rate"),
        (r#"{"sample_rate": 960000, "offset_hz": 470000}"#, "offset_hz"),
        (r#"{"fm": {"wide": true}, "sample_rate": 1920000, "offset_hz": 900000}"#, "offset_hz"),
        (r#"{"fm": {"deemphasis_us": 60}}"#, "fm"),
        (r#"{"cw": {"pitch_hz": 200}}"#, "cw"),
        (r#"{"cw": {"pitch_hz": 400, "width_hz": 1000}}"#, "cw"),
        (r#"{"squelch": {"level_db": 5}}"#, "squelch"),
        (r#"{"agc_times": {"fast": {"attack_ms": 600, "release_ms": 900}}}"#, "agc_times"),
        (r#"{"monitor": {"level": 1.5}}"#, "monitor"),
        (r#"{"names": {"0001": "a\u0007b"}}"#, "names"),
    ] {
        let resp = call(&router(&s), put(&cookie, body)).await;
        status_is(&resp, StatusCode::BAD_REQUEST);
        let doc = body_json(resp).await;
        assert_eq!(doc["error"], "bad_sdr_setting", "{body}");
        assert_eq!(doc["message"], field, "{body}");
    }
    // tipi sbagliati: l'estrattore li rifiuta prima
    let resp = call(&router(&s), put(&cookie, r#"{"groups": {"voice": {"agc": "turbo", "low_hz": 1, "high_hz": 900}}}"#)).await;
    assert!(resp.status().is_client_error());
    for mut r in [put(&cookie, r#"{"ppm": 1}"#), req(Method::POST, "/api/v1/sdr/test").via_loopback().cookie(&cookie)] {
        r.peer = axum::extract::ConnectInfo("8.8.8.8:50000".parse().unwrap());
        let resp = call(&router(&s), r).await;
        status_is(&resp, StatusCode::FORBIDDEN);
        assert_eq!(body_json(resp).await["error"], "local_only");
    }
    assert!(fake.writes.lock().unwrap().is_empty(), "i rifiuti non scrivono niente");
    assert_eq!(*fake.tests.lock().unwrap(), 0, "la prova dal telefono non parte");
}

#[tokio::test]
async fn the_test_runs_from_this_pc() {
    let (s, fake) = with_sdr();
    let cookie = cookie_for(&s);
    let resp = call(&router(&s), req(Method::POST, "/api/v1/sdr/test").via_loopback().cookie(&cookie)).await;
    status_is(&resp, StatusCode::OK);
    let doc = body_json(resp).await;
    assert_eq!((doc["found"].as_str(), doc["samples"].as_str(), doc["level_hint"].as_str()), (Some("ok"), Some("ok"), Some("good")));
    assert_eq!(*fake.tests.lock().unwrap(), 1);
}

#[tokio::test]
async fn the_second_round_routes_refuse_politely_and_only_from_this_pc() {
    let (s, _) = with_sdr();
    let cookie = cookie_for(&s);
    // il gestore finto non sa registrare ne' misurare: risposta «non disponibile», mai un errore del server
    for r in [
        req(Method::POST, "/api/v1/sdr/record").via_loopback().cookie(&cookie).json(r#"{"kind": "iq", "run": true}"#),
        req(Method::GET, "/api/v1/sdr/recordings").via_loopback().cookie(&cookie),
        req(Method::DELETE, "/api/v1/sdr/recordings/aurora-sdr-iq-1.cu8").via_loopback().cookie(&cookie),
        req(Method::POST, "/api/v1/sdr/playback").via_loopback().cookie(&cookie).json(r#"{"name": null}"#),
        req(Method::POST, "/api/v1/sdr/calibrate").via_loopback().cookie(&cookie).json(r#"{"reference_hz": 10000000}"#),
        req(Method::POST, "/api/v1/sdr/scanner").via_loopback().cookie(&cookie).json(r#"{"action": "start"}"#),
    ] {
        let resp = call(&router(&s), r).await;
        status_is(&resp, StatusCode::NOT_FOUND);
        assert_eq!(body_json(resp).await["message"], "unavailable");
    }
    // frequenza di taratura fuori dai limiti
    let resp = call(&router(&s), req(Method::POST, "/api/v1/sdr/calibrate").via_loopback().cookie(&cookie).json(r#"{"reference_hz": 5}"#)).await;
    assert!(resp.status().is_client_error());
    // dal telefono no
    for mut r in [
        req(Method::POST, "/api/v1/sdr/record").via_loopback().cookie(&cookie).json(r#"{"kind": "audio", "run": true}"#),
        req(Method::DELETE, "/api/v1/sdr/recordings/aurora-sdr-iq-1.cu8").via_loopback().cookie(&cookie),
        req(Method::POST, "/api/v1/sdr/scanner").via_loopback().cookie(&cookie).json(r#"{"action": "stop"}"#),
    ] {
        r.peer = axum::extract::ConnectInfo("8.8.8.8:50000".parse().unwrap());
        status_is(&call(&router(&s), r).await, StatusCode::FORBIDDEN);
    }
}

#[tokio::test]
async fn the_second_round_values_are_off_by_default_and_checked() {
    let (s, _) = with_sdr();
    let cookie = cookie_for(&s);
    let doc = body_json(call(&router(&s), req(Method::GET, "/api/v1/sdr/settings").cookie(&cookie)).await).await;
    let d = &doc["defaults"];
    for path in [["clean", "nb"], ["clean", "nr"], ["clean", "notch"], ["rtl_tcp", ""], ["multi", ""], ["rx_split", ""]] {
        let v = if path[1].is_empty() { &d[path[0]] } else { &d[path[0]][path[1]] };
        assert_eq!(v["enabled"], false, "{path:?}");
    }
    assert_eq!(d["memories"], serde_json::json!([]));
    for (body, field) in [
        (r#"{"rtl_tcp": {"enabled": true, "host": ""}}"#, "rtl_tcp"),
        (r#"{"multi": {"enabled": true, "assignments": []}}"#, "multi"),
        (r#"{"clean": {"notch": {"auto": true, "groups": {"digital": true}}}}"#, "clean.notch"),
        (r#"{"recording": {"folder": "relativa"}}"#, "recording"),
    ] {
        let resp = call(&router(&s), put(&cookie, body)).await;
        status_is(&resp, StatusCode::BAD_REQUEST);
        assert_eq!(body_json(resp).await["message"], field, "{body}");
    }
}
