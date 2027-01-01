//! # Scenario::ProductionParity::Binding: package/process/extension binding gate
//!
//! ## Contract
//!
//! - `Request`: the binding expectations for one parity report: optional
//!   expected executable SHA-256, expected process id, expected effective
//!   extension root, the observed process id (when a launch/attach recorded
//!   one), whether the real Prettier manifest is required and whether a real
//!   launch must have been executed.
//! - `Evaluate(Package, Extensions, Request) -> Gate`: checks the package
//!   observation (`ProductionParity::Inspect_Package`), the extension
//!   observation (`ProductionParity::Read_Extension_Directory`) and the
//!   request, returning `Pass`, the failed check names in check order, every
//!   check outcome and a JSON value suitable for the parity report.
//! - `MUST` never launch, stop or modify a process; it is pure data validation
//!   over observations already captured by the runner.
//!
//! ## Limits
//!
//! - The live PID is supplied by the caller (`Request::Process_ID`); the plan
//!   lane launches nothing and therefore records `processID: null` unless a
//!   real launch adapter captured one.

/// One binding expectation.
#[derive(Clone, Debug, Default)]
pub struct Request {
	/// Expected executable SHA-256 (hex, case-insensitive).
	pub Expected_SHA256: Option<String>,

	/// Expected process id.
	pub Expected_PID: Option<u32>,

	/// Expected effective extension root.
	pub Expected_Extension_Root: Option<String>,

	/// Whether the real Prettier extension manifest must be valid.
	pub Require_Prettier: bool,

	/// Whether a real launch must have been executed.
	pub Require_Launch: bool,

	/// Observed process id from the launch/attach adapter, when available.
	pub Process_ID: Option<u32>,
}

/// One binding gate outcome.
#[derive(Clone, Debug, PartialEq)]
pub struct Gate {
	/// Whether every check passed.
	pub Pass: bool,

	/// Failed check names in check order.
	pub Failed: Vec<String>,

	/// Every check name with its boolean outcome, in check order.
	pub Checks: Vec<(String, bool)>,

	/// JSON projection recorded in the parity report.
	pub Value: Value,
}

/// Normalizes one path for binding comparison.
fn Normalize_Path(Text: &str) -> String {
	Text.trim().replace('\\', "/").trim_end_matches('/').to_ascii_lowercase()
}

/// Whether two hashes are non-empty and equal ignoring case.
fn Same_Hash(Left: &str, Right: &str) -> bool {
	!Left.is_empty() && !Right.is_empty() && Left.eq_ignore_ascii_case(Right)
}

fn Record(
	Name: &str,

	Pass: bool,

	Checks: &mut Vec<(String, bool)>,

	Failed: &mut Vec<String>,
) {
	Checks.push((Name.to_string(), Pass));

	if !Pass {
		Failed.push(Name.to_string());
	}
}

