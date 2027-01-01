//! # Scenario::Adapter::REPL: the Rust DebugREPL TCP line client
//!
//! ## Contract
//!
//! - `Client::New(Host, Port)` + `Connect(Timeout)`: dials the loopback
//!   DebugREPL TCP port and keeps one buffered connection.
//! - `Send_Line(Line, Timeout) -> Result<String, String>`: writes one line and
//!   waits for exactly one reply line (`\n` terminated, trailing `\r`
//!   stripped), bounded by the timeout.
//! - `Request(&Value, Timeout)` / `Request_Text(&str, Timeout) -> Reply`:
//!   parses the reply with the same `ok <json>`, `err <json>` and bare-line
//!   rules as the external Node `DebugREPLClient`.
//! - `Evaluate(JavaScript, Timeout)`: sends the `form: "eval"` request.
//! - `Invoke_Workbench_Command(Command, Arguments, Timeout)`: sends the `form:
//!   "ui"` request and flattens `result`/`serialized`/`via`/`note`.
//! - `Call_Renderer_Method(Method, Parameters, Timeout)`: sends the `form:
//!   "call"` request and flattens `result`.
//! - `Wait_Until_Ready(Timeout)`: polls `state` every 700 ms until the raw
//!   reply contains `ready=true`.
//! - `MUST` send only newline-delimited UTF-8 lines over the loopback socket;
//!   it never launches or stops a process.
//!
//! ## Limits
//!
//! - One request at a time; a concurrent call on the same client is a
//!   programming error and is refused.
//! - Synchronous blocking socket with per-read timeouts; async callers run it
//!   on a blocking thread.

/// One parsed DebugREPL reply.
#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
	/// Whether the reply was `ok` or a bare line.
	pub OK: bool,

	/// Parsed JSON value, or the raw text when the payload was not JSON.
	pub Value: Option<Value>,

	/// Parsed JSON error, or the raw error text.
	pub Error: Option<Value>,

	/// The raw reply line.
	pub Raw: String,

	/// Wall time from send to reply.
	pub Elapsed_Milliseconds: u64,

	/// Workbench command serialized flag.
	pub Serialized: Option<bool>,

	/// Workbench command transport label.
	pub Via: Option<Value>,

	/// Workbench command note.
	pub Note: Option<Value>,
}

/// One buffered line client over the DebugREPL TCP port.
pub struct Client {
	Host: String,

	Port: u16,

	Stream: Option<TcpStream>,

	Buffer: Vec<u8>,
}

impl Client {
	/// Creates a client for `Host:Port`.
	pub fn New(Host: &str, Port: u16) -> Self {
		Self { Host: Host.to_string(), Port, Stream: None, Buffer: Vec::new() }
	}

	/// The port this client dials.
	pub fn Port(&self) -> u16 { self.Port }

	/// The host this client dials.
	pub fn Host(&self) -> &str { &self.Host }

	/// Dials the endpoint once; connecting an already connected client is a
	/// no-op.
	pub fn Connect(&mut self, Timeout: Duration) -> Result<(), String> {
		if self.Stream.is_some() {
			return Ok(());
		}

		let Address = (self.Host.as_str(), self.Port)
			.to_socket_addrs()
			.map_err(|Error| {
				format!("resolve {}:{}: {Error}", self.Host, self.Port)
			})?
			.next()
			.ok_or_else(|| {
				format!("resolve {}:{}: no address", self.Host, self.Port)
			})?;

		let Stream =
			TcpStream::connect_timeout(&Address, Timeout).map_err(|Error| {
				format!("connect {}:{}: {Error}", self.Host, self.Port)
			})?;

		let _ = Stream.set_nodelay(true);

		self.Stream = Some(Stream);

		self.Buffer.clear();

		Ok(())
	}

	/// Whether the client currently holds an open socket.
	pub fn Is_Connected(&self) -> bool { self.Stream.is_some() }

	/// Closes the connection and discards buffered bytes.
	pub fn Close(&mut self) {
		self.Stream = None;

		self.Buffer.clear();
	}

