use crate::auth::AuthProvider;
use crate::http::HttpClient;

/// Discover the current state of a resource by sending a GET request.
///
/// - Returns `Ok(Some(value))` if the resource exists (HTTP 200).
/// - Returns `Ok(None)` if the resource does not exist (HTTP 404).
/// - Returns `Err` for unexpected status codes or network errors.
pub fn discover_state(
    client: &HttpClient,
    url: &str,
    auth: Option<&dyn AuthProvider>,
) -> Result<Option<serde_json::Value>, String> {
    let request = client.request("GET", url, auth)?;

    match request.call() {
        Ok(response) => {
            let body: serde_json::Value = response
                .into_json()
                .map_err(|e| format!("Failed to parse JSON response from GET {url}: {e}"))?;
            Ok(Some(body))
        }
        Err(ureq::Error::Status(404, _)) => Ok(None),
        Err(ureq::Error::Status(code, response)) => {
            let status = response.status_text().to_string();
            Err(format!("Unexpected status {code} {status} on GET {url}"))
        }
        Err(e) => Err(format!("GET {url} failed: {e}")),
    }
}
