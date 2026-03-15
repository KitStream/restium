pub mod validation;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub use validation::validate_spec;

/// Top-level spec file structure.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SpecFile {
    #[serde(default)]
    pub global: GlobalConfig,
    #[serde(default)]
    pub resources: Vec<ResourceSpec>,
}

/// Global configuration that applies to all resources unless overridden.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GlobalConfig {
    pub base_url: Option<String>,
    pub default_headers: Option<HashMap<String, String>>,
    pub auth: Option<AuthConfig>,
    pub ca_bundle: Option<String>,
}

/// A single resource definition within the spec.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceSpec {
    pub name: String,
    pub endpoint: String,
    pub method: Option<String>,
    pub payload: Option<serde_json::Value>,
    pub headers: Option<HashMap<String, String>>,
    pub base_url: Option<String>,
    pub depends_on: Option<Vec<String>>,
    pub read_endpoint: Option<String>,
    pub outputs: Option<HashMap<String, String>>,
    pub action: Option<String>,
    pub auth: Option<AuthConfig>,
}

/// Authentication configuration. Type definitions only — implementation in Epic 2.
#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AuthConfig {
    Bearer {
        token_env: String,
    },
    Basic {
        username_env: String,
        password_env: String,
    },
    ApiKey {
        key_env: String,
        header_name: Option<String>,
        query_param: Option<String>,
    },
    Oidc {
        token_url: String,
        client_id_env: String,
        client_secret_env: String,
        scope: Option<String>,
    },
    Mtls {
        client_cert_path: String,
        client_key_path: String,
    },
}

impl SpecFile {
    /// Load and parse a YAML spec file from disk.
    pub fn load(path: &str) -> Result<Self, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read spec file '{path}': {e}"))?;
        serde_yaml::from_str(&content)
            .map_err(|e| format!("Failed to parse spec file '{path}': {e}"))
    }
}

impl ResourceSpec {
    /// Returns the effective base URL: resource-level if set, otherwise global.
    pub fn effective_base_url<'a>(&'a self, global: &'a GlobalConfig) -> Option<&'a str> {
        self.base_url.as_deref().or(global.base_url.as_deref())
    }

    /// Returns the effective headers: global defaults merged with resource overrides.
    pub fn effective_headers(&self, global: &GlobalConfig) -> HashMap<String, String> {
        let mut headers = global.default_headers.clone().unwrap_or_default();
        if let Some(ref resource_headers) = self.headers {
            for (key, value) in resource_headers {
                headers.insert(key.clone(), value.clone());
            }
        }
        headers
    }

    /// Returns the effective HTTP method, defaulting to POST.
    pub fn effective_method(&self) -> &str {
        self.method.as_deref().unwrap_or("POST")
    }
}
