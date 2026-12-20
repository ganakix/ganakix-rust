//! The client against a mock transport: no network, no key, no runtime.

use std::future::{ready, Future};
use std::pin::pin;
use std::sync::Mutex;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

use ganakix::{Client, Error, Reply, Transport};
use serde_json::json;

const KEY: &str = "test-key-not-real";

/// Runs a future that never waits (the mock answers at once).
fn block_on<F: Future>(f: F) -> F::Output {
    fn noop(_: *const ()) {}
    fn clone(p: *const ()) -> RawWaker {
        RawWaker::new(p, &VTABLE)
    }
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut cx = Context::from_waker(&waker);
    let mut f = pin!(f);
    loop {
        if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

#[derive(Debug, Clone)]
struct Seen {
    method: String,
    url: String,
    auth: Option<String>,
    request_id: Option<String>,
    body: Option<String>,
}

struct Mock {
    status: u16,
    reply: String,
    seen: Mutex<Vec<Seen>>,
}

impl Mock {
    fn new(status: u16, reply: serde_json::Value) -> Self {
        Mock {
            status,
            reply: reply.to_string(),
            seen: Mutex::new(Vec::new()),
        }
    }
    fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }
}

impl Transport for &Mock {
    fn send(
        &self,
        method: &str,
        url: &str,
        headers: &[(&str, String)],
        body: Option<&str>,
    ) -> impl Future<Output = Result<Reply, String>> + Send {
        let h = |n: &str| {
            headers
                .iter()
                .find(|(k, _)| *k == n)
                .map(|(_, v)| v.clone())
        };
        self.seen.lock().unwrap().push(Seen {
            method: method.into(),
            url: url.into(),
            auth: h("authorization"),
            request_id: h("x-request-id"),
            body: body.map(str::to_string),
        });
        ready(Ok(Reply {
            status: self.status,
            request_id: Some("req-1".into()),
            body: self.reply.clone(),
        }))
    }
}

#[test]
fn posts_json_with_the_key_and_returns_the_envelope() {
    let envelope = json!({"success": true, "version": "1", "request_id": "r", "timestamp": "t", "data": {"tithi": "made-up"}});
    let mock = Mock::new(200, envelope.clone());
    let c = Client::new(KEY, &mock)
        .unwrap()
        .with_base_url("https://mock.invalid/v1/");
    let body = json!({"datetime_utc": "2000-01-01T00:00:00Z"});
    let reply = block_on(c.call("POST", "/panchanga", &[], &[], Some(&body), Some("abc"))).unwrap();
    assert_eq!(reply, envelope);
    assert_eq!(block_on(c.panchanga(&json!({}))).unwrap(), envelope);
    let s = mock.seen()[0].clone();
    assert_eq!(
        (s.method.as_str(), s.url.as_str()),
        ("POST", "https://mock.invalid/v1/panchanga")
    );
    assert_eq!(s.auth.as_deref(), Some("Bearer test-key-not-real"));
    assert_eq!(s.request_id.as_deref(), Some("abc"));
    assert_eq!(
        s.body.as_deref(),
        Some(r#"{"datetime_utc":"2000-01-01T00:00:00Z"}"#)
    );
}

#[test]
fn fills_path_parameters_and_leaves_out_unset_query_values() {
    let mock = Mock::new(200, json!({"success": true}));
    let c = Client::new(KEY, &mock)
        .unwrap()
        .with_base_url("https://mock.invalid/v1");
    block_on(c.tarot_cards_card_id("major 00/fool", None)).unwrap();
    block_on(c.location_search("made-up town", Some("3"), None)).unwrap();
    let seen = mock.seen();
    assert_eq!(
        seen[0].url,
        "https://mock.invalid/v1/tarot/cards/major%2000%2Ffool"
    );
    assert_eq!(seen[0].body, None);
    assert_eq!(
        seen[1].url,
        "https://mock.invalid/v1/location/search?q=made-up%20town&limit=3"
    );
}

#[test]
fn an_error_carries_the_code_and_the_request_id() {
    let mock = Mock::new(
        422,
        json!({"error": {"code": "INVALID_DATE", "message": "bad date"}}),
    );
    let c = Client::new(KEY, &mock).unwrap();
    match block_on(c.birth_chart(&json!({}))) {
        Err(e @ Error::Api { .. }) => {
            let text = e.to_string();
            let Error::Api {
                status,
                code,
                request_id,
                ..
            } = e
            else {
                unreachable!()
            };
            assert_eq!(
                (status, code.as_deref(), request_id.as_deref()),
                (422, Some("INVALID_DATE"), Some("req-1"))
            );
            assert!(!text.contains(KEY));
        }
        other => panic!("expected an API error, got {other:?}"),
    }
    assert!(!format!("{c:?}").contains(KEY));
    assert!(mock.seen()[0]
        .url
        .starts_with("https://api.ganakix.com/v1/birth-chart"));
    assert!(Client::new("", &mock).is_err());
}
