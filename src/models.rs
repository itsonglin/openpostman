use egui::Color32;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Method {
    GET,
    POST,
    PUT,
    DELETE,
}

impl Method {
    pub const ALL: [Method; 4] = [Method::POST, Method::GET, Method::PUT, Method::DELETE];

    pub fn as_str(self) -> &'static str {
        match self {
            Method::GET => "GET",
            Method::POST => "POST",
            Method::PUT => "PUT",
            Method::DELETE => "DELETE",
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            // Postman method colors
            Method::GET => Color32::from_rgb(16, 158, 93),
            Method::POST => Color32::from_rgb(255, 108, 55),
            Method::PUT => Color32::from_rgb(255, 176, 0),
            Method::DELETE => Color32::from_rgb(239, 83, 80),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BodyType {
    None,
    FormData,
    UrlEncoded,
    Raw,
    Binary,
}

impl BodyType {
    pub fn label(self) -> &'static str {
        match self {
            BodyType::None => "none",
            BodyType::FormData => "form-data",
            BodyType::UrlEncoded => "x-www-form-urlencoded",
            BodyType::Raw => "raw",
            BodyType::Binary => "binary",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RawType {
    Json,
    Text,
    TextPlain,
    Javascript,
    Xml,
    XmlText,
    Html,
}

impl Default for RawType {
    fn default() -> Self {
        RawType::Json
    }
}

impl RawType {
    /// Dropdown order matches the reference: Text / Text (text/plain) /
    /// JSON / Javascript / XML (application/xml) / XML (text/xml) / HTML.
    pub const ALL: [RawType; 7] = [
        RawType::Text,
        RawType::TextPlain,
        RawType::Json,
        RawType::Javascript,
        RawType::Xml,
        RawType::XmlText,
        RawType::Html,
    ];

    pub fn label(self) -> &'static str {
        match self {
            RawType::Text => "Text",
            RawType::TextPlain => "Text (text/plain)",
            RawType::Json => "JSON (application/json)",
            RawType::Javascript => "Javascript (application/javascript)",
            RawType::Xml => "XML (application/xml)",
            RawType::XmlText => "XML (text/xml)",
            RawType::Html => "HTML (text/html)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            RawType::Text | RawType::TextPlain => "Text",
            RawType::Json => "JSON",
            RawType::Javascript => "Javascript",
            RawType::Xml | RawType::XmlText => "XML",
            RawType::Html => "HTML",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            RawType::Text | RawType::TextPlain => "text/plain",
            RawType::Json => "application/json",
            RawType::Javascript => "application/javascript",
            RawType::Xml | RawType::XmlText => "application/xml",
            RawType::Html => "text/html",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AuthType {
    #[default]
    NoAuth,
    BearerToken,
    BasicAuth,
}

impl AuthType {
    pub const ALL: [AuthType; 3] = [AuthType::NoAuth, AuthType::BearerToken, AuthType::BasicAuth];

    pub fn label(self) -> &'static str {
        match self {
            AuthType::NoAuth => "No Auth",
            AuthType::BearerToken => "Bearer Token",
            AuthType::BasicAuth => "Basic Auth",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KeyValueRow {
    pub enabled: bool,
    pub key: String,
    pub value: String,
    pub description: String,
}

impl KeyValueRow {
    pub fn empty() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseData {
    pub status: u16,
    pub status_text: String,
    pub body: Vec<u8>,
    pub headers: Vec<(String, String)>,
    pub elapsed_ms: u64,
    pub content_type: String,
}

impl ResponseData {
    pub fn body_text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    pub fn pretty_body(&self) -> String {
        let text = self.body_text();
        if self.content_type.to_lowercase().contains("json")
            || serde_json::from_str::<serde_json::Value>(&text).is_ok()
        {
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Ok(pretty) = serde_json::to_string_pretty(&value) {
                    return pretty;
                }
            }
        }
        text
    }

    pub fn status_color(&self) -> Color32 {
        if (200..300).contains(&self.status) {
            Color32::from_rgb(16, 158, 93)
        } else if (300..400).contains(&self.status) {
            Color32::from_rgb(235, 152, 24)
        } else {
            Color32::from_rgb(219, 68, 68)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestSnapshot {
    pub method: Method,
    pub url: String,
    #[serde(default)]
    pub params: Vec<KeyValueRow>,
    pub headers: Vec<KeyValueRow>,
    pub body_type: BodyType,
    pub raw_type: RawType,
    pub raw_body: String,
    #[serde(default)]
    pub binary_file: Option<String>,
    pub form_rows: Vec<KeyValueRow>,
    pub urlencoded_rows: Vec<KeyValueRow>,
    #[serde(default)]
    pub auth_type: AuthType,
    #[serde(default)]
    pub auth_token: String,
    #[serde(default)]
    pub auth_username: String,
    #[serde(default)]
    pub auth_password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: u64,
    pub timestamp: i64, // unix seconds
    pub request: RequestSnapshot,
    pub response: Option<ResponseData>,
    pub error: Option<String>,
}

pub fn history_file_path() -> std::path::PathBuf {
    let dir = std::env::var("APPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::env::current_dir().unwrap_or_default())
        .join("open_postman");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("history.json")
}

pub fn load_history() -> Vec<HistoryEntry> {
    let path = history_file_path();
    let data = match std::fs::read(&path) {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };
    serde_json::from_slice::<Vec<HistoryEntry>>(&data).unwrap_or_default()
}

pub fn save_history(history: &[HistoryEntry]) {
    let path = history_file_path();
    let trimmed = if history.len() > 500 {
        &history[..500]
    } else {
        history
    };
    if let Ok(json) = serde_json::to_vec(trimmed) {
        let _ = std::fs::write(path, json);
    }
}

pub fn format_date_group(timestamp: i64) -> String {
    use chrono::{Local, TimeZone};
    Local
        .timestamp_opt(timestamp, 0)
        .single()
        .map(|dt| dt.format("%B %-d").to_string())
        .unwrap_or_default()
}

pub fn format_size(bytes: usize) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}
