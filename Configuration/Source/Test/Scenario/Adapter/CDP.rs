//! # Test::Scenario::Adapter::CDP: Chromium DevTools Protocol over WebSocket
//!
//! ## Contract
//!
//! - `Wait_For_Target(Host, Port, Timeout, Poll) -> Result<Target, String>`:
//!   polls `http://<host>:<port>/json/list` until a `type == "page"` target
//!   with an `http(s):` URL appears, matching the external Node
//!   `waitForCDPTarget`.
//! - `Client::Connect(Port, Host, Timeout, Evaluate_Timeout, Max_Error_Length,
//!   Capture_Timestamps)`: resolves the target, opens one `tokio-tungstenite`
//!   WebSocket to its `webSocketDebuggerUrl`, enables `Runtime`, `Log` and
//!   `Page` and returns a synchronous client.
//! - `Send(Method, Parameters, Timeout)`: sends one JSON-RPC frame `{id,
//!   method, params}` and waits for the reply with the matching `id`, recording
//!   console, exception and log events seen while waiting.
//! - `Evaluate(Expression, Timeout)`: sends `Runtime.evaluate` with
//!   `awaitPromise: true`, `returnByValue: true` and the timeout, returning
//!   `OK`, `Value`, `Type` or a bounded `Error`.
//! - `Reload()`: sends `Page.reload`.
//! - `MUST` use the existing workspace `tokio-tungstenite`, `reqwest` and
//!   `serde_json` crates; it never launches or stops the app.
//!
//! ## Limits
//!
//! - One in-flight request at a time; a reply for an earlier timed-out request
//!   is ignored.
//! - The client owns a private current-thread Tokio runtime and a blocking
//!   socket facade; callers run it from the synchronous runner.

/// One discovered CDP page target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {

	/// Target identifier.
	pub ID:String,

	/// Target type (`page`).
	pub Type:String,

	/// Target title.
	pub Title:String,

	/// Target URL.
	pub URL:String,

	/// WebSocket debugger URL.
	pub WebSocket_Debugger_URL:String,
}

/// One captured console entry.
#[derive(Clone, Debug, PartialEq)]
pub struct Console_Entry {

	/// Console call type.
	pub Type:String,

	/// Joined console arguments, bounded to 1000 characters.
	pub Text:String,

	/// Capture timestamp when timestamp capture is enabled.
	pub Timestamp:Option<f64>,
}

/// One captured exception.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exception_Entry {

	/// Exception description, bounded to 1000 characters.
	pub Text:String,

	/// Source URL.
	pub URL:String,
}

/// One captured browser log entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Log_Entry {

	/// Log level.
	pub Level:String,

	/// Log source.
	pub Source:String,

	/// Log text, bounded to 1000 characters.
	pub Text:String,

	/// Source URL.
	pub URL:String,
}

/// Events captured while waiting for replies.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Events {

	/// Console API entries.
	pub Console:Vec<Console_Entry>,

	/// Uncaught exceptions.
	pub Exceptions:Vec<Exception_Entry>,

	/// Browser log entries.
	pub Log:Vec<Log_Entry>,
}

/// Outcome of one `Runtime.evaluate`.
#[derive(Clone, Debug, PartialEq)]
pub struct Evaluation {

	/// Whether evaluation succeeded.
	pub OK:bool,

	/// Returned JSON value, or null.
	pub Value:Value,

	/// Returned value type when reported.
	pub Type:Option<String>,

	/// Bounded error text when evaluation failed.
	pub Error:Option<String>,
}

/// The WebSocket stream type `tokio-tungstenite` opens for a `ws://` URL.
type Stream_Type = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Polls `/json/list` until an http(s) page target appears.
pub fn Wait_For_Target(
	Host:&str,

	Port:u16,

	Timeout:Duration,

	Poll:Duration,
) -> Result<Target, String> {

	let Deadline = Instant::now() + Timeout;

	let mut Last_Error = String::from("unknown");

	while Instant::now() < Deadline {
		let URL = format!("http://{Host}:{Port}/json/list");

		match super::HTTP::Fetch_JSON(&URL, Duration::from_millis(1500)) {
			Ok(Value::Array(Items)) => {
				let mut Found:Option<Target> = None;

				for Item in &Items {
					let Kind =
						Item.get("type").and_then(Value::as_str).unwrap_or("");

					let URL =
						Item.get("url").and_then(Value::as_str).unwrap_or("");

					let Lower = URL.to_ascii_lowercase();

					let Is_Web = Lower.starts_with("http://")

						|| Lower.starts_with("https://");

					if Kind == "page" && Is_Web {
						Found = Some(Target {
							ID:Item
								.get("id")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string(),

							Type:Kind.to_string(),

							Title:Item
								.get("title")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string(),

							URL:URL.to_string(),

							WebSocket_Debugger_URL:Item
								.get("webSocketDebuggerUrl")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string(),
						});

						break;
					}
				}

				match Found {
					Some(Target) => return Ok(Target),

					None => {
						Last_Error = String::from("no http(s) page target yet");
					},
				}
			},

			Ok(_) => {
				Last_Error = String::from("no http(s) page target yet");
			},

			Err(Error) => Last_Error = Error,
		}

		std::thread::sleep(Poll);
	}

	Err(format!(
		"no CDP http(s) page target on {Host}:{Port} within {}ms ({Last_Error})",

		Timeout.as_millis()
	))
}

