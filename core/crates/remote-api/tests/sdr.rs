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
