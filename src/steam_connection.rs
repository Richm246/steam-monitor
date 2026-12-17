// SPDX-License-Identifier: MPL-2.0

use serde_json::{Value, json};
use std::net::TcpStream;
use std::time::{Duration, Instant};
use tungstenite::Message;

const ENDPOINT: &str = "http://127.0.0.1:8080/json";

pub fn query(expression: &str) -> Option<Value> {
    let http = reqwest::blocking::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(2))
        .timeout(Duration::from_secs(3))
        .build()
        .ok()?;

    let response = http
        .get(ENDPOINT)
        .send()
        .ok()?
        .error_for_status()
        .ok()?
        .bytes()
        .ok()?;

    let pages: Value = serde_json::from_slice(&response).ok()?;

    let page = pages
        .as_array()?
        .iter()
        .find(|page| page["title"].as_str() == Some("SharedJSContext"))?;

    let address = page["webSocketDebuggerUrl"].as_str()?;
    let url = reqwest::Url::parse(address).ok()?;

    // Only communicate with the local Steam debugger.
    if url.scheme() != "ws"
        || !matches!(url.host_str(), Some("127.0.0.1" | "localhost"))
        || url.port() != Some(8080)
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }

    let socket =
        TcpStream::connect_timeout(&"127.0.0.1:8080".parse().ok()?, Duration::from_secs(2)).ok()?;

    socket.set_read_timeout(Some(Duration::from_secs(5))).ok()?;

    socket
        .set_write_timeout(Some(Duration::from_secs(3)))
        .ok()?;

    let (mut ws, _) = tungstenite::client::client(address, socket).ok()?;

    let request = json!({
        "id": 1,
        "method": "Runtime.evaluate",
        "params": {
            "expression": expression,
            "awaitPromise": true,
            "returnByValue": true
        }
    });

    ws.send(Message::Text(request.to_string().into())).ok()?;

    let deadline = Instant::now() + Duration::from_secs(8);

    while Instant::now() < deadline {
        let message = ws.read().ok()?;

        if message.is_close() {
            return None;
        }

        if !message.is_text() {
            continue;
        }

        let response: Value = serde_json::from_str(message.to_text().ok()?).ok()?;

        if response["id"].as_u64() != Some(1) {
            continue;
        }

        let result = response["result"]["result"]["value"]
            .as_str()
            .and_then(|value| serde_json::from_str(value).ok());

        let _ = ws.close(None);

        return result;
    }

    None
}

pub fn overview() -> Option<Value> {
    let data = query(include_str!("steam_overview.js"))?;

    if data["overview"]["remote_client_id"].as_str() != Some("0") {
        return None;
    }

    Some(data)
}

pub fn set_enabled(enabled: bool) -> bool {
    let expression =
        include_str!("steam_control.js").replace("ENABLED", if enabled { "true" } else { "false" });

    query(&expression)
        .and_then(|data| data["confirmed"].as_bool())
        .unwrap_or(false)
}
