//! # Scenario::Adapter::HTTP: HTTP fetch for scenario probes
//!
//! ## Contract
//!
//! - `Fetched`: status code, success flag, body text and parsed JSON body when
//!   the body is JSON.
//! - `Fetch(URL, Timeout) -> Result<Fetched, String>`: one bounded GET through
//!   the existing `reqwest` client on a private current-thread Tokio runtime;
//!   non-2xx responses are still returned as structured `Fetched` values so a
//!   scenario can assert the status.
//! - `Fetch_JSON(URL, Timeout) -> Result<Value, String>`: refuses a non-2xx
//!   response with `HTTP <status> for <url>`, matching the external Node
//!   `fetchJSON`.
//! - `MUST` use the workspace `reqwest` dependency and `tokio` runtime; no
//!   second HTTP implementation is introduced.
//!
//! ## Limits
//!
//! - GET only; no request body, custom headers or redirect policy beyond the
//!   client defaults.
//! - Reads the whole body into memory.

/// One completed HTTP GET.
#[derive(Clone, Debug, PartialEq)]
pub struct Fetched {
	/// HTTP status code.
	pub Status: u16,

	/// Whether the status is 2xx.
	pub OK: bool,

	/// Response body text.
	pub Body: String,

	/// Parsed JSON body when the body is valid JSON.
	pub JSON: Option<Value>,
}

/// Fetches one URL asynchronously.
pub async fn Fetch_Async(
	URL: &str,

	Timeout: Duration,
) -> Result<Fetched, String> {
	let Client = reqwest::Client::builder()
		.timeout(Timeout)
		.build()
		.map_err(|Error| format!("HTTP client: {Error}"))?;

	let Response = Client
		.get(URL)
		.send()
		.await
		.map_err(|Error| format!("HTTP {URL}: {Error}"))?;

	let Status = Response.status().as_u16();

	let Body = Response
		.text()
		.await
		.map_err(|Error| format!("HTTP {URL} body: {Error}"))?;

	let JSON = serde_json::from_str::<Value>(&Body).ok();

	Ok(Fetched { Status, OK: (200..300).contains(&Status), Body, JSON })
}

/// Fetches one URL on a private current-thread runtime.
pub fn Fetch(URL: &str, Timeout: Duration) -> Result<Fetched, String> {
	let Runtime = Hosted::Execution::Runtime::Current_Thread()
		.map_err(|Error| format!("HTTP runtime: {Error}"))?;

	Hosted::Execution::Runtime::Block_On_Owned(
		&Runtime,
		Fetch_Async(URL, Timeout),
	)
}

/// Fetches and parses one JSON document, refusing a non-2xx response.
pub fn Fetch_JSON(URL: &str, Timeout: Duration) -> Result<Value, String> {
	let Response = Fetch(URL, Timeout)?;

	if !Response.OK {
		return Err(format!("HTTP {} for {URL}", Response.Status));
	}

	Response.JSON.ok_or_else(|| format!("HTTP {URL}: response is not JSON"))
}

/// Validates one Fetched row: Body is required.
pub fn Validate_Fetched(Body: &Fetched) -> Result<(), String> {
	if Body.Body.trim().is_empty() {
		return Err(String::from("ScenarioFetched: Body is required"));
	}

	Ok(())
}

// Canonical ScenarioFetched Container kind (`Body = Fetched`).
Carrier::Define_Container_Kind!(
	FetchedKind,
	"ScenarioFetched",
	Fetched,
	Columns = ["Status", "OK", "Body", "JSON"],
	Validate = Validate_Fetched
);

/// Canonical Container row for one Fetched.
pub type FetchedContainer = Carrier::Row<FetchedKind>;

impl Fetched {
	/// Wraps this Fetched row as one canonical Container row.
	pub fn As_Container(&self) -> FetchedContainer {
		FetchedContainer::From_Body(
			format!("ScenarioFetched:{}", self.Body),
			self.clone(),
		)
	}
}

use std::time::Duration;

use serde_json::Value;
