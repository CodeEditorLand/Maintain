//! # Derivation::TestBuild::Check_Test_Programs: one helper leaf of the test-build contract
//!
//! ## Contract
//!
//! - `Fn`: the former `TestBuild::Check_Test_Programs` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Derivation::TestBuild` router; contract behavior is unchanged.

/// Validate the element-local test program declarations (Rest build program,
/// Mountain/Cocoon consumers) and their default-off gating.
pub(super) fn Fn(Root: &Path, Problems: &mut Vec<String>) -> usize {
	let mut Seen_IDs: BBTreeSet<String> = BBTreeSet::new();

	let mut Total = 0usize;

	let mut Rest_Build_Found = false;

	for (Element, Relative) in {
		let Eliminated: [(&str, &str); 3] = [
			("Rest", Rest_Program_Relative),
			("Mountain", Mountain_Program_Relative),
			("Cocoon", Cocoon_Program_Relative),
		];

		Eliminated
	} {
		let Handle = match std::fs::File::open(Root.join(Relative)) {
			Ok(Handle) => Handle,

			Err(Why) => {
				Problems.push(format!(
					"test-program-unreadable: {Element} `{Relative}`: {Why}"
				));

				continue;
			},
		};

		let JSON: serde_json::Value =
			match serde_json::from_reader(std::io::BufReader::new(Handle)) {
				Ok(Value) => Value,

				Err(Why) => {
					Problems.push(format!(
						"test-program-invalid-json: {Element} `{Relative}`: {Why}"
					));

					continue;
				},
			};

		if Program_String(&JSON, "schema") != Test_Program_Schema {
			Problems.push(format!(
				"test-program-schema: {Element} schema `{}` is not \
				 `{Test_Program_Schema}`",
				Program_String(&JSON, "schema")
			));
		}

		if Program_String(&JSON, "element") != Element {
			Problems.push(format!(
				"test-program-element: {Element} declares element `{}`",
				Program_String(&JSON, "element")
			));
		}

		let Programs =
			match JSON.get("programs").and_then(serde_json::Value::as_array) {
				Some(Programs) if !Programs.is_empty() => Programs,

				_ => {
					Problems.push(format!(
						"test-program-list: {Element} has no non-empty `programs` \
					 array"
					));

					continue;
				},
			};

		let mut Consumer = false;

		for (Index, Program) in Programs.iter().enumerate() {
			Total += 1;

			let ID = Program_String(Program, "id");

			let Label = if ID.is_empty() {
				format!("{Element}.programs[{Index}]")
			} else {
				ID.to_string()
			};

			if ID.is_empty() {
				Problems.push(format!(
					"test-program-id: {Label}: `id` must be a non-empty string"
				));
			} else if !Seen_IDs.insert(ID.to_string()) {
				Problems.push(format!(
					"test-program-duplicate-id: `{ID}` is declared more than once"
				));
			}

			if Program_String(Program, "kind").is_empty() {
				Problems.push(format!(
					"test-program-kind: {Label}: `kind` must be a non-empty \
					 string"
				));
			}

			if Program_String(Program, "owner") != Element {
				Problems.push(format!(
					"test-program-owner: {Label}: owner `{}` is not `{Element}`",
					Program_String(Program, "owner")
				));
			}

			if Program_String(Program, "gate").is_empty() {
				Problems.push(format!(
					"test-program-gate: {Label}: `gate` must be a non-empty \
					 string"
				));
			}

			match Program.get("default").and_then(serde_json::Value::as_bool) {
				Some(false) => {},

				Some(true) => {
					Problems.push(format!(
						"test-program-default-on: {Label}: every test program \
					 must declare `default: false`"
					))
				},

				None => {
					Problems.push(format!(
						"test-program-default-missing: {Label}: `default` must be \
					 the boolean false"
					))
				},
			}

			if Element == "Rest" && ID == Rest_Build_Program_ID {
				Rest_Build_Found = true;

				if Program_String(Program, "kind") != "build" {
					Problems.push(format!(
						"test-program-rest-build: {Label}: kind must be `build`"
					));
				}

				if Program_String(Program, "feature") != "TestStage" {
					Problems.push(format!(
						"test-program-rest-build: {Label}: feature must be \
						 `TestStage`"
					));
				}

				if Program_String(Program, "gate") != "LandTestMode=1" {
					Problems.push(format!(
						"test-program-rest-build: {Label}: gate must be \
						 `LandTestMode=1`"
					));
				}

				if !Program
					.get("featureGate")
					.and_then(serde_json::Value::as_object)
					.is_some_and(|Gate| {
						Gate.get("cargo").and_then(serde_json::Value::as_str)
							== Some("TestStage")
							&& Gate
								.get("default")
								.and_then(serde_json::Value::as_bool)
								== Some(false)
							&& Gate
								.get("env")
								.and_then(serde_json::Value::as_str)
								== Some("LandTestMode")
					}) {
					Problems.push(format!(
						"test-program-rest-build: {Label}: featureGate must be \
						 {{ cargo: TestStage, default: false, env: \
						 LandTestMode }}"
					));
				}

				if Program_String(Program, "artifact")
					!= Build_Artifact_Relative
				{
					Problems.push(format!(
						"test-program-rest-build: {Label}: artifact must be \
						 `{Build_Artifact_Relative}`"
					));
				}

				if Program_String(Program, "certificate")
					!= Build_Certificate_Relative
				{
					Problems.push(format!(
						"test-program-rest-build: {Label}: certificate must be \
						 `{Build_Certificate_Relative}`"
					));
				}

				if Program_String(Program, "certificatePolicy") != "BuildOnly" {
					Problems.push(format!(
						"test-program-rest-build: {Label}: certificatePolicy \
						 must be `BuildOnly`"
					));
				}

				if !Program
					.get("schemas")
					.and_then(serde_json::Value::as_object)
					.is_some_and(|Schemas| {
						Schemas
							.get("artifact")
							.and_then(serde_json::Value::as_u64)
							== Some(1)
							&& Schemas
								.get("manifest")
								.and_then(serde_json::Value::as_u64)
								== Some(2)
							&& Schemas
								.get("runtime")
								.and_then(serde_json::Value::as_u64)
								== Some(1)
							&& Schemas
								.get("certificate")
								.and_then(serde_json::Value::as_str)
								== Some("Land.Certificate/1")
					}) {
					Problems.push(format!(
						"test-program-rest-build: {Label}: schemas must be \
						 artifact 1, manifest 2, runtime 1, certificate \
						 Land.Certificate/1"
					));
				}

				if !Program
					.get("consumers")
					.and_then(serde_json::Value::as_array)
					.is_some_and(|Items| {
						Items
							.iter()
							.any(|Item| Item.as_str() == Some("Mountain"))
							&& Items
								.iter()
								.any(|Item| Item.as_str() == Some("Cocoon"))
					}) {
					Problems.push(format!(
						"test-program-rest-build: {Label}: consumers must \
						 include Mountain and Cocoon"
					));
				}
			}

			if Element != "Rest" {
				if Program
					.get("consumes")
					.and_then(serde_json::Value::as_object)
					.is_some_and(|Consumes| {
						Consumes
							.get("manifest")
							.and_then(serde_json::Value::as_str)
							== Some("out/vs/land-test/manifest.json")
							&& Consumes
								.get("artifact")
								.and_then(serde_json::Value::as_str)
								== Some(Build_Artifact_Relative)
							&& Consumes
								.get("runtime")
								.and_then(serde_json::Value::as_str)
								== Some("test-runtime.json")
							&& Consumes
								.get("schema")
								.and_then(serde_json::Value::as_object)
								.is_some_and(|Schema| {
									Schema
										.get("manifest")
										.and_then(serde_json::Value::as_u64)
										== Some(2)
										&& Schema
											.get("artifact")
											.and_then(serde_json::Value::as_u64)
											== Some(1)
										&& Schema
											.get("runtime")
											.and_then(serde_json::Value::as_u64)
											== Some(1)
								})
					}) {
					Consumer = true;
				}
			}
		}

		if Element != "Rest" && !Consumer {
			Problems.push(format!(
				"test-program-consumer-missing: {Element} declares no program \
				 consuming `{Build_Artifact_Relative}` with manifest/runtime \
				 schemas 2/1/1"
			));
		}
	}

	if !Rest_Build_Found {
		Problems.push(format!(
			"test-program-rest-build-missing: no Rest program declares id \
			 `{Rest_Build_Program_ID}`"
		));
	}

	Total
}


use super::Program_String::Fn as Program_String;
use super::Rest_Program_Relative::Const as Rest_Program_Relative;
use super::Mountain_Program_Relative::Const as Mountain_Program_Relative;
use super::Cocoon_Program_Relative::Const as Cocoon_Program_Relative;
use super::Test_Program_Schema::Const as Test_Program_Schema;
use super::Rest_Build_Program_ID::Const as Rest_Build_Program_ID;
use super::Build_Artifact_Relative::Const as Build_Artifact_Relative;
use super::Build_Certificate_Relative::Const as Build_Certificate_Relative;

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Hosted::{
	Certificate::Invariant,
	Derivation::{
		Artifact,
		Certificate,
		Context,
		Domain as DerivationDomain,
		Error,
		Finding,
		Fingerprint,
		Machine,
		Severity,
	},
};