/// Converts one console argument to the text JavaScript would join.
fn Argument_Text(Argument:&Value) -> String {

	if let Some(Value) = Argument.get("value") {
		if !Value.is_null() {
			return match Value {
				Value::String(Text) => Text.clone(),

				Other => Other.to_string(),
			};
		}
	}

	if let Some(Text) = Argument.get("description").and_then(Value::as_str) {
		return Text.to_string();
	}

	Argument.get("type").and_then(Value::as_str).unwrap_or("").to_string()
}

/// Records one CDP event frame into `Events`.
fn Record_Event(Message:&Value, Events:&mut Events, Capture_Timestamps:bool) {

	let Method = Message.get("method").and_then(Value::as_str).unwrap_or("");

	let Parameters = Message
		.get("params")
		.cloned()
		.unwrap_or_else(|| Value::Object(serde_json::Map::new()));

	match Method {
		"Runtime.exceptionThrown" => {
			let Details = Parameters
				.get("exceptionDetails")
				.cloned()
				.unwrap_or_else(|| Value::Object(serde_json::Map::new()));

			let Text = Details
				.get("exception")
				.and_then(|Exception| Exception.get("description"))
				.and_then(Value::as_str)
				.or_else(|| Details.get("text").and_then(Value::as_str))
				.unwrap_or("exception");

			Events.Exceptions.push(Exception_Entry {
				Text:Text.chars().take(1000).collect(),

				URL:Details
					.get("url")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
			});
		},

		"Log.entryAdded" => {
			let Entry = Parameters
				.get("entry")
				.cloned()
				.unwrap_or_else(|| Value::Object(serde_json::Map::new()));

			let Text = Entry.get("text").and_then(Value::as_str).unwrap_or("");

			Events.Log.push(Log_Entry {
				Level:Entry
					.get("level")
					.and_then(Value::as_str)
					.unwrap_or("info")
					.to_string(),

				Source:Entry
					.get("source")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),

				Text:Text.chars().take(1000).collect(),

				URL:Entry
					.get("url")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
			});
		},

		"Runtime.consoleAPICalled" => {
			let Joined = Parameters
				.get("args")
				.and_then(Value::as_array)
				.map(|Arguments| {
					Arguments
						.iter()
						.map(Argument_Text)
						.collect::<Vec<String>>()
						.join(" ")
				})
				.unwrap_or_default();

			let Text:String = Joined.chars().take(1000).collect();

			let Timestamp = if Capture_Timestamps {
				Parameters.get("timestamp").and_then(Value::as_f64)
			} else {
				None
			};

			Events.Console.push(Console_Entry {
				Type:Parameters
					.get("type")
					.and_then(Value::as_str)
					.unwrap_or("log")
					.to_string(),

				Text,

				Timestamp,
			});
		},

		_ => {},
	}
}

/// Sends one JSON-RPC request and waits for the matching reply.
async fn Send_Async(
	Stream:&mut Stream_Type,

	Events:&mut Events,

	Next_ID:&mut u64,

	Capture_Timestamps:bool,

	Method:&str,

	Parameters:Value,

	Timeout:Duration,
) -> Result<Value, String> {

	*Next_ID += 1;

	let Identifier = *Next_ID;

	let Payload = serde_json::json!({
		"id": Identifier,
		"method": Method,
		"params": Parameters,
	})
	.to_string();

	Stream
		.send(Message::Text(Payload.into()))
		.await
		.map_err(|Error| format!("CDP send {Method}: {Error}"))?;

	let Deadline = tokio::time::Instant::now() + Timeout;

	loop {
		let Remaining =
			Deadline.saturating_duration_since(tokio::time::Instant::now());

		if Remaining.is_zero() {
			return Err(format!(
				"CDP {Method} timeout after {}ms",

				Timeout.as_millis()
			));
		}

		let Next = tokio::time::timeout(Remaining, Stream.next()).await;

		let Frame = match Next {
			Ok(Some(Ok(Frame))) => Frame,

			Ok(Some(Err(Error))) => {
				return Err(format!("CDP {Method} socket error: {Error}"));
			},

			Ok(None) => {
				return Err(format!("CDP {Method} connection closed"));
			},

			Err(_) => {
				return Err(format!(
					"CDP {Method} timeout after {}ms",

					Timeout.as_millis()
				));
			},
		};

		let Message::Text(Text) = Frame else {
			continue;
		};

		let Ok(Message_Value) = serde_json::from_str::<Value>(&Text) else {
			continue;
		};

		if let Some(ID) = Message_Value.get("id").and_then(Value::as_u64) {
			if ID == Identifier {
				if let Some(Error) = Message_Value.get("error") {
					let Text = Error
						.get("message")
						.and_then(Value::as_str)
						.unwrap_or("CDP error");

					let Code = Error
						.get("code")
						.map(|Value| Value.to_string())
						.unwrap_or_else(|| String::from("?"));

					return Err(format!("{Text} ({Code})"));
				}

				return Ok(Message_Value
					.get("result")
					.cloned()
					.unwrap_or(Value::Null));
			}

			continue;
		}

		Record_Event(&Message_Value, Events, Capture_Timestamps);
	}
}

