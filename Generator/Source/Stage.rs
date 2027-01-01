//! # Stage: Maintain's structured stage telemetry bridge
//!
//! ## Contract
//!
//! - `Emit(Record)`: forwards one `Hosted::Stage::Record` to the shared
//!   `Console::Telemetry` point-event pipe (`land.build.stage`, tier `build`,
//!   gate false so the pipe's own `ConsoleTelemetry` switch decides transport)
//!   and then records it through `Hosted::Stage::Emit`, which stores it in the
//!   bounded ring and writes the canonical JSON line through the default sink.
//! - `Record(Stage, Owner, Measured, Detail)`: joins the measurement and
//!   outcome detail, emits the record and returns it.
//! - `Attributes(Record)`: stable `(key, value)` telemetry attributes for one
//!   stage record.
//! - `Digest_Derived_Rows(Rows)`: SHA-256 over the sorted key and typed value
//!   projection of `Store::Derived` rows for stages that publish derived rows
//!   instead of files.
//! - `Digest_File`, `Digest_Directory`: optional SHA-256 helpers over one file
//!   or one root-relative directory tree through the shared digest and
//!   certificate owners.
//! - Instrumentation is best-effort observation: a telemetry failure never
//!   changes a stage result or exit code.
//!
//! ## Limits
//!
//! - Does not decide cache hit/miss or why-rebuilt; the stage owner supplies
//!   those through `Hosted::Stage::Detail`.
//! - Does not own the record shape, measurement, digest canonicalization or
//!   bounded ring; `Hosted::Stage` owns all of those.
//! - Derived-row digests hash the typed `Debug` projection of row values; use
//!   `Hosted::Stage::Digest_Rows` for certificate digest rows.

/// Forward one stage record to Console telemetry and the shared Hosted ring.
pub fn Emit(Record: &Hosted::Stage::Record) {

	let Attributes = Attributes(Record);

	let Borrowed: Vec<(&str, &str)> =
		Attributes.iter().map(|(Key, Value)| (*Key, Value.as_str())).collect();

	Console::Telemetry::Emit::Events::Event_Gated::Fn(
		"land.build.stage",

		"build",

		&Borrowed,

		false,
	);

	let _ = Hosted::Stage::Emit(Record.clone());
}

/// Build, emit and return one stage record.
pub fn Record(
	Stage: &str,

	Owner: &str,

	Measured: Hosted::Stage::Measured,

	Detail: Hosted::Stage::Detail,
) -> Hosted::Stage::Record {

	let Record = Hosted::Stage::Record::From(Stage, Owner, Measured, Detail);

	Emit(&Record);

	Record
}

/// Stable telemetry attributes for one stage record.
pub fn Attributes(
	Record: &Hosted::Stage::Record,
) -> Vec<(&'static str, String)> {

	let mut Out: Vec<(&'static str, String)> = vec![
		("stage.name", Record.Stage.clone()),

		("stage.owner", Record.Owner.clone()),

		("stage.wallMilliseconds", Record.Wall_Millis.to_string()),

		("stage.cache", Record.Cache.As_Str().to_string()),

		("stage.whyRebuilt", Record.Why_Rebuilt.As_Str().to_string()),

		("stage.changed", Record.Changed.to_string()),

		("stage.success", Record.Success.to_string()),
	];

	if let Some(Value) = Record.CPU_Millis {
		Out.push(("stage.cpuMilliseconds", Value.to_string()));
	}

	if let Some(Value) = Record.Peak_Memory_Bytes {
		Out.push(("stage.peakMemoryBytes", Value.to_string()));
	}

	if let Some(Value) = &Record.Input_Digest {
		Out.push(("stage.inputDigest", Value.clone()));
	}

	if let Some(Value) = &Record.Output_Digest {
		Out.push(("stage.outputDigest", Value.clone()));
	}

	Out
}

/// SHA-256 over the sorted key and typed value projection of derived rows.
pub fn Digest_Derived_Rows(
	Rows: &[Store::Derived::Row::DerivedRowType],
) -> String {

	let mut Entries: Vec<String> = Rows
		.iter()
		.map(|Row| format!("{}\t{:?}", Row.Key, Row.Values))
		.collect();

	Entries.sort();

	let mut Material = String::from("land.stage-derived-rows/1\n");

	for Entry in Entries {
		Material.push_str(&Entry);

		Material.push('\n');
	}

	Hosted::Digest::Bytes::Fn(Material.as_bytes())
}

/// SHA-256 of one file when it is readable.
pub fn Digest_File(At: &std::path::Path) -> Option<String> {

	Hosted::Digest::File::Fn(At).ok()
}

/// SHA-256 of one root-relative directory tree when it is readable.
pub fn Digest_Directory(
	Root: &std::path::Path,

	Relative: &str,
) -> Option<String> {

	Hosted::Certificate::DigestRow::From_Directory(Root, Relative)
		.ok()
		.map(|Row| Row.SHA256)
}