/// Evaluates the package/process/extension binding gate.
pub fn Evaluate(
	Package: &Value,

	Extensions: &Value,

	Request: &Request,
) -> Gate {
	let mut Checks: Vec<(String, bool)> = Vec::new();

	let mut Failed: Vec<String> = Vec::new();

	Record(
		"executableExists",
		Package
			.get("executableExists")
			.and_then(Value::as_bool)
			.unwrap_or(false),
		&mut Checks,
		&mut Failed,
	);

	let Executable_SHA = Package
		.get("executableSHA256")
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	Record(
		"executableSHA256Recorded",
		!Executable_SHA.is_empty(),
		&mut Checks,
		&mut Failed,
	);

	let Declared = Package
		.get("build")
		.and_then(|Build| Build.get("declaredExecutableSHA256"))
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	if !Declared.is_empty() {
		Record(
			"declaredSHA256Matches",
			Same_Hash(&Declared, &Executable_SHA),
			&mut Checks,
			&mut Failed,
		);
	}

	if let Some(Expected) = &Request.Expected_SHA256 {
		Record(
			"expectedSHA256Matches",
			Same_Hash(Expected, &Executable_SHA),
			&mut Checks,
			&mut Failed,
		);
	}

	if Request.Require_Launch {
		Record(
			"launchExecuted",
			Package
				.get("launchExecuted")
				.and_then(Value::as_bool)
				.unwrap_or(false),
			&mut Checks,
			&mut Failed,
		);
	}

	let Observed_Process_ID = Request.Process_ID.or_else(|| {
		Package
			.get("processID")
			.and_then(Value::as_u64)
			.or_else(|| Package.get("processId").and_then(Value::as_u64))
			.map(|Value| Value as u32)
	});

	if let Some(Expected) = Request.Expected_PID {
		Record(
			"processIDRecorded",
			Observed_Process_ID.is_some(),
			&mut Checks,
			&mut Failed,
		);

		Record(
			"processIDMatchesExpected",
			Observed_Process_ID == Some(Expected),
			&mut Checks,
			&mut Failed,
		);
	} else if let Some(Observed) = Observed_Process_ID {
		Record("processIDRecorded", Observed > 0, &mut Checks, &mut Failed);
	}

	Record(
		"extensionDirectoryExists",
		Extensions.get("exists").and_then(Value::as_bool).unwrap_or(false),
		&mut Checks,
		&mut Failed,
	);

	let Prettier_Valid = Extensions
		.get("prettierExtensionValid")
		.and_then(Value::as_bool)
		.unwrap_or(false);

	if Request.Require_Prettier {
		Record(
			"prettierExtensionValid",
			Prettier_Valid,
			&mut Checks,
			&mut Failed,
		);
	}

	if let Some(Expected_Root) = &Request.Expected_Extension_Root {
		let Directory =
			Extensions.get("directory").and_then(Value::as_str).unwrap_or("");

		Record(
			"effectiveExtensionRootMatches",
			Normalize_Path(Expected_Root) == Normalize_Path(Directory),
			&mut Checks,
			&mut Failed,
		);
	}

	let Pass = Failed.is_empty();

	let Check_Map: serde_json::Map<String, Value> = Checks
		.iter()
		.map(|(Name, Passed)| {
			(Name.clone(), serde_json::json!({"pass": Passed}))
		})
		.collect();

	let Value = serde_json::json!({
		"checks": Check_Map,
		"declaredExecutableSHA256": if Declared.is_empty() { Value::Null } else { Value::String(Declared.clone()) },
		"effectiveExtensionRoot": Extensions.get("directory").cloned().unwrap_or(Value::Null),
		"executableSHA256": if Executable_SHA.is_empty() { Value::Null } else { Value::String(Executable_SHA.clone()) },
		"expectedPID": Request.Expected_PID,
		"expectedSHA256": Request.Expected_SHA256,
		"failed": Failed,
		"pass": Pass,
		"prettierExtensionValid": Prettier_Valid,
		"prettierExtensionVersion": Extensions.get("prettierExtensionVersion").cloned().unwrap_or(Value::Null),
		"processID": Observed_Process_ID,
		"requireLaunch": Request.Require_Launch,
		"requirePrettier": Request.Require_Prettier,
	});

	Gate { Pass, Failed, Checks, Value }
}

// Canonical ScenarioRequest Container kind (`Body = Request`).
Carrier::Define_Container_Kind!(
	RequestKind,
	"ScenarioRequest",
	Request,
	Columns = [
		"Expected_SHA256",
		"Expected_PID",
		"Expected_Extension_Root",
		"Require_Prettier",
		"Require_Launch",
		"Process_ID"
	]
);

/// Canonical Container row for one Request.
pub type RequestContainer = Carrier::Row<RequestKind>;

impl Request {
	/// Wraps this Request row as one canonical Container row.
	pub fn As_Container(&self) -> RequestContainer {
		RequestContainer::From_Body(
			format!("ScenarioRequest:{}", self.Require_Prettier),
			self.clone(),
		)
	}
}

// Canonical ScenarioGate Container kind (`Body = Gate`).
Carrier::Define_Container_Kind!(
	GateKind,
	"ScenarioGate",
	Gate,
	Columns = ["Pass", "Failed", "Checks", "Value"]
);

/// Canonical Container row for one Gate.
pub type GateContainer = Carrier::Row<GateKind>;

impl Gate {
	/// Wraps this Gate row as one canonical Container row.
	pub fn As_Container(&self) -> GateContainer {
		GateContainer::From_Body(
			format!("ScenarioGate:{}", self.Pass),
			self.clone(),
		)
	}
}

use serde_json::Value;
