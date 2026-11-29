use std::io;
use std::process::Stdio;
use std::time::{Duration, Instant};

use anyharness_contract::v1::mcp_servers::{
    McpServerConfig, McpServerCredential, McpServerProbeFailureCode, McpServerProbeResult,
    McpServerTransport,
};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, ACCEPT, CONTENT_TYPE};
use reqwest::{Client, Url};
use serde_json::{json, Value};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, Command};

use super::admission::admit_create;
use super::manager::unseal_credentials;
use super::store::McpServerStore;
use crate::domains::sessions::mcp_bindings::crypto::SessionDataCipher;
use crate::persistence::Db;

const PROBE_TIMEOUT: Duration = Duration::from_secs(12);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(4);
const MAX_RESPONSE_BYTES: usize = 1_048_576;
const MAX_LINE_BYTES: usize = MAX_RESPONSE_BYTES;
const PROTOCOL_VERSION: &str = "2025-06-18";

type Outcome = (bool, Option<usize>, Option<McpServerProbeFailureCode>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeError {
    UnknownServer,
    MissingDataKey,
    InvalidRecord,
}

/// Runs a bounded connection probe against a saved MCP row. Resolution and
/// decryption happen here so the renderer only ever sends an id and only ever
/// receives a redacted result.
pub struct McpServerProbeService {
    store: McpServerStore,
    cipher: Option<SessionDataCipher>,
}

impl McpServerProbeService {
    pub fn new(db: Db, cipher: Option<SessionDataCipher>) -> Self {
        Self {
            store: McpServerStore(db),
            cipher,
        }
    }

    pub async fn probe(&self, id: &str) -> Result<McpServerProbeResult, ProbeError> {
        let started = Instant::now();
        let (transport, config) = self.resolve(id)?;
        let outcome = match tokio::time::timeout(PROBE_TIMEOUT, async {
            match config {
                McpServerConfig::Stdio { command, args, env } => {
                    probe_stdio(command, args, env).await
                }
                McpServerConfig::Http { url, headers } => probe_http(url, headers).await,
            }
        })
        .await
        {
            Ok(outcome) => outcome,
            Err(_) => (false, None, Some(McpServerProbeFailureCode::Timeout)),
        };
        let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let (ok, tool_count, failure_code) = outcome;
        let result = McpServerProbeResult {
            ok,
            transport,
            tool_count,
            duration_ms,
            failure_code,
        };
        tracing::info!(
            event = "mcp_server.probe",
            ok = result.ok,
            transport = ?result.transport,
            failure_code = ?result.failure_code,
            tool_count = result.tool_count,
            "MCP server connection probe completed"
        );
        Ok(result)
    }

    fn resolve(&self, id: &str) -> Result<(McpServerTransport, McpServerConfig), ProbeError> {
        let record = self
            .store
            .list()
            .map_err(|_| ProbeError::InvalidRecord)?
            .into_iter()
            .find(|record| record.id == id)
            .ok_or(ProbeError::UnknownServer)?;

        let config = match record.transport {
            McpServerTransport::Stdio => {
                let command = record
                    .stdio_command
                    .clone()
                    .ok_or(ProbeError::InvalidRecord)?;
                let env = match record.env_sealed.as_deref() {
                    Some(sealed) => {
                        let cipher = self.cipher.as_ref().ok_or(ProbeError::MissingDataKey)?;
                        unseal_credentials(cipher, sealed).map_err(|_| ProbeError::InvalidRecord)?
                    }
                    None => Vec::new(),
                };
                McpServerConfig::Stdio {
                    command,
                    args: record.stdio_args.clone(),
                    env,
                }
            }
            McpServerTransport::Http => {
                let url = record.url.clone().ok_or(ProbeError::InvalidRecord)?;
                let headers = match record.headers_sealed.as_deref() {
                    Some(sealed) => {
                        let cipher = self.cipher.as_ref().ok_or(ProbeError::MissingDataKey)?;
                        unseal_credentials(cipher, sealed).map_err(|_| ProbeError::InvalidRecord)?
                    }
                    None => Vec::new(),
                };
                McpServerConfig::Http { url, headers }
            }
        };

        // Durable state is still untrusted input: re-run the same bounds that
        // admitted the row before using its command, URL, or credentials.
        admit_create(&record.server_name, record.description.as_deref(), &config)
            .map_err(|_| ProbeError::InvalidRecord)?;
        Ok((record.transport, config))
    }
}

fn failure(code: McpServerProbeFailureCode) -> Outcome {
    (false, None, Some(code))
}

fn initialize_request(id: u64) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "initialize",
        "params": {
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": {},
            "clientInfo": { "name": "anyharness-connection-test", "version": "1" }
        }
    })
}

