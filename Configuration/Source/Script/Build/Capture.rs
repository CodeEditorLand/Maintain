//! # Script::Build::Capture: record one telemetry event over HTTP
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <Event>, <Properties>, <DryRun>) -> Type<()>`: reads the
//!   resolved environment, builds one OTLP span payload and posts it with
//!   `curl` through `Runtime::Command`.
//! - `MUST` refuse a missing or empty `<Event>` (mechanism: `Enum::Refused` in
//!   `Fn`).
//! - `MUST` skip with a printed reason when `Capture` is `false`, `0` or `off`
//!   (mechanism: `Support::Allowed::Fn` in `Fn`).
//! - `MUST` refuse a property that is not `key=value` (mechanism:
//!   `Enum::Refused` in `Encode::JSONAttributes::Fn`).
//! - `MUST NOT` start `curl` when `<DryRun>` is true: the payload is printed
//!   and `Encode::Post::Fn` is not called.
//! - `MUST` route the post through `Runtime::Command` (mechanism:
//!   `Encode::Post::Fn` calls `Command::Run::Fn`).
//!
//! ## Limits
//!
//! - Does not use a native HTTP client: the transport is `curl`, and the module
//!   does not make that dependency decision.
//! - Does not guarantee delivery: a non-zero `curl` exit is reported as
//!   `Enum::Command`, and an HTTP error status is not inspected.
//! - PostHog is decommissioned; only OTLP (`Pipe`, default
//!   `Common::Telemetry::Configuration::Defaults::Default_Pipe::Const` + `/v1/traces`) is sent.
//!
//! Because: this crate has no HTTP client, so the payload builder is native
//! and the transport stays behind the one command seam.

pub mod Encode;

pub mod Support;

/// Record one telemetry span over HTTP.
///
/// # Errors
///
/// Returns `Enum::Refused` when `<Event>` is missing or empty, when a
/// property is not `key=value`, or when the environment cannot be resolved;
/// returns `Enum::Command` when `curl` cannot start or exits non-zero.
pub fn Fn(
	LandRoot: &Path,

	Event: Option<&str>,

	Properties: &[String],

	DryRun: bool,
) -> ErrorResultType<()> {
	let Event = match Event {
		Some(Event) if !Event.is_empty() => Event,

		_ => {
			return Err(RuntimeErrorEnum::Refused(
				"capture needs --event".to_string(),
			));
		},
	};

	let Environment = Product::Environment::Fn::Fn(LandRoot)?;

	if !crate::Script::Build::Capture::Support::Allowed::Fn(&Environment) {
		println!("capture\tskipped\tCapture is off");

		return Ok(());
	}

	let Endpoint = match M!(Environment |> Key("Pipe")) {
		Some(Pipe) if !Pipe.is_empty() => Pipe.clone(),

		_ => format!("{}/v1/traces", Common::Telemetry::Configuration::Defaults::Default_Pipe::Const),
	};

	let Trace = crate::Script::Build::Capture::Support::TraceID::Fn();

	let Span = format!("{:0>16}", &Trace[..16]);

	let Now = Hosted::Time::Now_Nanos::Fn();

	let Payload = format!(
		concat!(
			"{{\"resourceSpans\":[{{\"resource\":{{\"attributes\":[",
			"{{\"key\":\"service.name\",\"value\":{{\"stringValue\":",
			"\"land-maintain\"}}}}]}},\"scopeSpans\":[{{\"scope\":",
			"{{\"name\":\"Maintain::Script::Build::Capture\"}},\"spans\":[",
			"{{\"traceId\":\"{}\",\"spanId\":\"{}\",\"name\":{},\"kind\":1,",
			"\"startTimeUnixNano\":\"{}\",\"endTimeUnixNano\":\"{}\",",
			"\"attributes\":[{}]}}]}}]}}]}}"
		),
		Trace,
		Span,
		crate::Script::Build::Capture::Encode::Quote::Fn(Event),
		Now,
		Now,
		crate::Script::Build::Capture::Encode::JSONAttributes::Fn(Properties)?
	);

	let URL = Endpoint;

	println!("capture\tevent\t{}", Event);

	println!("capture\turl\t{}", URL);

	match DryRun {
		true => {
			println!("capture\tpayload\t{}", Payload);

			Ok(())
		},

		false => {
			crate::Script::Build::Capture::Encode::Post::Fn(
				LandRoot, &URL, &Payload,
			)
		},
	}
}

use std::{io::Read, path::Path};

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::CodegenProduct::Product;
use ::Runtime::Command;
