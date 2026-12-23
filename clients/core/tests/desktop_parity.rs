//! End-to-end tests for the desktop GUI extensions on `Client`:
//! overlay `x-draw` dispatch, `MediaKind::VoiceOut` audio playback,
//! interactive `confirm.request`, `open` launcher, single-Esc overlay clear,
//! `stop_now` + `resume`, and `live.start` (`speak: true`).

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;

use freefall_client_core::fakes;
use freefall_client_core::safety::{Decision, UserEvent, UserEventKind};
use freefall_client_core::session::{Client, ClientConfig};
use freefall_client_core::transport::{Incoming, Transport};
use freefall_client_core::media::{self, MediaKind};
use freefall_protocol::{Mode, NackScope};
use serde_json::{Value, json};

#[derive(Default)]
struct FakeTransport {
    inbox: VecDeque<Incoming>,
    sent_text: Vec<Value>,
    sent_bin: Vec<Vec<u8>>,
}

impl FakeTransport {
    fn push_event(&mut self, kind: &str, data: Value) {
        let env = json!({
            "type": kind,
            "id": "e1",
            "session": "s1",
            "ts": 1.0,
            "data": data,
        });
        self.inbox.push_back(Incoming::Text(env.to_string()));
    }

    fn push_binary(&mut self, bytes: Vec<u8>) {
        self.inbox.push_back(Incoming::Binary(bytes));
    }
}

#[derive(Clone, Default)]
struct SharedTransport(Rc<RefCell<FakeTransport>>);

impl Transport for SharedTransport {
    fn send_text(&mut self, text: String) -> Result<(), String> {
        let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        self.0.borrow_mut().sent_text.push(v);
        Ok(())
    }

    fn send_binary(&mut self, bytes: Vec<u8>) -> Result<(), String> {
        self.0.borrow_mut().sent_bin.push(bytes);
        Ok(())
    }

    fn recv(&mut self, _timeout: Duration) -> Result<Option<Incoming>, String> {
        Ok(self.0.borrow_mut().inbox.pop_front())
    }
}

#[allow(dead_code)]
fn _unused_impl_marker() {}

#[cfg(any())]
impl Transport for FakeTransport {
    fn send_text(&mut self, text: String) -> Result<(), String> {
        let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        self.sent_text.push(v);
        Ok(())
    }

    fn send_binary(&mut self, bytes: Vec<u8>) -> Result<(), String> {
        self.sent_bin.push(bytes);
        Ok(())
    }

    fn recv(&mut self, _timeout: Duration) -> Result<Option<Incoming>, String> {
        Ok(self.inbox.pop_front())
    }
}

#[test]
fn desktop_handlers_draw_voice_confirm_open_esc_and_resume() {
    let shared = SharedTransport::default();
    shared.0.borrow_mut().push_event(
        "session.created",
        json!({
            "session": "s1",
            "brain": "0.2.0",
            "provider": "fake:demo",
            "decider": "local",
            "routines": true
        }),
    );

    let mut cfg = ClientConfig::new("freefall-windows/0.2");
    cfg.mode = Mode::Drive;
    cfg.drive_consent = true;
    cfg.enable_draw = true;
    cfg.enable_live = true;
    cfg.enable_routines = true;
    cfg.enable_voice_out = true;
    cfg.confirmations = Some(true);
    cfg.app_notes = Some(true);

    let (backends, _) = fakes::backends(None);
    let mut client = Client::new(cfg, shared.clone(), backends);

    let drawn: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let drawn_c = Rc::clone(&drawn);
    client.set_draw_handler(Box::new(move |line, _mapping, _el| {
        drawn_c.borrow_mut().push(line.to_string());
        Ok(())
    }));

    let voice_bytes: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(Vec::new()));
    let voice_c = Rc::clone(&voice_bytes);
    client.set_voice_out_handler(Box::new(move |pcm| {
        voice_c.borrow_mut().extend_from_slice(pcm);
    }));

    let opened: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let opened_c = Rc::clone(&opened);
    client.set_open_handler(Box::new(move |app| {
        opened_c.borrow_mut().push(app.to_string());
        Ok(())
    }));

    let esc_clears: Rc<RefCell<u32>> = Rc::new(RefCell::new(0));
    let esc_c = Rc::clone(&esc_clears);
    client.set_single_escape_handler(Box::new(move || {
        *esc_c.borrow_mut() += 1;
    }));

    client.set_confirm_handler(Box::new(|req| req.summary.contains("Send")));

    let created = client.start(Duration::from_secs(1)).unwrap();
    assert_eq!(created.routines, Some(true));
    assert!(client.capture_once().unwrap());

    // 1. x-draw commands (box + clear) must bypass lines::parse and invoke draw_handler.
    shared.0.borrow_mut().push_event(
        "computer.commands",
        json!({
            "cmds": [
                { "cmd_id": "d1", "line": r#"box 10 20 100 50 "Click here" color=orange"#, "mode": "drive" },
                { "cmd_id": "d2", "line": "clear", "mode": "drive" },
                { "cmd_id": "o1", "line": r#"open "Notepad""#, "mode": "drive" }
            ]
        }),
    );
    client.pump(Duration::from_millis(10)).unwrap();
    assert_eq!(drawn.borrow().len(), 2);
    assert!(drawn.borrow()[0].starts_with("box 10 20"));
    assert_eq!(drawn.borrow()[1], "clear");
    assert_eq!(*opened.borrow(), vec!["Notepad".to_string()]);
    assert!(client.results.iter().all(|r| r.ok));

    // 2. VoiceOut binary frame reaches voice_out_handler.
    let pcm = vec![1u8, 2, 3, 4, 5, 6];
    shared.0.borrow_mut()
        .push_binary(media::encode(MediaKind::VoiceOut, 1.0, 1, &pcm));
    client.pump(Duration::from_millis(10)).unwrap();
    assert_eq!(*voice_bytes.borrow(), pcm);

    // 3. Interactive confirmation handler approves matching prompt.
    shared.0.borrow_mut().push_event(
        "confirm.request",
        json!({
            "confirm_id": "cf1",
            "cmd_id": "c9",
            "summary": "Send email",
            "countdown_s": 15.0
        }),
    );
    client.pump(Duration::from_millis(10)).unwrap();
    assert!(shared.0.borrow_mut().sent_text.iter().any(|m| {
        m["type"] == "confirm.reply" && m["data"]["confirm_id"] == "cf1" && m["data"]["approved"] == true
    }));

    // 4. Single Escape clears overlay without killing session.
    let d = client
        .on_user_event(UserEvent {
            t: 1.0,
            kind: UserEventKind::KeyDown { escape: true },
            tag: 0,
        })
        .unwrap();
    assert_ne!(d, Decision::KillAll);
    assert_eq!(*esc_clears.borrow(), 1);
    assert!(!client.stopped());

    // 5. stop_now latches stopped, and resume() allows subsequent tasks to run.
    client.stop_now(NackScope::Escape).unwrap();
    assert!(client.stopped());
    client.resume();
    assert!(!client.stopped());

    // 6. send_live_start emits speak=true and provider.
    client
        .send_live_start(Some("gemini-live:gemini-4-live"), true)
        .unwrap();
    assert!(shared.0.borrow_mut().sent_text.iter().any(|m| {
        m["type"] == "live.start"
            && m["data"]["speak"] == true
            && m["data"]["provider"] == "gemini-live:gemini-4-live"
    }));
}