	/// Sends one line and returns the reply line.
	pub fn Send_Line(
		&mut self,

		Line: &str,

		Timeout: Duration,
	) -> Result<String, String> {
		let Some(Stream) = self.Stream.as_mut() else {
			return Err(String::from("DebugREPL client is not connected"));
		};

		Stream
			.set_read_timeout(Some(Timeout))
			.map_err(|Error| format!("DebugREPL read timeout: {Error}"))?;

		Stream
			.set_write_timeout(Some(Timeout))
			.map_err(|Error| format!("DebugREPL write timeout: {Error}"))?;

		let mut Payload = Line.as_bytes().to_vec();

		Payload.push(b'\n');

		Stream
			.write_all(&Payload)
			.map_err(|Error| format!("DebugREPL write failed: {Error}"))?;

		Stream
			.flush()
			.map_err(|Error| format!("DebugREPL flush failed: {Error}"))?;

		loop {
			if let Some(Position) =
				self.Buffer.iter().position(|Value| *Value == b'\n')
			{
				let Raw: Vec<u8> = self.Buffer.drain(..=Position).collect();

				return Ok(String::from_utf8_lossy(&Raw[..Raw.len() - 1])
					.trim_end_matches('\r')
					.to_string());
			}

			let mut Chunk = [0u8; 8192];

			match Stream.read(&mut Chunk) {
				Ok(0) => {
					return Err(String::from(
						"DebugREPL connection closed before a reply",
					));
				},

				Ok(Count) => self.Buffer.extend_from_slice(&Chunk[..Count]),

				Err(Error)
					if matches!(
						Error.kind(),
						std::io::ErrorKind::WouldBlock
							| std::io::ErrorKind::TimedOut
					) =>
				{
					return Err(format!(
						"DebugREPL reply timeout after {}ms",
						Timeout.as_millis()
					));
				},

				Err(Error) => {
					return Err(format!("DebugREPL socket error: {Error}"));
				},
			}
		}
	}

	/// Parses one raw reply line with the shared `ok`/`err`/bare rules.
	fn Parse_Raw(Raw: String, Started: Instant) -> Reply {
		let Elapsed = Started.elapsed().as_millis() as u64;

		if let Some(Rest) = Raw.strip_prefix("ok ") {
			return Reply {
				OK: true,

				Value: Some(
					serde_json::from_str::<Value>(Rest)
						.unwrap_or_else(|_| Value::String(Rest.to_string())),
				),

				Error: None,

				Raw,

				Elapsed_Milliseconds: Elapsed,

				Serialized: None,

				Via: None,

				Note: None,
			};
		}

		if let Some(Rest) = Raw.strip_prefix("err ") {
			return Reply {
				OK: false,

				Value: None,

				Error: Some(
					serde_json::from_str::<Value>(Rest)
						.unwrap_or_else(|_| Value::String(Rest.to_string())),
				),

				Raw,

				Elapsed_Milliseconds: Elapsed,

				Serialized: None,

				Via: None,

				Note: None,
			};
		}

		Reply {
			OK: true,

			Value: Some(Value::String(Raw.clone())),

			Error: None,

			Raw,

			Elapsed_Milliseconds: Elapsed,

			Serialized: None,

			Via: None,

			Note: None,
		}
	}

	/// Sends one JSON payload line and parses the reply.
	pub fn Request(
		&mut self,

		Payload: &Value,

		Timeout: Duration,
	) -> Result<Reply, String> {
		let Line = serde_json::to_string(Payload)
			.map_err(|Error| format!("DebugREPL payload: {Error}"))?;

		self.Request_Text(&Line, Timeout)
	}

	/// Sends one raw payload line and parses the reply.
	pub fn Request_Text(
		&mut self,

		Payload: &str,

		Timeout: Duration,
	) -> Result<Reply, String> {
		let Started = Instant::now();

		Ok(Self::Parse_Raw(self.Send_Line(Payload, Timeout)?, Started))
	}

	/// Evaluates JavaScript in the live WebView main world.
	pub fn Evaluate(
		&mut self,

		JavaScript: &str,

		Timeout: Duration,
	) -> Result<Reply, String> {
		let Payload = serde_json::json!({
			"form": "eval",
			"js": JavaScript,
			"timeout_ms": Timeout.as_millis() as u64,
		});

		self.Request(&Payload, Timeout + Duration::from_millis(5000))
	}

