//! # Derivation::TestBuild::Check_Package: one helper leaf of the test-build contract
//!
//! ## Contract
//!
//! - `Fn`: the former `TestBuild::Check_Package` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Derivation::TestBuild` router; contract behavior is unchanged.

/// Validate root `package.json` test pins, scripts and lifecycle isolation.
pub(super) fn Fn(Source: &str, Problems: &mut Vec<String>) -> (usize, usize) {
	let JSON: serde_json::Value = match serde_json::from_str(Source) {
		Ok(Value) => Value,

		Err(Why) => {
			Problems.push(format!(
				"package-json-invalid: root package.json is not valid JSON: \
				 {Why}"
			));

			return (0, 0);
		},
	};

	let Dev =
		JSON.get("devDependencies").and_then(serde_json::Value::as_object);

	let Deps = JSON.get("dependencies").and_then(serde_json::Value::as_object);

	let Scripts = JSON.get("scripts").and_then(serde_json::Value::as_object);

	let mut Pinned = 0usize;

	for (Name, Version) in TEST_DEV_DEPENDENCIES {
		match Dev
			.and_then(|Map| Map.get(*Name))
			.and_then(serde_json::Value::as_str)
		{
			Some(Actual) if Actual == *Version => Pinned += 1,

			Some(Actual) => {
				Problems.push(format!(
					"test-dependency-drift: devDependencies[{Name}] is \
				 `{Actual}`, expected `{Version}`"
				))
			},

			None => {
				Problems.push(format!(
					"test-dependency-missing: devDependencies[{Name}] must be \
				 pinned to `{Version}`"
				))
			},
		}

		if Deps.is_some_and(|Map| Map.contains_key(*Name)) {
			Problems.push(format!(
				"test-dependency-product-leak: `{Name}` must stay a \
				 devDependency, not a product dependency"
			));
		}
	}

	let mut Present = 0usize;

	for (Name, Command) in TEST_SCRIPTS {
		match Scripts
			.and_then(|Map| Map.get(*Name))
			.and_then(serde_json::Value::as_str)
		{
			Some(Actual) if Actual == *Command => Present += 1,

			Some(Actual) => {
				Problems.push(format!(
					"test-script-drift: scripts[{Name}] is `{Actual}`, expected \
				 `{Command}`"
				))
			},

			None => {
				Problems.push(format!(
					"test-script-missing: scripts[{Name}] must be `{Command}`"
				))
			},
		}
	}

	if let Some(Map) = Scripts {
		for Name in LIFECYCLE_SCRIPTS {
			if let Some(Command) =
				Map.get(*Name).and_then(serde_json::Value::as_str)
			{
				if LIFECYCLE_FORBIDDEN_TOKENS
					.iter()
					.any(|Token| Command.contains(Token))
				{
					Problems.push(format!(
						"test-lifecycle-hook: scripts[{Name}] must not run \
						 upstream tests or enable test staging: `{Command}`"
					));
				}
			}
		}
	}

	(Pinned, Present)
}


use super::Test_Dev_Dependencies::Const as TEST_DEV_DEPENDENCIES;
use super::Test_Scripts::Const as TEST_SCRIPTS;
use super::Lifecycle_Scripts::Const as LIFECYCLE_SCRIPTS;
use super::Lifecycle_Forbidden_Tokens::Const as LIFECYCLE_FORBIDDEN_TOKENS;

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
