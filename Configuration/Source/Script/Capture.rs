//! # Script::Capture: record one telemetry event over HTTP
//!
//! ## What this is
//!
//! The payload builder and the one post: the resolved environment decides
//! whether a capture runs, the event and its `KEY=VALUE` properties become
//! a PostHog payload, and `curl` carries it through the one command seam.
//!
//! ## Why it exists
//!
//! This module replaces the `PostHogCapture` shell helper, which the build
//! sourced to mark a milestone in PostHog. The shell built a JSON payload
//! from positional key/value pairs and posted it with `curl`. The payload
//! builder is native here; the transport is not, because this crate has no
//! HTTP client and adding one is a dependency decision this module must not
//! make.
//!
//! ## Status
//!
//! The transport is `curl`, through `Runtime::Command`. The module retires
//! when the crate gains a native HTTP client.
//!
//! ## What it refuses
//!
//! - A second transport: every post goes through `Runtime::Command`, so `curl`
//!   is the one place the network is touched.
//! - A guessed switch: `Capture` and `Report` are read from the resolved
//!   environment, and a disabled pipe prints why it was skipped.
//! - A write in a dry run: the flag prints the command and the payload, and
//!   starts nothing.
//!
//! Implementation detail: `Allowed`, `DistinctID`, `TraceID`, `Hex`,
//! `JSONProperties`, `Quote` and `Post` are used by `Fn` alone.

use std::{fs, io::Read, path::Path};

use bbtree::unsync::BBTreeMap;
use chrono::Utc;

use crate::{
	Codegen::Product,
	Runtime::{
		Command,
		Error::{Enum, Result::Type},
	},
};

/// Record one telemetry event over HTTP.
pub fn Fn(
	LandRoot:&Path,

	Event:Option<&str>,

	Properties:&[String],

	DryRun:bool,
) -> Type<()> {
	let Event = match Event {
		Some(Event) if !Event.is_empty() => Event,

		_ => return Err(Enum::Refused("capture needs --event".to_string())),
	};

	let Environment = Product::Environment::Fn(LandRoot)?;

	if !Allowed(&Environment) {
		println!("capture\tskipped\tCapture is off");

		return Ok(());
	}

	if M!(Environment |> Key("Report") |> Map(|Each| Each.as_str()))
		== Some("false")
	{
		println!("capture	skipped	Report is off");

		return Ok(());
	}

	let Key = M!(Environment |> Key("Authorize") |> Clone |> Default);

	let Host = match M!(Environment |> Key("Beam")) {
		Some(Beam) if !Beam.is_empty() => Beam.clone(),

		_ => concat!("https:", "/", "/eu.i.posthog.com").to_string(),
	};

	let Distinct = DistinctID(&Environment);

	let Timestamp = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();

	let Trace = TraceID();

	let Extra = JSONProperties(Properties)?;

	let Payload = format!(
		concat!(
			"{{\"api_key\":{},\"event\":{},\"timestamp\":{},",
			"\"distinct_id\":{},\"properties\":{{\"$app\":\"land-editor\",",
			"\"$component\":\"build\",\"$tier\":\"build\",",
			"\"$lib\":\"maintain-telemetry\",\"$trace_id\":{}{}}}}}",
		),
		Quote(&Key),
		Quote(Event),
		Quote(&Timestamp),
		Quote(&Distinct),
		Quote(&Trace),
		Extra
	);

	let URL = format!("{}/capture/", Host);

	println!("capture\tevent\t{}", Event);

	println!("capture\turl\t{}", URL);

	match DryRun {
		true => {
			println!("capture\tpayload\t{}", Payload);

			Ok(())
		},

		false => Post(LandRoot, &URL, &Payload),
	}
}

/// Whether the master telemetry switch allows a capture.
fn Allowed(Environment:&BBTreeMap<String, String>) -> bool {
	match M!(Environment |> Key("Capture") |> Map(|Each| Each.as_str())) {
		Some("false") | Some("0") | Some("off") => false,

		_ => true,
	}
}

/// The distinct id the shell derived, or the brand the caller set.
fn DistinctID(Environment:&BBTreeMap<String, String>) -> String {
	match M!(Environment |> Key("Brand")) {
		Some(Brand) if !Brand.is_empty() => Brand.clone(),

		_ => {
			let User =
				std::env::var("USER").unwrap_or_else(|_| "unknown".to_string());

			let Host = std::env::var("HOSTNAME")
				.or_else(|_| std::env::var("HOST"))
				.unwrap_or_else(|_| "host".to_string());

			format!("land-dev-{}-{}", User, Host)
		},
	}
}

/// A per-run trace id: sixteen random bytes as thirty-two hex digits.
fn TraceID() -> String {
	let mut Bytes = [0u8; 16];

	match fs::File::open("/dev/urandom") {
		Ok(mut File) => {
			if File.read_exact(&mut Bytes).is_ok() {
				return Hex(&Bytes);
			}
		},

		Err(_) => {},
	}

	let Seed = format!(
		"{}{}",
		std::process::id(),
		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Each| Each.as_nanos())
			.unwrap_or(0)
	);

	Hex(Seed.as_bytes())
}

/// One byte slice as lowercase hex, cut to thirty-two digits.
fn Hex(Bytes:&[u8]) -> String {
	let mut Out = String::new();

	for Each in Bytes {
		Out.push_str(&format!("{:02x}", Each));
	}

	match Out.len() >= 32 {
		true => Out[..32].to_string(),

		false => Out,
	}
}

/// The positional `key=value` pairs as a JSON property suffix.
fn JSONProperties(Properties:&[String]) -> Type<String> {
	let mut Out = String::new();

	for Each in Properties {
		let (Key, Value) = match Each.split_once('=') {
			Some(Pair) => Pair,

			None => {
				return Err(Enum::Refused(format!(
					"property `{}` is not key=value",
					Each
				)));
			},
		};

		Out.push(',');

		Out.push_str(&Quote(Key));

		Out.push(':');

		Out.push_str(&Quote(Value));
	}

	Ok(Out)
}

/// One string as a JSON string literal.
fn Quote(Value:&str) -> String {
	match serde_json::to_string(Value) {
		Ok(Quoted) => Quoted,

		Err(_) => "\"\"".to_string(),
	}
}

/// Post one payload with `curl`, through the one command seam.
fn Post(LandRoot:&Path, URL:&str, Payload:&str) -> Type<()> {
	let Done = Command::Run::Fn(
		"curl",
		&[
			"--silent",
			"--show-error",
			"--max-time",
			"3",
			"-H",
			"Content-Type: application/json",
			"-d",
			Payload,
			URL,
		],
		LandRoot,
	)?;

	match Done.Code {
		0 => Ok(()),

		_ => Err(Enum::Command(format!("curl: {}", Done.Stderr.trim()))),
	}
}
