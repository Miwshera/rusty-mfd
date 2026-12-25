//! End to end: mock game -> hub -> web server -> HTTP and WebSocket clients.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use mfd_core::config::Config;
use mfd_core::hub::Hub;
use mfd_core::mock_scenarios::scenario;
use mfd_server::{AppState, Mode};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

async fn setup() -> (mfd_core::mock::MockServer, SocketAddr, String) {
    let mock = mfd_core::mock::MockServer::builder()
        .frames(scenario("quantum").unwrap())
        .interval(Duration::from_millis(5))
        .start()
        .await;
    let hub = Hub::new(None);
    hub.connect(mock.addr().to_string(), None);
    let mut config = Config::default();
    config.server.token = "test-token-123".into();
    let state = Arc::new(AppState::new(
        hub,
        Mode::Mock("quantum".into()),
        config,
        None,
    ));
    let server = mfd_server::start(state, "127.0.0.1:0".parse().unwrap())
        .await
        .unwrap();
    (mock, server.addr, "test-token-123".into())
}

/// Sends a raw GET and returns the status code. `host` sets the Host header.
async fn get(addr: SocketAddr, path: &str, host: &str, extra: &str) -> u16 {
    let mut s = tokio::net::TcpStream::connect(addr).await.unwrap();
    let req = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\n{extra}Connection: close\r\n\r\n");
    s.write_all(req.as_bytes()).await.unwrap();
    let mut buf = Vec::new();
    s.read_to_end(&mut buf).await.unwrap();
    let text = String::from_utf8_lossy(&buf);
    text.split_whitespace().nth(1).unwrap().parse().unwrap()
}

#[tokio::test]
async fn access_rules() {
    let (_mock, addr, token) = setup().await;
    let local = format!("127.0.0.1:{}", addr.port());
    assert_eq!(
        get(addr, "/api/health", "evil.example", "").await,
        200,
        "health is public"
    );
    assert_eq!(
        get(addr, "/api/info", &local, "").await,
        200,
        "local needs no token"
    );
    assert_eq!(
        get(addr, "/api/info", "evil.example", "").await,
        401,
        "rebinding is blocked"
    );
    assert_eq!(
        get(
            addr,
            "/api/info",
            &local,
            "Origin: https://evil.example\r\n"
        )
        .await,
        401,
        "foreign origin is blocked"
    );
    assert_eq!(
        get(
            addr,
            &format!("/api/info?token={token}"),
            "evil.example",
            ""
        )
        .await,
        200
    );
    assert_eq!(
        get(
            addr,
            "/api/info",
            "evil.example",
            &format!("Authorization: Bearer {token}\r\n")
        )
        .await,
        200
    );
    assert_eq!(
        get(addr, "/", "evil.example", "").await,
        200,
        "the UI page is public"
    );
    assert_eq!(get(addr, "/api/nope", &local, "").await, 404);
}

#[tokio::test]
async fn websocket_streams_hello_and_snapshots() {
    let (_mock, addr, _) = setup().await;
    let url = format!(
        "ws://127.0.0.1:{}/ws?profile=lian-li-us88v1&rate=20&fields=speed,qt_state",
        addr.port()
    );
    let (mut ws, _) = tokio_tungstenite::connect_async(url).await.unwrap();

    let hello: serde_json::Value =
        serde_json::from_str(ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert_eq!(hello["type"], "hello");
    assert_eq!(hello["profile"]["width"], 1920);
    assert!(hello["catalog"].as_array().unwrap().len() > 100);

    let found = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            let msg = ws.next().await.unwrap().unwrap();
            let snap: serde_json::Value = serde_json::from_str(msg.to_text().unwrap()).unwrap();
            assert_eq!(snap["type"], "snapshot");
            if snap["context"]["kind"] == "pilot" {
                return snap;
            }
        }
    })
    .await
    .expect("a pilot snapshot");
    let fields = found["fields"].as_object().unwrap();
    assert!(
        fields.keys().all(|k| k == "speed" || k == "qt_state"),
        "field filter: {fields:?}"
    );
    assert!(found["data"]["quantum"].is_object());
}

#[tokio::test]
async fn websocket_from_lan_needs_token() {
    let (_mock, addr, _) = setup().await;
    let url = format!("ws://127.0.0.1:{}/ws", addr.port());
    let mut req =
        tokio_tungstenite::tungstenite::client::IntoClientRequest::into_client_request(url)
            .unwrap();
    req.headers_mut()
        .insert("Origin", "https://evil.example".parse().unwrap());
    assert!(tokio_tungstenite::connect_async(req).await.is_err());
}

/// An updater that has a new version and counts install calls.
struct FakeUpdater(std::sync::atomic::AtomicU32);

impl mfd_core::update::Updater for FakeUpdater {
    fn status(&self) -> mfd_core::update::UpdateStatus {
        use mfd_core::update::{InstallKind, UpdateState, UpdateStatus};
        let mut s = UpdateStatus::new(InstallKind::AppImage, true);
        s.latest = Some("99.0.0".into());
        s.state = UpdateState::Available;
        s
    }
    fn check(&self) {}
    fn install(&self) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
    fn set_checks(&self, _: bool) {}
}

