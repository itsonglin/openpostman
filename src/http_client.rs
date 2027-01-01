use crate::models::{BodyType, RequestSnapshot, ResponseData};
use percent_encoding::{utf8_percent_encode, AsciiSet, CONTROLS};
use std::io::Read;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const FORM_ENCODE_SET: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'&')
    .add(b'+')
    .add(b'=')
    .add(b'?');

pub struct HttpOutcome {
    pub tab_id: u64,
    pub snapshot: RequestSnapshot,
    pub timestamp: i64,
    pub response: Option<ResponseData>,
    pub error: Option<String>,
}

fn normalize_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("http://{}", trimmed)
    }
}

fn has_content_type(headers: &[crate::models::KeyValueRow]) -> bool {
    headers
        .iter()
        .any(|h| h.enabled && h.key.trim().eq_ignore_ascii_case("content-type"))
}

fn encode_form_value(value: &str) -> String {
    utf8_percent_encode(value, FORM_ENCODE_SET).to_string()
}

fn build_body(snapshot: &RequestSnapshot) -> (Vec<u8>, Option<String>) {
    match snapshot.body_type {
        BodyType::None => (Vec::new(), None),
        BodyType::Binary => match snapshot
            .binary_file
            .as_deref()
            .and_then(|p| std::fs::read(p).ok())
        {
            Some(bytes) => {
                let ext = snapshot
                    .binary_file
                    .as_deref()
                    .and_then(|p| std::path::Path::new(p).extension())
                    .and_then(|e| e.to_str())
                    .unwrap_or("");
                let mime = match ext.to_ascii_lowercase().as_str() {
                    "pdf" => "application/pdf",
                    "png" => "image/png",
                    "jpg" | "jpeg" => "image/jpeg",
                    "gif" => "image/gif",
                    "json" => "application/json",
                    "txt" => "text/plain",
                    "xml" => "application/xml",
                    _ => "application/octet-stream",
                };
                (bytes, Some(mime.to_string()))
            }
            None => (Vec::new(), None),
        },
        BodyType::Raw => (
            snapshot.raw_body.as_bytes().to_vec(),
            Some(snapshot.raw_type.mime().to_string()),
        ),
        BodyType::UrlEncoded => {
            let pairs: Vec<String> = snapshot
                .urlencoded_rows
                .iter()
                .filter(|r| r.enabled && !r.key.trim().is_empty())
                .map(|r| {
                    format!(
                        "{}={}",
                        encode_form_value(r.key.trim()),
                        encode_form_value(&r.value)
                    )
                })
                .collect();
            (
                pairs.join("&").into_bytes(),
                Some("application/x-www-form-urlencoded".to_string()),
            )
        }
        BodyType::FormData => {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let boundary = format!("----OpenPostmanBoundary{}", nonce);
            let mut body = Vec::new();
            for row in snapshot
                .form_rows
                .iter()
                .filter(|r| r.enabled && !r.key.trim().is_empty())
            {
                body.extend_from_slice(format!("--{}\r\n", boundary).as_bytes());
                body.extend_from_slice(
                    format!(
                        "Content-Disposition: form-data; name=\"{}\"\r\n\r\n",
                        row.key.trim().replace('"', "\\\"")
                    )
                    .as_bytes(),
                );
                body.extend_from_slice(row.value.as_bytes());
                body.extend_from_slice(b"\r\n");
            }
            body.extend_from_slice(format!("--{}--\r\n", boundary).as_bytes());
            (
                body,
                Some(format!("multipart/form-data; boundary={}", boundary)),
            )
        }
    }
}