	/// Executes one workbench command through the page facade.
	pub fn Invoke_Workbench_Command(
		&mut self,

		Command: &str,

		Arguments: &[Value],

		Timeout: Duration,
	) -> Result<Reply, String> {
		let Payload = serde_json::json!({
			"args": Arguments,
			"command": Command,
			"form": "ui",
			"timeout_ms": Timeout.as_millis() as u64,
		});

		let mut Reply =
			self.Request(&Payload, Timeout + Duration::from_millis(5000))?;

		if !Reply.OK {
			return Ok(Reply);
		}

		let Original = Reply.Value.clone().unwrap_or(Value::Null);

		let Value =
			Original.get("result").cloned().unwrap_or_else(|| Original.clone());

		Reply.Serialized = Some(
			Original.get("serialized").and_then(Value::as_bool).unwrap_or(true),
		);

		Reply.Via =
			Original.get("via").cloned().filter(|Value| !Value.is_null());

		Reply.Note =
			Original.get("note").cloned().filter(|Value| !Value.is_null());

		Reply.Value = Some(Value);

		Ok(Reply)
	}

	/// Dispatches one renderer IPC method through the transport-neutral path.
	pub fn Call_Renderer_Method(
		&mut self,

		Method: &str,

		Parameters: &[Value],

		Timeout: Duration,
	) -> Result<Reply, String> {
		let Payload = serde_json::json!({
			"form": "call",
			"method": Method,
			"params": Parameters,
			"timeout_ms": Timeout.as_millis() as u64,
		});

		let mut Reply =
			self.Request(&Payload, Timeout + Duration::from_millis(5000))?;

		if !Reply.OK {
			return Ok(Reply);
		}

		let Original = Reply.Value.clone().unwrap_or(Value::Null);

		Reply.Value = Some(Original.get("result").cloned().unwrap_or(Original));

		Ok(Reply)
	}

	/// Polls `state` until the reply reports `ready=true`.
	pub fn Wait_Until_Ready(
		&mut self,

		Timeout: Duration,
	) -> Result<String, String> {
		let Deadline = Instant::now() + Timeout;

		let mut Last: Option<String> = None;

		while Instant::now() < Deadline {
			match self.Request_Text("state", Duration::from_secs(5)) {
				Ok(Reply) => {
					Last = Some(Reply.Raw.clone());

					if Reply.OK && Reply.Raw.contains("ready=true") {
						return Ok(Reply.Raw);
					}
				},

				Err(Error) => Last = Some(Error),
			}

			std::thread::sleep(Duration::from_millis(700));
		}

		Err(format!(
			"DebugREPL did not become ready on port {}: {}",
			self.Port,
			Last.unwrap_or_else(|| String::from("unknown"))
		))
	}
}

/// Validates one Reply row: Raw is required.
pub fn Validate_Reply(Body: &Reply) -> Result<(), String> {
	if Body.Raw.trim().is_empty() {
		return Err(String::from("ScenarioReply: Raw is required"));
	}

	Ok(())
}

// Canonical ScenarioReply Container kind (`Body = Reply`).
Carrier::Define_Container_Kind!(
	ReplyKind,
	"ScenarioReply",
	Reply,
	Columns = [
		"OK",
		"Value",
		"Error",
		"Raw",
		"Elapsed_Milliseconds",
		"Serialized",
		"Via",
		"Note"
	],
	Validate = Validate_Reply
);

/// Canonical Container row for one Reply.
pub type ReplyContainer = Carrier::Row<ReplyKind>;

impl Reply {
	/// Wraps this Reply row as one canonical Container row.
	pub fn As_Container(&self) -> ReplyContainer {
		ReplyContainer::From_Body(
			format!("ScenarioReply:{}", self.Raw),
			self.clone(),
		)
	}
}

use std::{
	io::{Read, Write},
	net::{TcpStream, ToSocketAddrs},
	time::{Duration, Instant},
};

use serde_json::Value;