fn initialized_notification() -> Value {
    json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized",
        "params": {}
    })
}

fn tools_list_request(id: u64) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "tools/list",
        "params": {}
    })
}

async fn write_json_line(stdin: &mut ChildStdin, value: &Value) -> io::Result<()> {
    let mut line = serde_json::to_string(value)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    line.push('\n');
    stdin.write_all(line.as_bytes()).await?;
    stdin.flush().await
}

async fn read_json_response<R>(reader: &mut Lines<R>, id: u64) -> Result<Option<Value>, ()>
where
    R: AsyncBufRead + Unpin,
{
    loop {
        let line = reader.next_line().await.map_err(|_| ())?.ok_or(())?;
        if line.len() > MAX_LINE_BYTES {
            return Err(());
        }
        let value: Value = serde_json::from_str(&line).map_err(|_| ())?;
        if value.get("id").and_then(Value::as_u64) == Some(id) {
            return Ok(Some(value));
        }
    }
}

async fn probe_stdio(command: String, args: Vec<String>, env: Vec<McpServerCredential>) -> Outcome {
    let mut child = match Command::new(&command)
        .args(&args)
        .envs(
            env.into_iter()
                .map(|credential| (credential.name, credential.value)),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
    {
        Ok(child) => child,
        Err(_) => return failure(McpServerProbeFailureCode::SpawnFailed),
    };

    let outcome = probe_stdio_child(&mut child).await;
    let _ = child.kill().await;
    outcome
}

async fn probe_stdio_child(child: &mut Child) -> Outcome {
    let Some(mut stdin) = child.stdin.take() else {
        return failure(McpServerProbeFailureCode::SpawnFailed);
    };
    let Some(stdout) = child.stdout.take() else {
        return failure(McpServerProbeFailureCode::SpawnFailed);
    };
    let mut reader = BufReader::new(stdout).lines();

    if write_json_line(&mut stdin, &initialize_request(1))
        .await
        .is_err()
    {
        return failure(McpServerProbeFailureCode::TransportError);
    }
    let initialized = match read_json_response(&mut reader, 1).await {
        Ok(Some(value)) if value.get("result").is_some() => value,
        Ok(_) => return failure(McpServerProbeFailureCode::InitializeFailed),
        Err(_) => return failure(McpServerProbeFailureCode::ProtocolError),
    };
    if initialized
        .get("result")
        .and_then(|result| result.get("protocolVersion"))
        .is_none()
    {
        return failure(McpServerProbeFailureCode::InitializeFailed);
    }

    if write_json_line(&mut stdin, &initialized_notification())
        .await
        .is_err()
    {
        return failure(McpServerProbeFailureCode::TransportError);
    }
    if write_json_line(&mut stdin, &tools_list_request(2))
        .await
        .is_err()
    {
        return failure(McpServerProbeFailureCode::TransportError);
    }
    let listed = match read_json_response(&mut reader, 2).await {
        Ok(Some(value)) => value,
        Ok(_) => return failure(McpServerProbeFailureCode::ToolsListFailed),
        Err(_) => return failure(McpServerProbeFailureCode::ProtocolError),
    };
    match listed
        .get("result")
        .and_then(|result| result.get("tools"))
        .and_then(Value::as_array)
    {
        Some(tools) => (true, Some(tools.len()), None),
        None => failure(McpServerProbeFailureCode::ToolsListFailed),
    }
}

async fn probe_http(url: String, headers: Vec<McpServerCredential>) -> Outcome {
    let Ok(url) = Url::parse(&url) else {
        return failure(McpServerProbeFailureCode::TransportError);
    };
    if !matches!(url.scheme(), "http" | "https") || url.username() != "" || url.password().is_some()
    {
        return failure(McpServerProbeFailureCode::TransportError);
    }
    let Ok(client) = Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(PROBE_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
    else {
        return failure(McpServerProbeFailureCode::TransportError);
    };
    let mut request_headers = HeaderMap::new();
    request_headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    request_headers.insert(
        ACCEPT,
        HeaderValue::from_static("application/json, text/event-stream"),
    );
    for credential in headers {
        let Ok(name) = HeaderName::from_bytes(credential.name.as_bytes()) else {
            return failure(McpServerProbeFailureCode::TransportError);
        };
        let Ok(value) = HeaderValue::from_str(&credential.value) else {
            return failure(McpServerProbeFailureCode::TransportError);
        };
        request_headers.insert(name, value);
    }

    let initialized = match post_json(
        &client,
        &url,
        &request_headers,
        None,
        &initialize_request(1),
    )
    .await
    {
        Ok(response) => response,
        Err(code) => return failure(code),
    };
    if extract_json_response(&initialized.body, 1)
        .and_then(|value| value.get("result").cloned())
        .is_none()
    {
        return failure(McpServerProbeFailureCode::InitializeFailed);
    }

    if let Err(code) = post_json(
        &client,
        &url,
        &request_headers,
        initialized.session_id.as_deref(),
        &initialized_notification(),
    )
    .await
    {
        return failure(code);
    }

    let listed = match post_json(
        &client,
        &url,
        &request_headers,
        initialized.session_id.as_deref(),
        &tools_list_request(2),
    )
    .await
    {
        Ok(response) => response,
        Err(code) => return failure(code),
    };
    match extract_json_response(&listed.body, 2)
        .and_then(|value| value.get("result").cloned())
        .and_then(|result| result.get("tools").cloned())
        .and_then(|tools| tools.as_array().map(|tools| tools.len()))
    {
        Some(tool_count) => (true, Some(tool_count), None),
        None => failure(McpServerProbeFailureCode::ToolsListFailed),
    }
}

struct HttpProbeResponse {
    body: String,
    session_id: Option<String>,
}

async fn post_json(
    client: &Client,
    url: &Url,
    headers: &HeaderMap,
    session_id: Option<&str>,
    body: &Value,
) -> Result<HttpProbeResponse, McpServerProbeFailureCode> {
    let mut request = client.post(url.clone()).headers(headers.clone()).json(body);
    if let Some(session_id) = session_id {
        request = request.header("mcp-session-id", session_id);
    }
    let mut response = request
        .send()
        .await
        .map_err(|_| McpServerProbeFailureCode::TransportError)?;
    if !response.status().is_success() {
        return Err(McpServerProbeFailureCode::TransportError);
    }
    let session_id = response
        .headers()
        .get("mcp-session-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let mut bytes = Vec::new();
    loop {
        let chunk = response
            .chunk()
            .await
            .map_err(|_| McpServerProbeFailureCode::TransportError)?;
        let Some(chunk) = chunk else { break };
        bytes.extend_from_slice(&chunk);
        if bytes.len() > MAX_RESPONSE_BYTES {
            return Err(McpServerProbeFailureCode::TransportError);
        }
    }
    let body = String::from_utf8(bytes).map_err(|_| McpServerProbeFailureCode::ProtocolError)?;
    Ok(HttpProbeResponse { body, session_id })
}

fn extract_json_response(body: &str, id: u64) -> Option<Value> {
    if let Ok(value) = serde_json::from_str::<Value>(body) {
        if value.get("id").and_then(Value::as_u64) == Some(id) {
            return Some(value);
        }
    }
    for line in body.lines() {
        let Some(data) = line.trim().strip_prefix("data:") else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<Value>(data.trim()) else {
            continue;
        };
        if value.get("id").and_then(Value::as_u64) == Some(id) {
            return Some(value);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_json_response_reads_json_and_sse_frames() {
        let json_body = r#"{"jsonrpc":"2.0","id":2,"result":{"tools":[]}}"#;
        assert!(extract_json_response(json_body, 2).is_some());

        let sse_body = concat!(
            "event: message\n",
            "data: {\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n",
            "\n",
            "data: {\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"tools\":[{}]}}\n"
        );
        let value = extract_json_response(sse_body, 2).expect("sse response");
        assert_eq!(
            value
                .get("result")
                .and_then(|result| result.get("tools"))
                .and_then(Value::as_array)
                .map(|tools| tools.len()),
            Some(1)
        );
    }

    #[tokio::test]
    async fn read_json_response_accepts_large_tool_list_line() {
        let tool_name = "x".repeat(120_000);
        let value = json!({
            "jsonrpc": "2.0",
            "id": 2,
            "result": { "tools": [{ "name": tool_name }] },
        });
        let mut line = serde_json::to_string(&value).expect("serialize response");
        line.push('\n');
        let mut reader = BufReader::new(line.as_bytes()).lines();

        let parsed = read_json_response(&mut reader, 2)
            .await
            .expect("large tools/list response");
        assert_eq!(
            parsed.expect("parsed")["result"]["tools"][0]["name"]
                .as_str()
                .map(str::len),
            Some(120_000)
        );
    }

    #[test]
    fn failure_is_redacted() {
        let outcome = failure(McpServerProbeFailureCode::TransportError);
        assert!(!outcome.0);
        assert_eq!(outcome.1, None);
        assert_eq!(outcome.2, Some(McpServerProbeFailureCode::TransportError));
    }
}
