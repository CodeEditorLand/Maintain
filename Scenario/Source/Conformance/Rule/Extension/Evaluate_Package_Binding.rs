//! # Scenario::Conformance::Rule::Extension::Evaluate_Package_Binding: evaluate the package-binding invariant

/// Evaluate the package-binding invariant.
pub(in super::super) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Package_Observation: &str,

	Extension_Observation: &str,

	Planned_Observation: &str,

	Expected_SHA256: Option<&str>,

	Expected_PID: Option<u32>,

	Expected_Extension_Root: Option<&str>,

	Require_Prettier: bool,

	Require_Launch: bool,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"executableExists": true,
		"executableSHA256": "recorded and matches declared/expected",
		"expectedExtensionRoot": Expected_Extension_Root,
		"expectedPID": Expected_PID,
		"expectedSHA256": Expected_SHA256,
		"requireLaunch": Require_Launch,
		"requirePrettier": Require_Prettier,
	});

	let Package = match Named_Observation(Observations, Package_Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Extensions =
		match Named_Observation(Observations, Extension_Observation) {
			Ok(Value) => Value,

			Err(Message) => return (Expected, Value::Null, false, Message),
		};

	let mut Problems: Vec<String> = Vec::new();

	if Bool_At(Package, "executableExists") != Some(true) {
		Problems.push(String::from("Mountain.exe missing"));
	}

	let Actual_SHA = Text_At(Package, "executableSHA256");

	if Actual_SHA.is_empty() {
		Problems.push(String::from("executableSHA256 missing"));
	}

	let Declared = Package
		.get("build")
		.and_then(|Build| Build.get("declaredExecutableSHA256"))
		.and_then(Value::as_str)
		.unwrap_or("");

	if !Declared.is_empty() && !Actual_SHA.eq_ignore_ascii_case(Declared) {
		Problems.push(format!(
			"declared SHA-256 `{Declared}` != actual `{Actual_SHA}`"
		));
	}

	if let Some(Expected_Hash) = Expected_SHA256 {
		if !Actual_SHA.eq_ignore_ascii_case(Expected_Hash) {
			Problems.push(format!(
				"expected SHA-256 `{Expected_Hash}` != actual `{Actual_SHA}`"
			));
		}
	}

	if Require_Launch && Bool_At(Package, "launchExecuted") != Some(true) {
		Problems.push(String::from(
			"launchExecuted=false cannot satisfy a required launch",
		));
	}

	if let Some(Expected) = Expected_PID {
		let Observed = Package
			.get("processID")
			.and_then(Value::as_u64)
			.or_else(|| Package.get("processId").and_then(Value::as_u64))
			.map(|Value| Value as u32);

		if Observed != Some(Expected) {
			Problems
				.push(format!("process id={Observed:?} (expected {Expected})"));
		}
	}

	if Bool_At(Extensions, "exists") != Some(true) {
		Problems.push(String::from("extension directory missing"));
	}

	let Prettier_Valid =
		Bool_At(Extensions, "prettierExtensionValid").unwrap_or(false);

	if Require_Prettier && !Prettier_Valid {
		Problems.push(String::from(
			"real Prettier extension manifest is missing or invalid",
		));
	}

	if let Some(Expected_Root) = Expected_Extension_Root {
		let Actual_Root = Text_At(Extensions, "directory");

		let Planned_Root = Observations
			.get(Planned_Observation)
			.map(|Planned| Text_At(Planned, "effectiveExtensionRoot"))
			.unwrap_or_default();

		if !(Normalize_Path(Expected_Root) == Normalize_Path(&Actual_Root)
			|| (!Planned_Root.is_empty()
				&& Normalize_Path(Expected_Root)
					== Normalize_Path(&Planned_Root)))
		{
			Problems.push(format!(
				"extension root `{Actual_Root}`/`{Planned_Root}` != expected `{Expected_Root}`"
			));
		}
	}

	Finalize(
		Expected,
		json!({
			"declaredExecutableSHA256": if Declared.is_empty() { Value::Null } else { Value::String(Declared.to_string()) },
			"executableSHA256": if Actual_SHA.is_empty() { Value::Null } else { Value::String(Actual_SHA.clone()) },
			"extensionDirectory": Text_At(Extensions, "directory"),
			"launchExecuted": Bool_At(Package, "launchExecuted"),
			"prettierExtensionPresent": Bool_At(Extensions, "prettierExtensionPresent"),
			"prettierExtensionValid": Prettier_Valid,
			"prettierExtensionVersion": Extensions.get("prettierExtensionVersion").cloned().unwrap_or(Value::Null),
		}),
		Problems,
	)
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use crate::Conformance::Observe::JSON::Bool_At::Fn as Bool_At;
use crate::Conformance::Rule::Finalize::Fn as Finalize;
use crate::Conformance::Observe::Named_Observation::Fn as Named_Observation;
use crate::Conformance::Observe::Text::Normalize_Path::Fn as Normalize_Path;
use crate::Conformance::Observe::JSON::Text_At::Fn as Text_At;