pub fn execute(snapshot: &RequestSnapshot, tab_id: u64) -> HttpOutcome {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);

    let url = normalize_url(&snapshot.url);
    if url.is_empty() {
        return HttpOutcome {
            tab_id,
            snapshot: snapshot.clone(),
            timestamp,
            response: None,
            error: Some("Enter a request URL before sending".to_string()),
        };
    }

    let (body, default_content_type) = build_body(snapshot);
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(60))
        .redirects(5)
        .build();

    let mut request = agent.request(snapshot.method.as_str(), &url);
    let user_set_content_type = has_content_type(&snapshot.headers);
    for row in &snapshot.headers {
        if row.enabled && !row.key.trim().is_empty() {
            request = request.set(row.key.trim(), row.value.trim());
        }
    }
    if !user_set_content_type {
        if let Some(ct) = default_content_type {
            request = request.set("Content-Type", &ct);
        }
    }

    let started = Instant::now();
    let result = request.send_bytes(&body);
    let elapsed_ms = started.elapsed().as_millis() as u64;

    let response = match result {
        Ok(resp) | Err(ureq::Error::Status(_, resp)) => Some(resp),
        Err(ureq::Error::Transport(err)) => {
            return HttpOutcome {
                tab_id,
                snapshot: snapshot.clone(),
                timestamp,
                response: None,
                error: Some(err.to_string()),
            }
        }
    };

    let mut resp = response.unwrap();
    let status = resp.status();
    let status_text = resp.status_text().to_string();
    let content_type = resp
        .header("Content-Type")
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    let headers: Vec<(String, String)> = resp
        .headers_names()
        .into_iter()
        .map(|name| {
            let value = resp.header(&name).unwrap_or("").to_string();
            (name, value)
        })
        .collect();

    let mut bytes = Vec::new();
    if let Err(err) = resp.into_reader().read_to_end(&mut bytes) {
        return HttpOutcome {
            tab_id,
            snapshot: snapshot.clone(),
            timestamp,
            response: None,
            error: Some(format!("Failed to read response: {}", err)),
        };
    }

    HttpOutcome {
        tab_id,
        snapshot: snapshot.clone(),
        timestamp,
        response: Some(ResponseData {
            status,
            status_text,
            body: bytes,
            headers,
            elapsed_ms,
            content_type,
        }),
        error: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{BodyType, KeyValueRow, Method, RawType, RequestSnapshot};
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    fn start_echo_server(expected_requests: usize) -> (u16, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = thread::spawn(move || {
            for stream in listener.incoming().take(expected_requests) {
                let mut stream = stream.unwrap();
                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                let mut raw = Vec::new();
                let mut chunk = [0u8; 4096];
                let mut header_end = None;
                let mut content_len = 0usize;
                loop {
                    let n = match stream.read(&mut chunk) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => n,
                    };
                    raw.extend_from_slice(&chunk[..n]);
                    if header_end.is_none() {
                        if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                            header_end = Some(pos + 4);
                            let head = String::from_utf8_lossy(&raw[..pos]).to_string();
                            for line in head.lines() {
                                if let Some(v) = line.strip_prefix("Content-Length:").or_else(|| line.strip_prefix("content-length:")) {
                                    content_len = v.trim().parse().unwrap_or(0);
                                }
                            }
                        }
                    }
                    if let Some(end) = header_end {
                        if raw.len() >= end + content_len {
                            break;
                        }
                    }
                }
                let req = String::from_utf8_lossy(&raw).to_string();
                let mut parts = req.split("\r\n\r\n");
                let head = parts.next().unwrap_or("");
                let body = parts.next().unwrap_or("");
                let first_line = head.lines().next().unwrap_or("");
                let mut method = "";
                let mut path = "";
                for (i, token) in first_line.split_whitespace().enumerate() {
                    if i == 0 {
                        method = token;
                    } else if i == 1 {
                        path = token;
                    }
                }
                let ct = head
                    .lines()
                    .find(|l| l.to_lowercase().starts_with("content-type:"))
                    .unwrap_or("");
                let custom = head
                    .lines()
                    .find(|l| l.to_lowercase().starts_with("x-open-postman:"))
                    .unwrap_or("");
                let response_body = format!(
                    "{{\"method\":\"{}\",\"path\":\"{}\",\"body\":{},\"contentType\":\"{}\",\"custom\":\"{}\"}}",
                    method,
                    path,
                    serde_json::to_string(body).unwrap(),
                    ct.trim(),
                    custom.trim()
                );
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nX-Test: 1\r\nConnection: close\r\n\r\n{}",
                    response_body.len(),
                    response_body
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        (port, handle)
    }

    fn snapshot(method: Method, url: String, body_type: BodyType, raw: &str) -> RequestSnapshot {
        RequestSnapshot {
            method,
            url,
            params: Vec::new(),
            headers: vec![KeyValueRow {
                enabled: true,
                key: "X-Open-Postman".into(),
                value: "hello".into(),
                description: String::new(),
            }],
            body_type,
            raw_type: RawType::Json,
            raw_body: raw.into(),
            binary_file: None,
            form_rows: vec![KeyValueRow {
                enabled: true,
                key: "a".into(),
                value: "1 2".into(),
                description: String::new(),
            }],
            urlencoded_rows: vec![KeyValueRow {
                enabled: true,
                key: "a".into(),
                value: "1 2".into(),
                description: String::new(),
            }],
            auth_type: Default::default(),
            auth_token: String::new(),
            auth_username: String::new(),
            auth_password: String::new(),
        }
    }

    #[test]
    fn execute_all_methods_with_raw_body() {
        let (port, handle) = start_echo_server(4);
        for method in [Method::GET, Method::POST, Method::PUT, Method::DELETE] {
            let url = format!("http://127.0.0.1:{}/rfid/devices", port);
            let outcome = execute(
                &snapshot(method, url, BodyType::Raw, "{\"id\":1}"),
                1,
            );
            assert!(outcome.error.is_none(), "error: {:?}", outcome.error);
            let resp = outcome.response.unwrap();
            assert_eq!(resp.status, 200);
            let json: serde_json::Value = serde_json::from_str(&resp.body_text()).unwrap();
            assert_eq!(json["method"], method.as_str());
            assert_eq!(json["path"], "/rfid/devices");
            assert_eq!(json["body"], "{\"id\":1}");
            assert!(json["contentType"]
                .as_str()
                .unwrap()
                .contains("application/json"));
            assert_eq!(json["custom"], "X-Open-Postman: hello");
        }
        handle.join().unwrap();
    }

    #[test]
    fn execute_form_and_urlencoded() {
        let (port, handle) = start_echo_server(2);
        for body_type in [BodyType::FormData, BodyType::UrlEncoded] {
            let outcome = execute(
                &snapshot(
                    Method::POST,
                    format!("http://127.0.0.1:{}/submit", port),
                    body_type,
                    "",
                ),
                1,
            );
            assert!(outcome.error.is_none());
            let resp = outcome.response.unwrap();
            let json: serde_json::Value = serde_json::from_str(&resp.body_text()).unwrap();
            assert!(json["body"].as_str().unwrap().contains("a"));
            assert!(json["contentType"].as_str().unwrap().contains(match body_type {
                BodyType::FormData => "multipart/form-data",
                _ => "application/x-www-form-urlencoded",
            }));
        }
        handle.join().unwrap();
    }

    #[test]
    fn empty_url_returns_error() {
        let outcome = execute(&snapshot(Method::GET, "  ".into(), BodyType::None, ""), 1);
        assert!(outcome.error.is_some());
    }
}
