//! # Derive::Reverse::Extract: read the committed policy table and proxy facts
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str) -> Result<Policy::Struct, Vec<String>>`: read
//!   each `export const <Name>: <type> = <JSON>;` value of
//!   `ReversePolicy.ts` as JSON: `RouteFacts`, `LegacyAliasGroups` (flattened
//!   to its `Methods`), `DynamicShapeTargets`, `DynamicProxyTargets` and
//!   `DynamicSenderReasons` (its keys).
//! - `Shapes(Text:&str, Path:&str) -> Result<BTreeSet<String>, Vec<String>>`:
//!   read the Rest `proxies.json` array and return every `ExtHost*` proxy ID
//!   plus every `ExtHost*` interface name with `Shape` removed, so the
//!   hand-table spellings (`ExtHostChatAgents2`,
//!   `ExtHostLanguageModelTools`) validate against the interface facts.
//! - `MUST` read only the named top-level `export const` values; the file's
//!   TypeScript type annotations are skipped up to the `=` assignment.
//! - Refuses a missing value, a malformed JSON body, a non-array
//!   `proxies.json`, or a row without a string `ID`/`Interface` as
//!   `Err(Vec<String>)` prefixed with `Path` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The JSON scanner is bracket/quote aware but not a TypeScript parser; it
//!   assumes each consumed value is a JSON array or object and that no
//!   top-level type annotation contains ` = `.
//! - Does not read the audit-only `WorkbenchOnly*` entries.
//! - Does not validate route facts; `Derive::Reverse::Fn` owns validation.
//!
//! Because: the policy table is authored as TypeScript for the audit and as
//! JSON values for the generator, so one committed file serves both without a
//! second parser dependency.

use std::collections::{BTreeMap, BTreeSet};

use serde::de::DeserializeOwned;

use super::Project::{Policy, Route};

/// Read the committed policy table.
///
/// # Errors
///
/// Returns `Err` when a named value is missing or is not valid JSON for its
/// expected type.
pub fn Fn(Text:&str, Path:&str) -> Result<Policy::Struct, Vec<String>> {
	let RouteFacts:Vec<Route::Fact> = Parse(Text, "RouteFacts")
		.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	let Groups:Vec<serde_json::Value> = Parse(Text, "LegacyAliasGroups")
		.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	let mut LegacyAlias:Vec<String> = Vec::new();

	for Group in Groups {
		let Methods = match Group.get("Methods").and_then(|Each| Each.as_array()) {
			Some(Each) => Each,

			None => continue,
		};

		for Method in Methods {
			if let Some(Value) = Method.as_str() {
				LegacyAlias.push(Value.to_string());
			}
		}
	}

	let DynamicShape:BTreeMap<String, Vec<String>> =
		Parse(Text, "DynamicShapeTargets")
			.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	let DynamicProxy:BTreeMap<String, Vec<String>> =
		Parse(Text, "DynamicProxyTargets")
			.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	let DynamicSenderReasons:BTreeMap<String, String> =
		Parse(Text, "DynamicSenderReasons")
			.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	let DynamicSenders:Vec<String> =
		DynamicSenderReasons.keys().cloned().collect();

	Ok(Policy::Struct {
		RouteFacts,

		LegacyAlias,

		DynamicShape,

		DynamicProxy,

		DynamicSenders,
	})
}

/// Read the `ExtHost*` proxy shape names from the Rest `proxies.json` array.
///
/// # Errors
///
/// Returns `Err` when the text is not a JSON array or a row is not an object.
pub fn Shapes(Text:&str, Path:&str) -> Result<BTreeSet<String>, Vec<String>> {
	let Value:serde_json::Value = serde_json::from_str(Text)
		.map_err(|Each| vec![format!("{Path}: not JSON: {Each}")])?;

	let Rows = match Value.as_array() {
		Some(Each) => Each,

		None => {
			return Err(vec![format!("{Path}: not a JSON array")]);
		},
	};

	let mut Out:BTreeSet<String> = BTreeSet::new();

	for Row in Rows {
		if !Row.is_object() {
			return Err(vec![format!("{Path}: row is not an object")]);
		}

		if let Some(ID) = Row.get("ID").and_then(|Each| Each.as_str()) {
			if ID.starts_with("ExtHost") {
				Out.insert(ID.to_string());
			}
		}

		if let Some(Interface) = Row.get("Interface").and_then(|Each| Each.as_str())
		{
			if Interface.starts_with("ExtHost") {
				Out.insert(Interface.replace("Shape", ""));
			}
		}
	}

	Ok(Out)
}

/// Parse one named top-level JSON value out of the TypeScript policy table.
fn Parse<T:DeserializeOwned>(Text:&str, Name:&str) -> Result<T, String> {
	let Body = Json(Text, Name)
		.ok_or_else(|| format!("no `export const {Name}` JSON value"))?;

	serde_json::from_str(Body).map_err(|Each| format!("`{Name}` is not JSON: {Each}"))
}

/// Locate one named top-level `export const <Name>` JSON array/object body.
fn Json<'a>(Text:&'a str, Name:&str) -> Option<&'a str> {
	let Marker = format!("export const {Name}");

	let Start = Text.find(Marker.as_str())?;

	let After = &Text[Start + Marker.len()..];

	let Equal = After.find(" = ")?;

	let Rest = &After[Equal + 3..];

	let Begin = Rest.find(|Each:char| !Each.is_whitespace())?;

	let Open = Rest[Begin..].chars().next()?;

	if Open != '[' && Open != '{' {
		return None;
	}

	let mut Depth:i32 = 0;

	let mut InString = false;

	let mut Escape = false;

	for (Index, Char) in Rest.char_indices() {
		if Index < Begin {
			continue;
		}

		if InString {
			if Escape {
				Escape = false;

				continue;
			}

			match Char {
				'\\' => Escape = true,

				'"' => InString = false,

				_ => {},
			}

			continue;
		}

		match Char {
			'"' => InString = true,

			'[' | '{' => Depth += 1,

			']' | '}' => {
				Depth -= 1;

				if Depth == 0 {
					return Some(&Rest[Begin..Index + Char.len_utf8()]);
				}
			},

			_ => {},
		}
	}

	None
}
