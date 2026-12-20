//! A thin client for the Ganakix astrology API: one method per route.
//!
//! The client builds each call (the URL, the key in the `Authorization`
//! header, the JSON body) and reads each reply; the HTTP itself is yours,
//! through the async [`Transport`] trait, so the crate depends on
//! `serde_json` only and fits any async HTTP library and runtime.
//!
//! ```no_run
//! # use ganakix::{Client, Reply, Transport};
//! struct MyHttp;
//! impl Transport for MyHttp {
//!     async fn send(&self, method: &str, url: &str, headers: &[(&str, String)], body: Option<&str>) -> Result<Reply, String> {
//!         unimplemented!("call your HTTP library here")
//!     }
//! }
//! # async fn run() -> Result<(), ganakix::Error> {
//! let ganakix = Client::new(std::env::var("GANAKIX_API_KEY").unwrap(), MyHttp)?;
//! let reply = ganakix.panchanga(&serde_json::json!({
//!     "datetime_utc": "2024-06-15T04:00:00Z", "latitude": 51.5074, "longitude": -0.1278
//! })).await?;
//! # Ok(()) }
//! ```

use std::fmt;
use std::future::Future;

use serde_json::Value;

// Generated: the generator, not rustfmt, sets its layout.
#[rustfmt::skip]
mod operations;

/// The API's address.
pub const DEFAULT_BASE_URL: &str = "https://api.ganakix.com/v1";
/// This client's version.
pub const VERSION: &str = "0.1.0";

/// What a transport returns: the status, the `x-request-id` header if any, and the body text.
#[derive(Debug, Clone)]
pub struct Reply {
    pub status: u16,
    pub request_id: Option<String>,
    pub body: String,
}

/// Your HTTP library: send one request and return the reply.
pub trait Transport {
    /// `headers` are lower-case names. An `Err` is a transport failure (no reply at all).
    fn send(
        &self,
        method: &str,
        url: &str,
        headers: &[(&str, String)],
        body: Option<&str>,
    ) -> impl Future<Output = Result<Reply, String>> + Send;
}

/// A call that failed.
#[derive(Debug)]
pub enum Error {
    /// A reply outside 2xx: the status, the API's error code and message when it sent them, and the body.
    Api {
        status: u16,
        code: Option<String>,
        message: Option<String>,
        request_id: Option<String>,
        body: Value,
    },
    /// The transport failed, or a path parameter was empty.
    Request(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Api {
                status,
                code,
                message,
                ..
            } => {
                write!(f, "ganakix: {status}")?;
                if let Some(c) = code {
                    write!(f, " {c}")?;
                }
                if let Some(m) = message {
                    write!(f, ": {m}")?;
                }
                Ok(())
            }
            Error::Request(m) => write!(f, "ganakix: {m}"),
        }
    }
}

impl std::error::Error for Error {}

/// The client: one method per route (see `operations.rs`).
pub struct Client<T: Transport> {
    api_key: String,
    base_url: String,
    transport: T,
}

impl<T: Transport> fmt::Debug for Client<T> {
    /// Never shows the key.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Fills the path parameters and appends the set query values, in the given order.
pub fn build_url(
    base_url: &str,
    path: &str,
    path_params: &[(&str, &str)],
    query: &[(&str, Option<&str>)],
) -> Result<String, Error> {
    let mut filled = String::new();
    let mut rest = path;
    while let Some(open) = rest.find('{') {
        let close = rest[open..]
            .find('}')
            .map(|c| open + c)
            .ok_or_else(|| Error::Request("bad path".into()))?;
        let name = &rest[open + 1..close];
        let value = path_params
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| *v)
            .unwrap_or("");
        if value.is_empty() {
            return Err(Error::Request(format!("missing path parameter {name}")));
        }
        filled.push_str(&rest[..open]);
        filled.push_str(&encode(value));
        rest = &rest[close + 1..];
    }
    filled.push_str(rest);
    let pairs: Vec<String> = query
        .iter()
        .filter_map(|(k, v)| v.map(|v| format!("{}={}", encode(k), encode(v))))
        .collect();
    let mut url = format!("{}{}", base_url.trim_end_matches('/'), filled);
    if !pairs.is_empty() {
        url.push('?');
        url.push_str(&pairs.join("&"));
    }
    Ok(url)
}

impl<T: Transport + Sync> Client<T> {
    /// A client for the key, calling [`DEFAULT_BASE_URL`]. The key is never printed.
    pub fn new(api_key: impl Into<String>, transport: T) -> Result<Self, Error> {
        let api_key = api_key.into();
        if api_key.is_empty() {
            return Err(Error::Request("api_key is required".into()));
        }
        Ok(Client {
            api_key,
            base_url: DEFAULT_BASE_URL.into(),
            transport,
        })
    }

    /// Calls another address (a test server, a proxy).
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// One call to any route, for when a request id is wanted (`x-request-id`).
    pub async fn call(
        &self,
        method: &str,
        path: &str,
        path_params: &[(&str, &str)],
        query: &[(&str, Option<&str>)],
        body: Option<&Value>,
        request_id: Option<&str>,
    ) -> Result<Value, Error> {
        let url = build_url(&self.base_url, path, path_params, query)?;
        let mut headers = vec![
            ("authorization", format!("Bearer {}", self.api_key)),
            ("accept", "application/json".to_string()),
            ("user-agent", format!("ganakix-rust/{VERSION}")),
        ];
        let json = body.map(Value::to_string);
        if json.is_some() {
            headers.push(("content-type", "application/json".to_string()));
        }
        if let Some(id) = request_id {
            headers.push(("x-request-id", id.to_string()));
        }
        let reply = self
            .transport
            .send(method, &url, &headers, json.as_deref())
            .await
            .map_err(Error::Request)?;
        let parsed: Value = if reply.body.is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&reply.body).unwrap_or(Value::String(reply.body.clone()))
        };
        if !(200..=299).contains(&reply.status) {
            let field = |name: &str| {
                parsed
                    .get("error")
                    .and_then(|e| e.get(name))
                    .and_then(Value::as_str)
                    .map(str::to_string)
            };
            return Err(Error::Api {
                status: reply.status,
                code: field("code"),
                message: field("message"),
                request_id: reply.request_id,
                body: parsed,
            });
        }
        Ok(parsed)
    }
}
