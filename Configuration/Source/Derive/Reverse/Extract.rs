//! # Derive::Reverse::Extract: read the authored policy table
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str) -> Result<Policy::Struct, Vec<String>>`: read
//!   each `export const <Name>: <type> = <JSON>;` authored value of
//!   `ReversePolicy.ts`: `RouteKeyGroups` (the keys with no sender witness and
//!   their reasons), `RouteBindings` (authored `Shape`/`Proxy` targets and
//!   reasons), `RouteKindOverrides` (authored route kinds and reasons),
//!   `LegacyAliasGroups` (flattened to its `Methods`), `DynamicShapeTargets`,
//!   `DynamicProxyTargets`, `IntentionalUnmappedSenders` and
//!   `DynamicSenderReasons` (its keys).
//! - `MUST` read only the named top-level `export const` values; the file's
//!   TypeScript type annotations are skipped up to the `=` assignment.
//! - `MUST` refuse an empty reason, an empty key, an empty shape or proxy, an
//!   empty kind list, an unknown kind, or a duplicate entry as
//!   `Err(Vec<String>)` prefixed with `Path` (mechanism: `Result`).
//! - `MUST NOT` read the generated `RouteFacts` export: it is a codegen output,
//!   not a derivation input.
//!
//! ## Limits
//!
//! - The JSON scanner is bracket/quote aware but not a TypeScript parser; it
//!   assumes each consumed value is a JSON array or object and that no
//!   top-level type annotation contains ` = `.
//! - Does not read the audit-only `WorkbenchOnly*` entries,
//!   `TierChannelPrefixes`, `ProtocolShapeAliases` or
//!   `UnmappedProtocolMethods`; the protocol-facts audit in
//!   `Cocoon/Test/Protocol/ReverseAudit.test.ts` owns them.
//! - Does not validate route keys against the protocol facts; `Derive::Reverse`
//!   owns that validation.
//!
//! Because: the authored policy is TypeScript for the audit and JSON values for
//! the generator, so one committed file serves both without a second parser
//! dependency.

use std::collections::BTreeMap;

use serde::de::DeserializeOwned;

use super::Project::Policy;

/// One `RouteKeyGroups` entry: a reason and the keys it allowlists.
#[derive(serde::Deserialize)]
struct KeyGroup {
	Reason:String,

	Keys:Vec<String>,
}

/// One `RouteBindings` route row.
#[derive(serde::Deserialize)]
struct BindingRow {
	Key:String,

	Shape:String,

	Proxy:String,
}

/// One `RouteBindings` group: a reason and the authored targets it covers.
#[derive(serde::Deserialize)]
struct BindingGroup {
	Reason:String,

	Routes:Vec<BindingRow>,
}

/// One `RouteKindOverrides` route row.
#[derive(serde::Deserialize)]
struct KindRow {
	Key:String,

	Kinds:Vec<String>,
}

/// One `RouteKindOverrides` group: a reason and the authored kinds it covers.
#[derive(serde::Deserialize)]
struct KindGroup {
	Reason:String,

	Routes:Vec<KindRow>,
}

/// One `LegacyAliasGroups` entry.
#[derive(serde::Deserialize)]
struct LegacyGroup {
	Methods:Vec<String>,

	Reason:String,
}

/// Read the authored policy table.
///
/// # Errors
///
/// Returns `Err` when a named value is missing, is not valid JSON for its
/// expected type, or contains an empty or duplicate entry.
pub fn Fn(Text:&str, Path:&str) -> Result<Policy::Struct, Vec<String>> {
	let mut RouteKeys:BTreeMap<String, String> = BTreeMap::new();

	let KeyGroups:Vec<KeyGroup> = Parse(Text, "RouteKeyGroups")
		.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	for Group in KeyGroups {
		if Group.Reason.trim().is_empty() {
			return Err(vec![format!(
				"{Path}: RouteKeyGroups has an empty reason"
			)]);
		}

		for Key in Group.Keys {
			if Key.is_empty() {
				return Err(vec![format!(
					"{Path}: RouteKeyGroups has an empty key"
				)]);
			}

			if RouteKeys.insert(Key.clone(), Group.Reason.clone()).is_some() {
				return Err(vec![format!(
					"{Path}: duplicate RouteKeyGroups key `{Key}`"
				)]);
			}
		}
	}

	let mut RouteBindings:BTreeMap<String, Policy::Binding> = BTreeMap::new();

	let BindingGroups:Vec<BindingGroup> = Parse(Text, "RouteBindings")
		.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	for Group in BindingGroups {
		if Group.Reason.trim().is_empty() {
			return Err(vec![format!(
				"{Path}: RouteBindings has an empty reason"
			)]);
		}

		for Row in Group.Routes {
			if Row.Key.is_empty()
				|| Row.Shape.is_empty()
				|| Row.Proxy.is_empty()
			{
				return Err(vec![format!(
					"{Path}: RouteBindings has an empty key, shape or proxy"
				)]);
			}

			let Entry = Policy::Binding {
				Shape:Row.Shape,

				Proxy:Row.Proxy,

				Reason:Group.Reason.clone(),
			};

			if RouteBindings.insert(Row.Key.clone(), Entry).is_some() {
				return Err(vec![format!(
					"{Path}: duplicate RouteBindings key `{}`",
					Row.Key
				)]);
			}
		}
	}

	let mut RouteKinds:BTreeMap<String, Policy::Kind> = BTreeMap::new();

	let KindGroups:Vec<KindGroup> = Parse(Text, "RouteKindOverrides")
		.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	for Group in KindGroups {
		if Group.Reason.trim().is_empty() {
			return Err(vec![format!(
				"{Path}: RouteKindOverrides has an empty reason"
			)]);
		}

		for Row in Group.Routes {
			if Row.Key.is_empty() || Row.Kinds.is_empty() {
				return Err(vec![format!(
					"{Path}: RouteKindOverrides has an empty key or kind list"
				)]);
			}

			for Kind in &Row.Kinds {
				if Kind != "Notification" && Kind != "Request" {
					return Err(vec![format!(
						"{Path}: RouteKindOverrides `{}` has unknown kind `{Kind}`",
						Row.Key
					)]);
				}
			}

			let Entry =
				Policy::Kind { Kinds:Row.Kinds, Reason:Group.Reason.clone() };

			if RouteKinds.insert(Row.Key.clone(), Entry).is_some() {
				return Err(vec![format!(
					"{Path}: duplicate RouteKindOverrides key `{}`",
					Row.Key
				)]);
			}
		}
	}

	let mut LegacyAlias:Vec<String> = Vec::new();

	let LegacyGroups:Vec<LegacyGroup> = Parse(Text, "LegacyAliasGroups")
		.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	for Group in LegacyGroups {
		if Group.Reason.trim().is_empty() {
			return Err(vec![format!(
				"{Path}: LegacyAliasGroups has an empty reason"
			)]);
		}

		for Method in Group.Methods {
			LegacyAlias.push(Method);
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

	let IntentionalUnmapped:BTreeMap<String, String> =
		Parse(Text, "IntentionalUnmappedSenders")
			.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	for (Key, Reason) in &IntentionalUnmapped {
		if Key.is_empty() || Reason.trim().is_empty() {
			return Err(vec![format!(
				"{Path}: IntentionalUnmappedSenders has an empty key or reason"
			)]);
		}
	}

	Ok(Policy::Struct {
		RouteKeys,

		RouteBindings,

		RouteKinds,

		LegacyAlias,

		DynamicShape,

		DynamicProxy,

		IntentionalUnmapped,

		DynamicSenders,
	})
}

/// Parse one named top-level JSON value out of the TypeScript policy table.
fn Parse<T:DeserializeOwned>(Text:&str, Name:&str) -> Result<T, String> {
	let Body = Json(Text, Name)
		.ok_or_else(|| format!("no `export const {Name}` JSON value"))?;

	serde_json::from_str(Body)
		.map_err(|Each| format!("`{Name}` is not JSON: {Each}"))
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
