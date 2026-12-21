# ganakix (Rust)

A thin async client for the Ganakix astrology API: one method per route. It
builds each call and reads each reply; the HTTP is yours, through the async
`Transport` trait, so the crate depends on `serde_json` only and works with
any async HTTP library and runtime (Rust 1.75+).

> Preview release, version 0.1.0.

## Install

From crates.io ([ganakix](https://crates.io/crates/ganakix)), with `serde_json`:

```sh
cargo add ganakix
cargo add serde_json
```

Or from GitHub:

```sh
cargo add ganakix --git https://github.com/ganakix/ganakix-rust
cargo add serde_json
```

## Quickstart

```rust
use ganakix::{Client, Error, Reply, Transport};
use serde_json::json;

struct MyHttp; // wrap your HTTP library here

impl Transport for MyHttp {
    async fn send(&self, method: &str, url: &str, headers: &[(&str, String)], body: Option<&str>) -> Result<Reply, String> {
        // Send the request with your library; return the status, the
        // x-request-id header and the body text.
        todo!()
    }
}

async fn run() -> Result<(), Error> {
    let ganakix = Client::new(std::env::var("GANAKIX_API_KEY").unwrap(), MyHttp)?;
    let reply = ganakix.panchanga(&json!({
        "datetime_utc": "2024-06-15T04:00:00Z",
        "latitude": 51.5074,
        "longitude": -0.1278,
        "timezone": "Europe/London"
    })).await?;
    println!("{}", reply["data"]);
    Ok(())
}
```

POST routes take the body as a `serde_json::Value`; GET routes take their
path and query parameters as `&str` (optional ones as `Option<&str>`). Any
reply outside 2xx is `Error::Api` with the status, the API's code and message,
and the request id. `Client::call` reaches any route with a request id.

## Live smoke test

One live `/birth-chart` call with a made-up chart, to check a key and a server. It needs `GANAKIX_API_KEY`; `GANAKIX_BASE_URL` is optional (the default is `https://api.ganakix.com/v1`). It prints the request id and exits 0 on success, 1 on an error reply, 2 without a key. It never prints the key. This example sends through the `curl` command, so the crate itself stays free of any HTTP library.

```sh
GANAKIX_API_KEY=... cargo run --example smoke
```

## Develop

```sh
cargo test
```
