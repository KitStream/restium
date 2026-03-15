use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write;

const SENSITIVE_KEYS: &[&str] = &[
    "authorization",
    "token",
    "password",
    "api_key",
    "client_secret",
    "access_token",
    "refresh_token",
    "bearer",
    "credential",
    "secret",
];

const REDACTED: &str = "[REDACTED]";

pub struct Logger {
    json: bool,
}

impl Logger {
    pub fn new(json: bool) -> Self {
        Self { json }
    }

    pub fn info(&self, message: &str, kvs: &[(&str, &str)]) {
        self.log("info", message, kvs);
    }

    pub fn warn(&self, message: &str, kvs: &[(&str, &str)]) {
        self.log("warn", message, kvs);
    }

    pub fn error(&self, message: &str, kvs: &[(&str, &str)]) {
        self.log("error", message, kvs);
    }

    /// Format a log line without writing it. Exposed for integration testing only.
    #[doc(hidden)]
    pub fn format_line(&self, level: &str, message: &str, kvs: &[(&str, &str)]) -> String {
        if self.json {
            self.format_json(level, message, kvs)
        } else {
            self.format_text(level, message, kvs)
        }
    }

    fn log(&self, level: &str, message: &str, kvs: &[(&str, &str)]) {
        let line = self.format_line(level, message, kvs);
        let _ = writeln!(std::io::stderr(), "{line}");
    }

    fn format_text(&self, level: &str, message: &str, kvs: &[(&str, &str)]) -> String {
        let level_upper = level.to_uppercase();
        let mut out = format!("[{level_upper}] {message}");
        for &(key, value) in kvs {
            let redacted_value = redact_value(key, value);
            let _ = write!(out, " {key}={redacted_value}");
        }
        out
    }

    fn format_json(&self, level: &str, message: &str, kvs: &[(&str, &str)]) -> String {
        let mut map = BTreeMap::new();
        map.insert(
            "level".to_string(),
            serde_json::Value::String(level.to_string()),
        );
        map.insert(
            "message".to_string(),
            serde_json::Value::String(message.to_string()),
        );
        for &(key, value) in kvs {
            let redacted_value = redact_value(key, value);
            map.insert(key.to_string(), serde_json::Value::String(redacted_value));
        }
        // Note: BTreeMap<String, serde_json::Value::String> serialization is infallible.
        serde_json::to_string(&map)
            .expect("BTreeMap<String, Value::String> serialization is infallible")
    }
}

fn is_sensitive_key(key: &str) -> bool {
    let lower = key.to_lowercase();
    SENSITIVE_KEYS.iter().any(|s| lower.contains(s))
}

fn redact_value(key: &str, value: &str) -> String {
    if is_sensitive_key(key) {
        REDACTED.to_string()
    } else {
        value.to_string()
    }
}

/// Redact sensitive query parameters from a URL.
///
/// Parameters whose keys contain a sensitive pattern have their values
/// replaced with `[REDACTED]`. Non-sensitive parameters and URLs without
/// query strings are returned unchanged.
pub fn redact_url(url: &str) -> String {
    let Some((base, query)) = url.split_once('?') else {
        return url.to_string();
    };

    let redacted_params: Vec<String> = query
        .split('&')
        .map(|param| {
            if let Some((key, _value)) = param.split_once('=') {
                if is_sensitive_key(key) {
                    format!("{key}={REDACTED}")
                } else {
                    param.to_string()
                }
            } else {
                param.to_string()
            }
        })
        .collect();

    format!("{base}?{}", redacted_params.join("&"))
}
