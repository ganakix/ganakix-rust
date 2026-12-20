//! Live smoke test: one `/birth-chart` call. Needs `GANAKIX_API_KEY`;
//! `GANAKIX_BASE_URL` is optional. Never prints the key.
//!
//! ```sh
//! cargo run --example smoke
//! ```
//!
//! The client works with any HTTP library. This example sends through the
//! `curl` command (7.84 or later), so it needs no crate beyond the client's
//! own. The key goes to curl on its standard input, never on its command line.

use std::future::Future;
use std::io::Write;
use std::pin::pin;
use std::process::{Command, Stdio};
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

use ganakix::{Client, Error, Reply, Transport};
use serde_json::json;

/// Sends one request through the `curl` command.
struct Curl;

/// A value in curl's config format: double quotes, `\\` and `\"` escaped.
fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

impl Transport for Curl {
    async fn send(
        &self,
        method: &str,
        url: &str,
        headers: &[(&str, String)],
        body: Option<&str>,
    ) -> Result<Reply, String> {
        let mut config = String::from("silent\nshow-error\nmax-time = 60\n");
        config.push_str(&format!(
            "request = {}\nurl = {}\n",
            quoted(method),
            quoted(url)
        ));
        for (name, value) in headers {
            config.push_str(&format!(
                "header = {}\n",
                quoted(&format!("{name}: {value}"))
            ));
        }
        if let Some(body) = body {
            config.push_str(&format!("data-binary = {}\n", quoted(body)));
        }
        // After the body: a new line, the status and the x-request-id header.
        config.push_str("write-out = \"\\n%{http_code} %header{x-request-id}\"\n");

        let mut child = Command::new("curl")
            .args(["--config", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("cannot start curl: {e}"))?;
        child
            .stdin
            .take()
            .ok_or("no stdin")?
            .write_all(config.as_bytes())
            .map_err(|e| e.to_string())?;
        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let (body, tail) = text.rsplit_once('\n').ok_or("no status from curl")?;
        let (status, request_id) = tail.split_once(' ').unwrap_or((tail, ""));
        Ok(Reply {
            status: status
                .trim()
                .parse()
                .map_err(|_| format!("bad status {status:?}"))?,
            request_id: Some(request_id.trim().to_string()).filter(|id| !id.is_empty()),
            body: body.to_string(),
        })
    }
}

/// Runs a future that never waits (the curl call blocks until it is done).
fn block_on<F: Future>(f: F) -> F::Output {
    fn noop(_: *const ()) {}
    fn clone(p: *const ()) -> RawWaker {
        RawWaker::new(p, &VTABLE)
    }
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    // SAFETY: the vtable's functions do nothing and never read the pointer.
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut cx = Context::from_waker(&waker);
    let mut f = pin!(f);
    loop {
        if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

async fn run() -> i32 {
    let key = std::env::var("GANAKIX_API_KEY").unwrap_or_default();
    if key.is_empty() {
        eprintln!("Set GANAKIX_API_KEY (and GANAKIX_BASE_URL for another server).");
        return 2;
    }
    let client = match Client::new(key, Curl) {
        Ok(client) => client,
        Err(e) => {
            println!("failed: {e}");
            return 1;
        }
    };
    let client = match std::env::var("GANAKIX_BASE_URL") {
        Ok(base) if !base.is_empty() => client.with_base_url(base),
        _ => client,
    };
    // A made-up chart, not a real person's birth details.
    let chart = json!({
        "datetime_utc": "1992-08-14T09:30:00Z",
        "latitude": 40.7128,
        "longitude": -74.006,
        "timezone": "America/New_York"
    });
    match client.birth_chart(&chart).await {
        Ok(reply) => {
            if reply["success"] != json!(true) || reply["data"].is_null() {
                println!("failed: the reply has no data");
                return 1;
            }
            let fields = reply["data"].as_object().map_or(0, |data| data.len());
            println!(
                "ok: request_id={} version={} data fields={fields}",
                reply["request_id"].as_str().unwrap_or(""),
                reply["version"].as_str().unwrap_or("")
            );
            0
        }
        Err(Error::Api {
            status,
            code,
            request_id,
            ..
        }) => {
            println!(
                "failed: status={status} code={} request_id={}",
                code.unwrap_or_default(),
                request_id.unwrap_or_default()
            );
            1
        }
        Err(e) => {
            println!("failed: {e}");
            1
        }
    }
}

fn main() {
    std::process::exit(block_on(run()));
}