/// Sends a raw request and returns the status code and body.
async fn request(
    addr: SocketAddr,
    method: &str,
    path: &str,
    host: &str,
    extra: &str,
) -> (u16, String) {
    let mut s = tokio::net::TcpStream::connect(addr).await.unwrap();
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {host}\r\n{extra}Content-Length: 0\r\nConnection: close\r\n\r\n"
    );
    s.write_all(req.as_bytes()).await.unwrap();
    let mut buf = Vec::new();
    s.read_to_end(&mut buf).await.unwrap();
    let text = String::from_utf8_lossy(&buf).into_owned();
    let code = text.split_whitespace().nth(1).unwrap().parse().unwrap();
    let body = text
        .split_once("\r\n\r\n")
        .map_or("", |(_, b)| b)
        .to_owned();
    (code, body)
}

#[tokio::test]
async fn updates_install_only_from_this_computer() {
    let mut config = Config::default();
    config.server.token = "test-token-123".into();
    let state = Arc::new(AppState::new(Hub::new(None), Mode::Live, config, None));
    let fake = Arc::new(FakeUpdater(std::sync::atomic::AtomicU32::new(0)));
    assert!(state.updater.set(fake.clone()).is_ok());
    let server = mfd_server::start(state, "127.0.0.1:0".parse().unwrap())
        .await
        .unwrap();
    let addr = server.addr;
    let local = format!("127.0.0.1:{}", addr.port());
    let token = "Authorization: Bearer test-token-123\r\n";

    // Another device (with the token): sees the update, may not install it.
    let (code, body) = request(addr, "GET", "/api/update", "pc.lan", token).await;
    assert_eq!(code, 200);
    assert!(body.contains(r#""can_install":false"#), "{body}");
    let (code, _) = request(addr, "POST", "/api/update/install", "pc.lan", token).await;
    assert_eq!(code, 403);
    let (code, _) = request(addr, "POST", "/api/update/install", "pc.lan", "").await;
    assert_eq!(code, 401, "no token: not even asked");
    assert_eq!(fake.0.load(std::sync::atomic::Ordering::SeqCst), 0);

    // This computer: may.
    let (_, body) = request(addr, "GET", "/api/update", &local, "").await;
    assert!(body.contains(r#""can_install":true"#), "{body}");
    let (code, _) = request(addr, "POST", "/api/update/install", &local, "").await;
    assert_eq!(code, 202);
    assert_eq!(fake.0.load(std::sync::atomic::Ordering::SeqCst), 1);
}

async fn post_json(addr: SocketAddr, path: &str, host: &str, extra: &str, json: &str) -> u16 {
    let mut s = tokio::net::TcpStream::connect(addr).await.unwrap();
    let req = format!(
        "POST {path} HTTP/1.1\r\nHost: {host}\r\n{extra}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json}",
        json.len()
    );
    s.write_all(req.as_bytes()).await.unwrap();
    let mut buf = Vec::new();
    s.read_to_end(&mut buf).await.unwrap();
    let text = String::from_utf8_lossy(&buf).into_owned();
    text.split_whitespace().nth(1).unwrap().parse().unwrap()
}

#[tokio::test]
async fn the_window_takes_a_profile_only_from_this_computer() {
    let mut config = Config::default();
    config.server.token = "test-token-123".into();
    config.profile = "generic-1080p".into();
    let state = Arc::new(AppState::new(Hub::new(None), Mode::Live, config, None));
    let server = mfd_server::start(state.clone(), "127.0.0.1:0".parse().unwrap())
        .await
        .unwrap();
    let addr = server.addr;
    let local = format!("127.0.0.1:{}", addr.port());
    let body = r#"{"profile":"lian-li-us88v1"}"#;

    // Headless: no window to change.
    assert_eq!(
        post_json(addr, "/api/window/profile", &local, "", body).await,
        404
    );

    let applied = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let seen = applied.clone();
    let hook: mfd_server::WindowHook = Arc::new(move |command| {
        seen.lock().unwrap().push(match command {
            mfd_server::WindowCommand::Profile(p) => p.id,
            mfd_server::WindowCommand::Fullscreen(on) => format!("fullscreen {on}"),
            other => format!("{other:?}"),
        })
    });
    assert!(state.window.set(hook).is_ok());

    let token = "Authorization: Bearer test-token-123\r\n";
    assert_eq!(
        post_json(addr, "/api/window/profile", "pc.lan", token, body).await,
        403
    );
    let unknown = r#"{"profile":"nope"}"#;
    assert_eq!(
        post_json(addr, "/api/window/profile", &local, "", unknown).await,
        400
    );
    assert!(applied.lock().unwrap().is_empty());

    assert_eq!(
        post_json(addr, "/api/window/profile", &local, "", body).await,
        204
    );
    assert_eq!(*applied.lock().unwrap(), ["lian-li-us88v1"]);
    assert_eq!(
        state.config().profile,
        "lian-li-us88v1",
        "kept for the next start"
    );

    // Fullscreen: only from this computer, kept for the next start.
    let on = r#"{"fullscreen":true}"#;
    assert_eq!(
        send(addr, "PUT", "/api/window/fullscreen", "", on).await.0,
        204
    );
    assert_eq!(applied.lock().unwrap().last().unwrap(), "fullscreen true");
    assert!(state.config().window.fullscreen);
    let (_, info) = send(addr, "GET", "/api/info", "", "").await;
    assert!(
        info.contains(r#""window":{"fullscreen":true,"tray":false,"on_close":"ask""#),
        "{info}"
    );

    // In front of the others: off at first, only from this computer, kept for the next start.
    assert!(info.contains(r#""always_on_top":false"#), "{info}");
    let top = r#"{"always_on_top":true}"#;
    let foreign = format!("{token}Origin: http://pc.lan\r\n");
    let path = "/api/window/on-top";
    assert_eq!(send(addr, "PUT", path, &foreign, top).await.0, 403);
    assert!(!state.config().window.always_on_top);
    assert_eq!(send(addr, "PUT", path, "", top).await.0, 204);
    assert_eq!(applied.lock().unwrap().last().unwrap(), "OnTop(true)");
    assert!(state.config().window.always_on_top);
    let (_, info) = send(addr, "GET", "/api/info", "", "").await;
    assert!(info.contains(r#""always_on_top":true"#), "{info}");

    // Taps leave the focus with the game unless the user wants it otherwise.
    assert!(info.contains(r#""tap_takes_focus":false"#), "{info}");
    let takes = r#"{"tap_takes_focus":true}"#;
    let path = "/api/window/tap-focus";
    assert_eq!(send(addr, "PUT", path, &foreign, takes).await.0, 403);
    assert_eq!(send(addr, "PUT", path, "", takes).await.0, 204);
    assert_eq!(applied.lock().unwrap().last().unwrap(), "TapFocus");
    assert!(state.config().window.tap_takes_focus);
    let keyboard = r#"{"action":"keyboard","wanted":true}"#;
    let path = "/api/window/action";
    assert_eq!(send(addr, "POST", path, &foreign, keyboard).await.0, 403);
    assert_eq!(send(addr, "POST", path, "", keyboard).await.0, 204);
    assert_eq!(
        applied.lock().unwrap().last().unwrap(),
        "Keyboard { wanted: true, on_tap: false }"
    );
    let field = r#"{"action":"keyboard","wanted":false,"on_tap":true}"#;
    assert_eq!(send(addr, "POST", path, "", field).await.0, 204);
    assert_eq!(
        applied.lock().unwrap().last().unwrap(),
        "Keyboard { wanted: false, on_tap: true }"
    );

    // The tray: what closing does is remembered, hiding needs a tray.
    let action = "/api/window/action";
    let hide = r#"{"action":"hide"}"#;
    assert_eq!(send(addr, "POST", action, "", hide).await.0, 409);
    state
        .window_tray
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(send(addr, "POST", action, "", hide).await.0, 204);
    assert_eq!(applied.lock().unwrap().last().unwrap(), "Hide");
    let labels = r#"{"action":"labels","show":"","quit":"Ende"}"#;
    assert_eq!(send(addr, "POST", action, "", labels).await.0, 400);
    let tray = r#"{"on_close":"tray"}"#;
    assert_eq!(send(addr, "PUT", "/api/window/tray", "", tray).await.0, 204);
    let minimized = r#"{"start_minimized":true}"#;
    assert_eq!(
        send(addr, "PUT", "/api/window/tray", "", minimized).await.0,
        204
    );
    assert_eq!(
        state.config().window.on_close,
        mfd_core::config::OnClose::Tray
    );
    assert!(state.config().window.start_minimized);
    let before = applied.lock().unwrap().len();
    let quit = r#"{"action":"quit"}"#;
    assert_eq!(post_json(addr, action, "pc.lan", token, quit).await, 403);
    assert_eq!(
        request(addr, "PUT", "/api/window/tray", "pc.lan", token)
            .await
            .0,
        403
    );
    assert_eq!(
        applied.lock().unwrap().len(),
        before,
        "nothing reached the window"
    );
    assert_eq!(
        request(addr, "PUT", "/api/window/fullscreen", "pc.lan", token)
            .await
            .0,
        403
    );
}

async fn send(
    addr: SocketAddr,
    method: &str,
    path: &str,
    extra: &str,
    json: &str,
) -> (u16, String) {
    let mut s = tokio::net::TcpStream::connect(addr).await.unwrap();
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n{extra}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json}",
        addr.port(),
        json.len()
    );
    s.write_all(req.as_bytes()).await.unwrap();
    let mut buf = Vec::new();
    s.read_to_end(&mut buf).await.unwrap();
    let text = String::from_utf8_lossy(&buf).into_owned();
    let code = text.split_whitespace().nth(1).unwrap().parse().unwrap();
    let body = text
        .split_once("\r\n\r\n")
        .map_or("", |(_, b)| b)
        .to_owned();
    (code, body)
}

#[tokio::test]
async fn panel_layouts_are_kept_per_profile() {
    let mut config = Config::default();
    config.server.token = "test-token-123".into();
    let state = Arc::new(AppState::new(Hub::new(None), Mode::Live, config, None));
    let server = mfd_server::start(state.clone(), "127.0.0.1:0".parse().unwrap())
        .await
        .unwrap();
    let addr = server.addr;
    let path = "/api/layouts/lian-li-us88v1/pilot";

    let (code, body) = send(addr, "GET", "/api/layouts/lian-li-us88v1", "", "").await;
    assert_eq!(
        (code, body.as_str()),
        (200, "{}"),
        "nothing saved: the designed order"
    );

    let order = r#"["ship","nav","systems","side"]"#;
    assert_eq!(send(addr, "PUT", path, "", order).await.0, 204);
    let (_, body) = send(addr, "GET", "/api/layouts/lian-li-us88v1", "", "").await;
    assert_eq!(body, format!(r#"{{"pilot":{order}}}"#));
    let (_, other) = send(addr, "GET", "/api/layouts/generic-1080p", "", "").await;
    assert_eq!(other, "{}", "another profile keeps its own");
    assert_eq!(state.config().layouts["lian-li-us88v1"]["pilot"][0], "ship");
    // A ground vehicle has an arrangement of its own, next to the spaceship's.
    let ground = r#"["systems","driving"]"#;
    assert_eq!(
        send(
            addr,
            "PUT",
            "/api/layouts/lian-li-us88v1/ground",
            "",
            ground
        )
        .await
        .0,
        204
    );
    assert_eq!(
        state.config().layouts["lian-li-us88v1"]["ground"][0],
        "systems"
    );
    assert_eq!(state.config().layouts["lian-li-us88v1"]["pilot"][0], "ship");
    assert_eq!(
        send(addr, "DELETE", "/api/layouts/lian-li-us88v1/ground", "", "")
            .await
            .0,
        204
    );

    for bad in [r#"[]"#, r#"["nav","nav"]"#, r#"["Nav"]"#, r#"["a b"]"#] {
        assert_eq!(send(addr, "PUT", path, "", bad).await.0, 400, "{bad}");
    }
    assert_eq!(
        send(
            addr,
            "PUT",
            "/api/layouts/lian-li-us88v1/settings",
            "",
            order
        )
        .await
        .0,
        400
    );
    assert_eq!(
        send(addr, "PUT", "/api/layouts/nope/pilot", "", order)
            .await
            .0,
        400
    );

    assert_eq!(send(addr, "DELETE", path, "", "").await.0, 204);
    assert!(
        state.config().layouts.is_empty(),
        "reset leaves no empty entry"
    );

    // Another device needs the token.
    let (code, _) = request(addr, "PUT", path, "pc.lan", "").await;
    assert_eq!(code, 401);
}

#[tokio::test]
async fn a_headless_profile_is_the_default_until_the_settings_choose_one() {
    let config = Config {
        profile: "generic-1080p".into(),
        ..Config::default()
    };
    let state = Arc::new(AppState::new(Hub::new(None), Mode::Live, config, None));
    let server = mfd_server::start(state.clone(), "127.0.0.1:0".parse().unwrap())
        .await
        .unwrap();
    let addr = server.addr;

    state.set_profile_override(Some("lian-li-us88v1".into()));
    assert_eq!(state.profile_or_default(None).id, "lian-li-us88v1");
    assert_eq!(
        state.profile_or_default(Some("tablet-portrait")).id,
        "tablet-portrait",
        "a browser may still pick its own"
    );
    let (_, info) = send(addr, "GET", "/api/info", "", "").await;
    assert!(info.contains(r#""profile":"lian-li-us88v1""#), "{info}");
    assert_eq!(state.config().profile, "generic-1080p", "not saved");

    let (code, _) = send(
        addr,
        "PUT",
        "/api/config",
        "",
        r#"{"profile":"tablet-portrait"}"#,
    )
    .await;
    assert_eq!(code, 204);
    assert_eq!(state.profile_or_default(None).id, "tablet-portrait");
}

#[tokio::test]
async fn phones_and_tablets_fit_themselves() {
    let config = Config {
        profile: "corsair-xeneon-edge".into(),
        ..Config::default()
    };
    let state = AppState::new(Hub::new(None), Mode::Live, config, None);
    let profile = |id: Option<&str>, fit: bool| state.profile_for(id, fit).id;

    assert_eq!(profile(None, false), "corsair-xeneon-edge");
    assert_eq!(profile(None, true), "fit-window");
    // Old bookmarks name a profile, which still counts; one that is gone does not.
    assert_eq!(profile(Some("tablet-portrait"), true), "tablet-portrait");
    assert_eq!(profile(Some("gone"), true), "fit-window");
    // `--headless --profile …` sets up displays that open the plain address.
    state.set_profile_override(Some("generic-800x480".into()));
    assert_eq!(profile(None, true), "generic-800x480");
}

#[tokio::test]
async fn game_actions_only_when_on_and_allowed() {
    // The game offers one allowed action, one holdable and one RustyMFD never triggers.
    let mock = mfd_core::mock::MockServer::builder()
        .frames(scenario("quantum").unwrap())
        .interval(Duration::from_millis(5))
        .list_actions(mfd_core::mock::ListActions::Ok(
            [
                ("v_power_toggle_shields", false),
                ("v_invoke_ping", true),
                ("v_self_destruct", false),
            ]
            .into_iter()
            .map(|(name, holdable)| mfd_core::actions::TriggerableAction {
                action_name: name.into(),
                category: "test".into(),
                holdable,
            })
            .collect(),
        ))
        .start()
        .await;
    let hub = Hub::new(None);
    hub.connect(mock.addr().to_string(), None);
    let config = Config {
        server: mfd_core::config::ServerConfig {
            token: "test-token-123".into(),
            ..Default::default()
        },
        ..Config::default()
    };
    let state = Arc::new(AppState::new(hub.clone(), Mode::Live, config, None));
    let addr = mfd_server::start(state.clone(), "127.0.0.1:0".parse().unwrap())
        .await
        .unwrap()
        .addr;
    // The SDK fetches the game's list after connecting.
    for _ in 0..100 {
        if hub.actions().is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let (_, info) = send(addr, "GET", "/api/actions", "", "").await;
    assert!(info.contains(r#""enabled":false"#), "{info}");
    assert!(info.contains("v_power_toggle_shields"), "{info}");
    assert!(!info.contains("v_self_destruct"), "never offered: {info}");

    let shields = "/api/actions/v_power_toggle_shields";
    assert_eq!(send(addr, "POST", shields, "", "{}").await.0, 403, "off");

    // Another device cannot switch actions on, even with the token.
    let bearer = "Authorization: Bearer test-token-123\r\n";
    assert_eq!(
        request(addr, "PUT", "/api/actions", "pc.lan", bearer)
            .await
            .0,
        403
    );
    assert!(!state.config().actions.enabled);

    let (code, _) = send(addr, "PUT", "/api/actions", "", r#"{"enabled":true}"#).await;
    assert_eq!(code, 204);
    let (code, body) = send(addr, "POST", shields, "", "{}").await;
    assert_eq!((code, body.as_str()), (200, r#"{"status":"ok"}"#));
    assert_eq!(
        send(addr, "POST", "/api/actions/v_self_destruct", "", "{}")
            .await
            .0,
        404,
        "the game offers it, RustyMFD does not"
    );
    assert_eq!(
        send(addr, "POST", "/api/actions/emote_wave", "", "{}")
            .await
            .0,
        404,
        "allowed, but not offered by the game"
    );
    let ping = "/api/actions/v_invoke_ping";
    assert_eq!(
        send(addr, "POST", ping, "", r#"{"hold_ms":1500}"#).await.0,
        200
    );
    let calls = mock.wait_for_trigger_calls(2, Duration::from_secs(2)).await;
    assert_eq!(calls, ["v_power_toggle_shields", "v_invoke_ping"]);
}

#[tokio::test]
async fn favourite_emotes_are_chosen_and_reset() {
    let (_mock, _state, addr) = network_state().await;
    let put = async |favourites: &str| {
        let body = format!(r#"{{"emotes":{{"favourites":{favourites}}}}}"#);
        send(addr, "PUT", "/api/config", "", &body).await.0
    };
    let shown = async |part: &str| {
        let (_, info) = send(addr, "GET", "/api/actions", "", "").await;
        assert!(info.contains(part), "{part} in {info}");
    };
    shown(r#""emote_favourites":null"#).await;
    assert_eq!(put(r#"["sit","atease"]"#).await, 204);
    shown(r#""emote_favourites":["sit","atease"]"#).await;
    // A refused choice and a change of something else keep it.
    assert_eq!(put(r#"["sit","sit"]"#).await, 400);
    assert_eq!(put(r#"["v_eject"]"#).await, 400);
    let other = r#"{"rsi_status":{"show":false}}"#;
    assert_eq!(send(addr, "PUT", "/api/config", "", other).await.0, 204);
    shown(r#""emote_favourites":["sit","atease"]"#).await;
    assert_eq!(put("[]").await, 204);
    shown(r#""emote_favourites":[]"#).await;
    assert_eq!(put("null").await, 204);
    shown(r#""emote_favourites":null"#).await;
}

type Ws =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

/// Reads a WebSocket until it closes; returns the last text that is not a snapshot.
async fn until_closed(ws: &mut Ws) -> String {
    let mut last = String::new();
    tokio::time::timeout(Duration::from_secs(5), async {
        while let Some(Ok(message)) = ws.next().await {
            if let Ok(text) = message.to_text()
                && !text.is_empty()
                && !text.contains(r#""type":"snapshot""#)
            {
                last = text.to_owned();
            }
        }
    })
    .await
    .expect("the server closes the connection");
    last
}

/// An address of this computer that is not loopback, to play another device.
fn lan_ip() -> Option<std::net::IpAddr> {
    let any: SocketAddr = "0.0.0.0:1".parse().unwrap();
    mfd_server::lan_urls(any).first().map(|url| {
        let addr: SocketAddr = url["http://".len()..url.len() - 1].parse().unwrap();
        addr.ip()
    })
}

async fn network_state() -> (mfd_core::mock::MockServer, Arc<AppState>, SocketAddr) {
    let mock = mfd_core::mock::MockServer::builder()
        .frames(scenario("quantum").unwrap())
        .interval(Duration::from_millis(5))
        .start()
        .await;
    let hub = Hub::new(None);
    hub.connect(mock.addr().to_string(), None);
    let mut config = Config::default();
    config.server.token = "test-token-123".into();
    let state = Arc::new(AppState::new(hub, Mode::Live, config, None));
    let server = mfd_server::start(state.clone(), "127.0.0.1:0".parse().unwrap())
        .await
        .unwrap();
    (mock, state, server.addr)
}

fn network(remote: bool, port: u16) -> String {
    format!(r#"{{"remote":{remote},"port":{port}}}"#)
}

#[tokio::test]
async fn the_server_opens_to_other_devices_and_closes_again_while_it_runs() {
    let (_mock, state, addr) = network_state().await;
    let port = addr.port();
    let (mut local_ws, _) = tokio_tungstenite::connect_async(format!("ws://{addr}/ws"))
        .await
        .unwrap();

    let (code, body) = send(addr, "PUT", "/api/server", "", &network(true, port)).await;
    assert_eq!(code, 200, "{body}");
    assert_eq!(
        state.listening.addr().unwrap().to_string(),
        format!("0.0.0.0:{port}")
    );
    assert!(
        state.config().server.bind.is_unspecified(),
        "kept for the next start"
    );
    assert_eq!(state.config().server.port, port);
    let (_, info) = send(addr, "GET", "/api/info", "", "").await;
    assert!(
        info.contains(r#""remote":true,"can_change":true"#),
        "{info}"
    );

    let ip = lan_ip();
    let mut device = None;
    if let Some(ip) = ip {
        let lan = SocketAddr::new(ip, port);
        let host = lan.to_string();
        assert_eq!(get(lan, "/api/info", &host, "").await, 401);
        let url = format!("ws://{lan}/ws?token=test-token-123");
        let (ws, _) = tokio_tungstenite::connect_async(url).await.unwrap();
        // An idle connection a browser would use again.
        let mut idle = tokio::net::TcpStream::connect(lan).await.unwrap();
        idle.write_all(format!("GET /api/health HTTP/1.1\r\nHost: {host}\r\n\r\n").as_bytes())
            .await
            .unwrap();
        let mut buf = [0; 1024];
        assert!(idle.read(&mut buf).await.unwrap() > 0);
        device = Some((lan, ws, idle));
    }

    let (code, body) = send(addr, "PUT", "/api/server", "", &network(false, port)).await;
    assert_eq!(code, 200, "{body}");
    assert_eq!(state.listening.addr(), Some(addr));
    assert!(state.config().server.bind.is_loopback());
    if let Some((lan, mut ws, mut idle)) = device {
        assert!(
            until_closed(&mut ws).await.contains("hello"),
            "no hint where to go"
        );
        let mut rest = Vec::new();
        tokio::time::timeout(Duration::from_secs(5), idle.read_to_end(&mut rest))
            .await
            .expect("the idle connection is closed")
            .ok();
        assert!(tokio::net::TcpStream::connect(lan).await.is_err());
    }

    // The window on this computer never lost its connection.
    for _ in 0..5 {
        let next = tokio::time::timeout(Duration::from_secs(5), local_ws.next()).await;
        assert!(!next.unwrap().unwrap().unwrap().is_close());
    }
}

#[tokio::test]
async fn pages_are_told_the_new_port() {
    let (_mock, state, addr) = network_state().await;
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{addr}/ws"))
        .await
        .unwrap();
    let free = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let new = free.local_addr().unwrap();
    drop(free);

    let body = network(false, new.port());
    let (code, answer) = send(addr, "PUT", "/api/server", "", &body).await;
    assert_eq!(
        (code, answer),
        (200, format!(r#"{{"port":{}}}"#, new.port()))
    );
    assert_eq!(
        until_closed(&mut ws).await,
        format!(
            r#"{{"type":"moved","from":{},"port":{}}}"#,
            addr.port(),
            new.port()
        )
    );
    assert!(
        tokio::net::TcpStream::connect(addr).await.is_err(),
        "old port closed"
    );
    assert_eq!(send(new, "GET", "/api/info", "", "").await.0, 200);
    assert_eq!(state.config().server.port, new.port());
}

#[tokio::test]
async fn a_failed_move_changes_nothing() {
    let (_mock, state, addr) = network_state().await;
    let taken = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = taken.local_addr().unwrap().port();
    let before = state.config().server.port;
    for remote in [false, true] {
        let (code, body) = send(addr, "PUT", "/api/server", "", &network(remote, port)).await;
        assert_eq!(code, 409, "{body}");
        assert!(body.contains("cannot listen on"), "{body}");
    }

    // The same port, but another program holds it on another address of this computer: the
    // server has to let go of it first and must come back.
    let other = SocketAddr::from(([127, 0, 0, 2], addr.port()));
    if let Ok(_other) = tokio::net::TcpListener::bind(other).await
        && cfg!(target_os = "linux")
    {
        let body = network(true, addr.port());
        assert_eq!(send(addr, "PUT", "/api/server", "", &body).await.0, 409);
    }
    assert_eq!(state.listening.addr(), Some(addr));
    assert_eq!(state.config().server.port, before);
    assert!(state.config().server.bind.is_loopback());
    assert_eq!(send(addr, "GET", "/api/info", "", "").await.0, 200);
}

#[tokio::test]
async fn only_this_computer_changes_the_network_and_only_to_usable_ports() {
    let (_mock, state, addr) = network_state().await;
    let token = "Authorization: Bearer test-token-123\r\n";
    let (code, _) = request(addr, "PUT", "/api/server", "pc.lan", token).await;
    assert_eq!(code, 403);
    let (_, info) = request(addr, "GET", "/api/info", "pc.lan", token).await;
    assert!(info.contains(r#""can_change":false"#), "{info}");

    // 2942 is the game's own port.
    for port in ["0", "2942", "70000", "-1", "\"x\""] {
        let body = format!(r#"{{"remote":false,"port":{port}}}"#);
        let (code, _) = send(addr, "PUT", "/api/server", "", &body).await;
        assert!((400..=422).contains(&code) && code != 409, "{port}: {code}");
    }
    assert_eq!(state.listening.addr(), Some(addr));
}

#[tokio::test]
async fn a_substitute_port_is_reported_until_a_port_is_chosen() {
    let (_mock, state, addr) = network_state().await;
    state
        .listening
        .set_unavailable(Some("0.0.0.0:2943".parse().unwrap()));
    let (_, info) = send(addr, "GET", "/api/info", "", "").await;
    assert!(info.contains(r#""port_in_use":2943"#), "{info}");
    assert!(info.contains(r#""remote":true"#), "as configured: {info}");

    let body = network(false, addr.port());
    assert_eq!(send(addr, "PUT", "/api/server", "", &body).await.0, 200);
    let (_, info) = send(addr, "GET", "/api/info", "", "").await;
    assert!(!info.contains("port_in_use"), "{info}");
}

/// Counts how often the weather is asked for.
struct FakeWeather(std::sync::atomic::AtomicU32);

impl mfd_core::weather::WeatherSource for FakeWeather {
    fn get(&self, _: &str) -> mfd_core::weather::WeatherStatus {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        mfd_core::weather::WeatherStatus {
            loading: true,
            ..Default::default()
        }
    }
}

#[tokio::test]
async fn weather_is_asked_for_only_with_a_place() {
    let state = Arc::new(AppState::new(
        Hub::new(None),
        Mode::Live,
        Config::default(),
        None,
    ));
    let fake = Arc::new(FakeWeather(std::sync::atomic::AtomicU32::new(0)));
    assert!(state.weather.set(fake.clone()).is_ok());
    let addr = mfd_server::start(state.clone(), "127.0.0.1:0".parse().unwrap())
        .await
        .unwrap()
        .addr;
    let asked = || fake.0.load(std::sync::atomic::Ordering::SeqCst);

    let (code, body) = send(addr, "GET", "/api/weather", "", "").await;
    assert_eq!(code, 200);
    assert!(body.contains(r#""location":"""#), "{body}");
    assert_eq!(asked(), 0, "no place, no request");

    let place = |p: &str| format!(r#"{{"weather":{{"location":"{p}"}}}}"#);
    let (code, _) = send(addr, "PUT", "/api/config", "", &place(":help")).await;
    assert_eq!(code, 400);
    let (code, _) = send(addr, "PUT", "/api/config", "", &place(" Berlin ")).await;
    assert_eq!(code, 204);
    let (_, body) = send(addr, "GET", "/api/weather", "", "").await;
    assert!(body.contains(r#""location":"Berlin""#), "{body}");
    assert_eq!(asked(), 1);
}

#[tokio::test]
async fn any_device_starts_the_launcher_but_only_this_computer_chooses_it() {
    let mut config = Config::default();
    config.server.token = "test-token-123".into();
    let state = Arc::new(AppState::new(Hub::new(None), Mode::Live, config, None));
    let started = Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen = started.clone();
    let hook: mfd_server::LauncherHook = Arc::new(move |path| {
        seen.lock().unwrap().push(path.to_owned());
        Ok(())
    });
    assert!(state.launcher.set(hook).is_ok());
    let addr = mfd_server::start(state.clone(), "127.0.0.1:0".parse().unwrap())
        .await
        .unwrap()
        .addr;
    let local = format!("127.0.0.1:{}", addr.port());
    let token = "Authorization: Bearer test-token-123\r\n";
    // The test program itself is a file every system can start.
    let exe = std::env::current_exe().unwrap();
    let body = serde_json::json!({ "path": format!("\"{}\"", exe.display()) }).to_string();

    let foreign = format!("{token}Origin: http://pc.lan\r\n");
    let (code, _) = send(addr, "PUT", "/api/launcher", &foreign, &body).await;
    assert_eq!(code, 403, "another device cannot choose the program");
    let missing = r#"{"path":"/no/such/launcher.exe"}"#;
    let (code, _) = send(addr, "PUT", "/api/launcher", "", missing).await;
    assert_eq!(code, 400);
    let (code, _) = send(addr, "PUT", "/api/launcher", "", &body).await;
    assert_eq!(code, 204);
    assert_eq!(state.config().launcher.path, exe.display().to_string());

    let (_, info) = request(addr, "GET", "/api/info", "pc.lan", token).await;
    let info: serde_json::Value = serde_json::from_str(&info).unwrap();
    assert_eq!(info["launcher"]["found"], true);
    assert_eq!(info["launcher"]["can_change"], false);
    assert!(info["launcher"]["path"].is_null(), "{info}");
    let (_, info) = request(addr, "GET", "/api/info", &local, "").await;
    let info: serde_json::Value = serde_json::from_str(&info).unwrap();
    assert_eq!(info["launcher"]["path"], exe.display().to_string());

    let (code, _) = request(addr, "POST", "/api/launcher/start", "pc.lan", "").await;
    assert_eq!(code, 401, "no token");
    assert!(started.lock().unwrap().is_empty());
    for _ in 0..2 {
        let (code, _) = request(addr, "POST", "/api/launcher/start", "pc.lan", token).await;
        assert_eq!(code, 204);
    }
    assert_eq!(
        *started.lock().unwrap(),
        [exe],
        "a double tap starts it once"
    );
}

struct FakeAutostart(std::sync::atomic::AtomicBool);

impl mfd_server::Autostart for FakeAutostart {
    fn enabled(&self) -> bool {
        self.0.load(std::sync::atomic::Ordering::SeqCst)
    }
    fn set(&self, on: bool) -> Result<(), String> {
        self.0.store(on, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }
}

#[tokio::test]
async fn only_this_computer_switches_autostart() {
    let mut config = Config::default();
    config.server.token = "test-token-123".into();
    let state = Arc::new(AppState::new(Hub::new(None), Mode::Live, config, None));
    let hook: mfd_server::WindowHook = Arc::new(|_| {});
    assert!(state.window.set(hook).is_ok());
    let addr = mfd_server::start(state.clone(), "127.0.0.1:0".parse().unwrap())
        .await
        .unwrap()
        .addr;
    let on = r#"{"enabled":true}"#;
    let put = async |extra: &str| {
        send(addr, "PUT", "/api/window/autostart", extra, on)
            .await
            .0
    };

    assert_eq!(put("").await, 404, "a system without autostart");
    let fake = Arc::new(FakeAutostart(false.into()));
    assert!(state.autostart.set(fake.clone()).is_ok());
    let foreign = "Authorization: Bearer test-token-123\r\nOrigin: http://pc.lan\r\n";
    assert_eq!(put(foreign).await, 403);
    let (_, info) = send(addr, "GET", "/api/info", "", "").await;
    assert!(info.contains(r#""autostart":false"#), "{info}");
    assert_eq!(put("").await, 204);
    let (_, info) = send(addr, "GET", "/api/info", "", "").await;
    assert!(info.contains(r#""autostart":true"#), "{info}");
}

/// Counts how often RSI's status is asked for.
struct FakeRsiStatus(std::sync::atomic::AtomicU32);

impl mfd_core::rsi_status::RsiStatusSource for FakeRsiStatus {
    fn get(&self) -> mfd_core::rsi_status::RsiStatus {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        mfd_core::rsi_status::RsiStatus {
            failed: true,
            ..Default::default()
        }
    }
}

#[tokio::test]
async fn rsi_status_is_not_asked_for_when_switched_off() {
    let state = Arc::new(AppState::new(
        Hub::new(None),
        Mode::Live,
        Config::default(),
        None,
    ));
    let fake = Arc::new(FakeRsiStatus(std::sync::atomic::AtomicU32::new(0)));
    assert!(state.rsi_status.set(fake.clone()).is_ok());
    let addr = mfd_server::start(state.clone(), "127.0.0.1:0".parse().unwrap())
        .await
        .unwrap()
        .addr;
    let (_, body) = send(addr, "GET", "/api/rsi-status", "", "").await;
    assert!(body.contains(r#""show":true"#), "{body}");
    assert!(body.contains(r#""failed":true"#), "{body}");

    let off = r#"{"rsi_status":{"show":false}}"#;
    let (code, _) = send(addr, "PUT", "/api/config", "", off).await;
    assert_eq!(code, 204);
    let (_, body) = send(addr, "GET", "/api/rsi-status", "", "").await;
    assert!(body.contains(r#""show":false"#), "{body}");
    assert!(body.contains(r#""failed":false"#), "{body}");
    assert_eq!(fake.0.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[tokio::test]
async fn silence_means_a_lost_server() {
    // Nothing connected: no snapshot changes any more.
    let state = Arc::new(AppState::new(
        Hub::new(None),
        Mode::Live,
        Config::default(),
        None,
    ));
    let server = mfd_server::start(state, "127.0.0.1:0".parse().unwrap())
        .await
        .unwrap();
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{}/ws", server.addr))
        .await
        .unwrap();
    // hello, the snapshot, and the same snapshot again.
    for _ in 0..3 {
        tokio::time::timeout(Duration::from_secs(8), ws.next())
            .await
            .expect("a message within a few seconds")
            .unwrap()
            .unwrap();
    }
}

#[tokio::test]
async fn a_passphrase_goes_to_the_connection_in_use() {
    // `--game` set another address than the config's for this run.
    let hub = Hub::new(None);
    hub.connect("127.0.0.1:9".into(), None);
    let state = Arc::new(AppState::new(
        hub.clone(),
        Mode::Live,
        Config::default(),
        None,
    ));
    let server = mfd_server::start(state, "127.0.0.1:0".parse().unwrap())
        .await
        .unwrap();
    let body = r#"{"passphrase":"some words"}"#;
    let mut s = tokio::net::TcpStream::connect(server.addr).await.unwrap();
    let request = format!(
        "POST /api/passphrase HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        server.addr,
        body.len()
    );
    s.write_all(request.as_bytes()).await.unwrap();
    let mut answer = String::new();
    s.read_to_string(&mut answer).await.unwrap();
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert_eq!(hub.addr(), "127.0.0.1:9");
}

#[tokio::test]
async fn a_new_token_disconnects_other_devices() {
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;
    let (_mock, addr, token) = setup().await;
    // A foreign Host stands for another device: it needs the token.
    let mut request = format!("ws://{addr}/ws?token={token}")
        .into_client_request()
        .unwrap();
    request
        .headers_mut()
        .insert("host", "192.168.1.20:2943".parse().unwrap());
    let (mut other, _) = tokio_tungstenite::connect_async(request).await.unwrap();
    let (mut own, _) = tokio_tungstenite::connect_async(format!("ws://{addr}/ws"))
        .await
        .unwrap();
    assert!(other.next().await.unwrap().is_ok());

    let post = |host: String, query: String| async move {
        let mut s = tokio::net::TcpStream::connect(addr).await.unwrap();
        let request = format!(
            "POST /api/token{query} HTTP/1.1\r\nHost: {host}\r\nContent-Length: 0\r\n\
             Connection: close\r\n\r\n"
        );
        s.write_all(request.as_bytes()).await.unwrap();
        let mut answer = String::new();
        s.read_to_string(&mut answer).await.unwrap();
        answer.split(' ').nth(1).unwrap().to_owned()
    };
    let with_token = format!("?token={token}");
    assert_eq!(
        post("192.168.1.20".into(), with_token.clone()).await,
        "403",
        "not from another device"
    );
    assert_eq!(post(addr.to_string(), String::new()).await, "204");

    // The other device is dropped and its token is void.
    tokio::time::timeout(Duration::from_secs(5), async {
        while let Some(Ok(message)) = other.next().await {
            if message.is_close() {
                break;
            }
        }
    })
    .await
    .expect("disconnected");
    let path = format!("/api/info{with_token}");
    assert_eq!(get(addr, &path, "192.168.1.20", "").await, 401);
    // This computer stays connected.
    for _ in 0..20 {
        let message = own.next().await.unwrap().unwrap();
        assert!(!message.is_close());
    }
}