/// One connected CDP client.
pub struct Client {

	Stream:Stream_Type,

	Runtime:tokio::runtime::Runtime,

	Events:Events,

	Next_ID:u64,

	Max_Error_Length:usize,

	Capture_Timestamps:bool,

	Target:Target,
}

impl Client {

	/// Connects to the first http(s) page target on `Host:Port`.
	pub fn Connect(
		Port:u16,

		Host:&str,

		Timeout:Duration,

		Evaluate_Timeout:Duration,

		Max_Error_Length:usize,

		Capture_Timestamps:bool,
	) -> Result<Self, String> {
		let _ = Evaluate_Timeout;

		let Target =
			Wait_For_Target(Host, Port, Timeout, Duration::from_millis(400))?;

		let Runtime = tokio::runtime::Builder::new_current_thread()
			.enable_all()
			.build()
			.map_err(|Error| format!("CDP runtime: {Error}"))?;

		let URL = Target.WebSocket_Debugger_URL.clone();

		let Stream = Runtime.block_on(async move {
			tokio::time::timeout(
				Duration::from_secs(15),

				connect_async(URL.as_str()),
			)
			.await
			.map_err(|_| String::from("CDP WebSocket open timeout"))?
			.map(|(Stream, _Response)| Stream)
			.map_err(|Error| {
				format!("CDP WebSocket connection failed: {Error}")
			})
		})?;

		let mut Client = Self {
			Stream,

			Runtime,

			Events:Events::default(),

			Next_ID:0,

			Max_Error_Length,

			Capture_Timestamps,

			Target,
		};

		let _ = Client.Send(
			"Runtime.enable",

			serde_json::json!({}),

			Duration::from_secs(30),
		);

		let _ = Client.Send(
			"Log.enable",

			serde_json::json!({}),

			Duration::from_secs(30),
		);

		let _ = Client.Send(
			"Page.enable",

			serde_json::json!({}),

			Duration::from_secs(30),
		);

		Ok(Client)
	}

	/// The connected target.
	pub fn Target(&self) -> &Target { &self.Target }

	/// Events captured so far.
	pub fn Events(&self) -> &Events { &self.Events }

	/// Sends one JSON-RPC request.
	pub fn Send(
		&mut self,

		Method:&str,

		Parameters:Value,

		Timeout:Duration,
	) -> Result<Value, String> {
		let Runtime = &self.Runtime;

		let Stream = &mut self.Stream;

		let Events = &mut self.Events;

		let Next_ID = &mut self.Next_ID;

		let Capture_Timestamps = self.Capture_Timestamps;

		Runtime.block_on(Send_Async(
			Stream,

			Events,

			Next_ID,

			Capture_Timestamps,

			Method,

			Parameters,

			Timeout,
		))
	}

	/// Evaluates one expression in the page.
	pub fn Evaluate(
		&mut self,

		Expression:&str,

		Timeout:Duration,
	) -> Result<Evaluation, String> {
		let Response = self.Send(
			"Runtime.evaluate",

			serde_json::json!({
				"awaitPromise": true,
				"expression": Expression,
				"returnByValue": true,
				"timeout": Timeout.as_millis() as u64,
			}),

			Timeout + Duration::from_millis(5000),
		)?;

		if let Some(Details) = Response.get("exceptionDetails") {
			let Text = Details
				.get("exception")
				.and_then(|Exception| Exception.get("description"))
				.and_then(Value::as_str)
				.or_else(|| Details.get("text").and_then(Value::as_str))
				.unwrap_or("evaluation failed");

			let Error:String =
				Text.chars().take(self.Max_Error_Length).collect();

			return Ok(Evaluation {
				OK:false,

				Value:Value::Null,

				Type:None,

				Error:Some(Error),
			});
		}

		let Result = Response
			.get("result")
			.cloned()
			.unwrap_or_else(|| Value::Object(serde_json::Map::new()));

		Ok(Evaluation {
			OK:true,

			Value:Result.get("value").cloned().unwrap_or(Value::Null),

			Type:Result.get("type").and_then(Value::as_str).map(str::to_string),

			Error:None,
		})
	}

	/// Reloads the page without ignoring cache.
	pub fn Reload(&mut self) -> Result<Value, String> {
		self.Send(
			"Page.reload",

			serde_json::json!({ "ignoreCache": false }),

			Duration::from_secs(30),
		)
	}

	/// Closes the WebSocket.
	pub fn Close(&mut self) {
		let Runtime = &self.Runtime;

		let Stream = &mut self.Stream;

		let _ = Runtime.block_on(async { Stream.close(None).await });
	}
}

use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};

use tokio::net::TcpStream;

use tokio_tungstenite::{
	MaybeTlsStream,
	WebSocketStream,
	connect_async,
	tungstenite::Message,
};

use serde_json::Value;
