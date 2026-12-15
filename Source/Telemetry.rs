//! # Telemetry: the REPL's OTLP trace and log pipe
//!
//! ## What this is
//!
//! One fire-and-forget OTLP JSON POST per REPL command: a span to `/v1/traces`
//! and a log record to `/v1/logs`, sharing one session trace id. The endpoint
//! is `Pipe` (or `OTEL_EXPORTER_OTLP_ENDPOINT`), defaulting to the local
//! collector at `http://127.0.0.1:4318`.
//!
//! ## Why it exists
//!
//! The REPL is the live development surface over the Knowledge store. A span
//! and a log per command turn a session into one continuous trace without
//! writing anything into the repository: the collector owns the data.
//!
//! ## What it refuses
//!
//! - A silent write into the tree: the exporter only speaks HTTP.
//! - A blocking emit: the POST runs on its own thread with short timeouts.
//! - A second toggle: `Set` is the one switch, flipped by `telemetry on|off`.

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
	io::{Read, Write},
	net::{SocketAddr, TcpStream},
	sync::{
		OnceLock,
		atomic::{AtomicBool, AtomicU64, Ordering},
	},
	time::{Duration, SystemTime, UNIX_EPOCH},
};

static ENABLED:AtomicBool = AtomicBool::new(false);

static ENDPOINT:OnceLock<String> = OnceLock::new();

static TRACE:OnceLock<String> = OnceLock::new();

static COUNTER:AtomicU64 = AtomicU64::new(0);

/// Turn the REPL's telemetry pipe on or off for this session.
pub fn Set(On:bool) {
	ENABLED.store(On, Ordering::Relaxed);
}

/// Whether the REPL is currently emitting.
pub fn Enabled() -> bool {
	ENABLED.load(Ordering::Relaxed)
}

/// The collector base URL, resolved once.
pub fn Endpoint() -> &'static str {
	ENDPOINT.get_or_init(|| {
		match std::env::var("Pipe")
			.ok()
			.filter(|Each| !Each.is_empty())
			.or_else(|| {
				std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT")
					.ok()
					.filter(|Each| !Each.is_empty())
			}) {
			Some(Value) => Value.trim_end_matches('/').to_string(),

			None => String::from("http://127.0.0.1:4318"),
		}
	})
}

/// Record one REPL command as a span and a log record.
pub fn Record(Command:&str, Args:&[&str], Elapsed:Duration, Succeeded:bool) {
	if !Enabled() {
		return;
	}

	let End = Now();

	let Start = End.saturating_sub(Elapsed.as_nanos() as u64);

	let SpanId = format!("{:016x}", Next());

	let TraceId = Trace();

	let ArgsJoined = Args.join(" ");

	let Outcome = match Succeeded {
		true => "ok",

		false => "error",
	};

	let DurationMs = format!("{:.3}", Elapsed.as_secs_f64() * 1000.0);

	let Attributes = serde_json::json!([
		{ "key": "repl.command", "value": { "stringValue": Command } },
		{ "key": "repl.args", "value": { "stringValue": ArgsJoined } },
		{ "key": "repl.outcome", "value": { "stringValue": Outcome } },
		{ "key": "repl.duration_ms", "value": { "stringValue": DurationMs } },
		{ "key": "land.tier", "value": { "stringValue": "maintain" } },
	]);

	let Resource = serde_json::json!({
		"attributes": [
			{ "key": "service.name", "value": { "stringValue": "land-editor-maintain" } },
			{ "key": "service.version", "value": { "stringValue": env!("CARGO_PKG_VERSION") } },
			{ "key": "land.tier", "value": { "stringValue": "maintain" } },
		],
	});

	let Status = match Succeeded {
		true => 0,

		false => 2,
	};

	let Traces = serde_json::json!({
		"resourceSpans": [{
			"resource": Resource,
			"scopeSpans": [{
				"scope": { "name": "land.maintain.repl", "version": env!("CARGO_PKG_VERSION") },
				"spans": [{
					"traceId": TraceId,
					"spanId": SpanId,
					"name": "repl.command",
					"kind": 1,
					"startTimeUnixNano": Start.to_string(),
					"endTimeUnixNano": End.to_string(),
					"attributes": Attributes,
					"status": { "code": Status },
				}],
			}],
		}],
	})
	.to_string();

	let Severity = match Succeeded {
		true => 9,

		false => 17,
	};

	let SeverityText = match Succeeded {
		true => "INFO",

		false => "ERROR",
	};

	let Logs = serde_json::json!({
		"resourceLogs": [{
			"resource": Resource,
			"scopeLogs": [{
				"scope": { "name": "land.maintain.repl", "version": env!("CARGO_PKG_VERSION") },
				"logRecords": [{
					"timeUnixNano": End.to_string(),
					"observedTimeUnixNano": End.to_string(),
					"severityNumber": Severity,
					"severityText": SeverityText,
					"body": { "stringValue": format!("repl {} -> {}", Command, Outcome) },
					"traceId": TraceId,
					"spanId": SpanId,
					"attributes": Attributes,
				}],
			}],
		}],
	})
	.to_string();

	let Base = Endpoint();

	std::thread::spawn(move || {
		Post(Base, "/v1/traces", &Traces);

		Post(Base, "/v1/logs", &Logs);
	});
}

/// One raw HTTP POST to the collector; failures are dropped.
fn Post(Base:&str, Path:&str, Body:&str) {
	let WithoutScheme = Base.strip_prefix("http://").unwrap_or(Base);

	let HostPort = match WithoutScheme.split_once('/') {
		Some((Host, _)) => Host,

		None => WithoutScheme,
	};

	let Ok(Address) = HostPort.parse::<SocketAddr>() else {
		return;
	};

	let Ok(mut Stream) = TcpStream::connect_timeout(&Address, Duration::from_millis(200)) else {
		return;
	};

	let _ = Stream.set_write_timeout(Some(Duration::from_millis(200)));

	let _ = Stream.set_read_timeout(Some(Duration::from_millis(200)));

	let Request = format!(
		"POST {} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
		Path,
		HostPort,
		Body.len()
	);

	if Stream.write_all(Request.as_bytes()).is_err() {
		return;
	}

	if Stream.write_all(Body.as_bytes()).is_err() {
		return;
	}

	let mut Buffer = [0u8; 16];

	let _ = Stream.read(&mut Buffer);
}

/// The process-wide trace id for one REPL session.
fn Trace() -> &'static str {
	TRACE.get_or_init(|| {
		let High = Next() as u128;

		let Low = Next() as u128;

		format!("{:032x}", (High << 64) | Low)
	})
}

/// A per-span id.
fn Next() -> u64 {
	let mut Hasher = DefaultHasher::new();

	std::process::id().hash(&mut Hasher);

	Now().hash(&mut Hasher);

	COUNTER.fetch_add(1, Ordering::Relaxed).hash(&mut Hasher);

	Hasher.finish()
}

/// Wall-clock nanoseconds since the Unix epoch.
fn Now() -> u64 {
	SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|Each| Each.as_nanos() as u64)
		.unwrap_or(0)
}
