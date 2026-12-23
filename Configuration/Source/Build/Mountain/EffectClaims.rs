//! # Build::Mountain::EffectClaims: Mountain's effect claim table from Rest
//!
//! ## Contract
//!
//! - `EmitEffectClaims(&mut Build) -> Result<(), Box<dyn std::error::Error>>`:
//!   read `../Rest/Generated/Fact/effectClaims.json` (Rest's reflection of
//!   every `CreateEffectForRequest` domain's `Matches` predicate) and write
//!   `Configuration/Generated/Rest/EffectClaims.rs`.
//! - `Require_Fact(At:&Path) -> Result<(), String>`: refuse a missing fact file,
//!   naming it, so a build never silently reuses a stale generated module.
//! - `Fn(At:&Path) -> Result<String, String>`: render that module: a `Rows`
//!   table, `Claims(Domain)` for the exact methods a domain claims,
//!   `Kinds(Domain)` for its `(method, kind)` pairs, `Matches(Domain, Method)`
//!   for the kind-aware domain predicate, `Claimed(MethodName)` for the
//!   dispatcher's pre-check and `Domain` for the first matching domain.
//! - `MUST` keep every wire name out of this file: only the fact path and the
//!   row rendering are literals (mechanism: join over `Row`).
//! - `MUST` refuse a missing fact instead of reusing a stale generated file
//!   (mechanism: `Require_Fact` returns `Err`, and `EmitEffectClaims`
//!   propagates it).
//! - Refuses a fact file that cannot be read or parsed (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not derive the claims itself; Rest owns the source scan.
//! - Does not verify the effect bodies; `CreateEffect` remains authored.

use std::collections::BTreeMap;

use super::*;

/// The upstream fact Rest writes for the effect claim table.
const Facts:&str = "../Rest/Generated/Fact/effectClaims.json";

/// The generated file in `Generated()`.
const File:&str = "EffectClaims.rs";

/// One row of Rest's effectClaims fact.
#[derive(Debug, Clone, serde::Deserialize)]
struct Row {
	/// The domain module name.
	Domain:String,

	/// The claimed method or prefix.
	Method:String,

	/// `Exact`, `Prefix`, `Suffix` or `Gate`.
	Kind:String,

	/// Whether an exact method is an IPC channel wire.
	Known:bool,
}

/// Emit `Generated/Rest/EffectClaims.rs` from Rest's effectClaims fact.
///
/// # Errors
///
/// Returns an error when the fact is absent, cannot be read or parsed, or the
/// generated file cannot be written.
pub(super) fn EmitEffectClaims(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives.Watch(Facts);

	Require_Fact(Path::new(Facts))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Text = Fn(Path::new(Facts))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Out(File, &Text)
}

/// Refuse a missing effectClaims fact instead of reusing a stale generated
/// module.
///
/// # Errors
///
/// Returns a message naming the absent fact when `At` is not a file.
pub fn Require_Fact(At:&Path) -> Result<(), String> {
	match At.is_file() {
		true => Ok(()),

		false => Err(format!(
			"effect claim facts absent ({}); cannot derive {File}",
			At.display()
		)),
	}
}

/// Render the generated module from the fact file.
///
/// # Errors
///
/// Returns a message naming the file when it cannot be read or parsed.
pub fn Fn(At:&Path) -> Result<String, String> {
	let Text = std::fs::read_to_string(At)
		.map_err(|Each| format!("{}: {Each}", At.display()))?;

	let Parsed:Vec<Row> = serde_json::from_str(&Text)
		.map_err(|Each| format!("{}: {Each}", At.display()))?;

	let mut Exact:BTreeMap<&str, Vec<&str>> = BTreeMap::new();

	let mut Kinds:BTreeMap<&str, Vec<(&str, &str)>> = BTreeMap::new();

	for Each in &Parsed {
		if Each.Kind == "Exact" {
			Exact
				.entry(Each.Domain.as_str())
				.or_default()
				.push(Each.Method.as_str());
		}

		Kinds
			.entry(Each.Domain.as_str())
			.or_default()
			.push((Each.Method.as_str(), Each.Kind.as_str()));
	}

	let mut Out = Hosted::Text::Builder::New();

	Out.Line(
		"// Effect claims derived by Maintain Build Mountain from Rest's \
		 effectClaims fact.",
	);

	Out.Line("// Do not edit by hand.");

	Out.Line(&Hosted::Rust::Blank::Fn());

	Out.Line(
		"/// Every claim row: `(domain, method, kind)` with `kind` one of",
	);

	Out.Line("/// `Exact`, `Prefix`, `Suffix` or `Gate`.");

	Out.Line("pub const Rows:&[(&str, &str, &str)] = &[");

	for Each in &Parsed {
		Out.Line(&format!(
			"\t({:?}, {:?}, {:?}),",
			Each.Domain, Each.Method, Each.Kind
		));
	}

	Out.Line("];");

	Out.Line(&Hosted::Rust::Blank::Fn());

	Out.Line("/// The exact methods `Domain` claims.");

	Out.Line("pub fn Claims(Domain:&str) -> &'static [&'static str] {");

	Out.Line("\tmatch Domain {");

	for (Domain, Methods) in &Exact {
		let List = Methods
			.iter()
			.map(|Each| format!("{Each:?}"))
			.collect::<Vec<_>>()
			.join(", ");

		Out.Line(&format!("\t\t{Domain:?} => &[{List}],"));
	}

	Out.Line("		_ => &[],");

	Out.Line("	}");

	Out.Line("}");

	Out.Line(&Hosted::Rust::Blank::Fn());

	Out.Line("/// The `(method, kind)` claims `Domain` makes.");

	Out.Line(
		"pub fn Kinds(Domain:&str) -> &'static [(&'static str, &'static str)] {",
	);

	Out.Line("	match Domain {");

	for (Domain, Rows) in &Kinds {
		let List = Rows
			.iter()
			.map(|(Method, Kind)| format!("({Method:?}, {Kind:?})"))
			.collect::<Vec<_>>()
			.join(", ");

		Out.Line(&format!("		{Domain:?} => &[{List}],"));
	}

	Out.Line("		_ => &[],");

	Out.Line("	}");

	Out.Line("}");

	Out.Line(&Hosted::Rust::Blank::Fn());

	Out.Line("/// Whether `Domain` claims `MethodName` under its claim kind.");

	Out.Line("pub fn Matches(Domain:&str, MethodName:&str) -> bool {");

	Out.Line("	Kinds(Domain).iter().any(|(Method, Kind)| match *Kind {");

	Out.Line("		\"Exact\" => *Method == MethodName,");

	Out.Line("		\"Prefix\" => MethodName.starts_with(Method),");

	Out.Line("		\"Suffix\" => MethodName.ends_with(Method),");

	Out.Line("		\"Gate\" => true,");

	Out.Line("		_ => false,");

	Out.Line("	})");

	Out.Line("}");

	Out.Line(&Hosted::Rust::Blank::Fn());

	Out.Line("/// Whether any domain claims `MethodName`.");

	Out.Line("pub fn Claimed(MethodName:&str) -> bool {");

	Out.Line("\tRows.iter().any(|Row| {");

	Out.Line("\t\tlet (_, Method, Kind) = *Row;");

	Out.Line("\t\tmatch Kind {");

	Out.Line("\t\t\t\"Exact\" => Method == MethodName,");

	Out.Line("\t\t\t\"Prefix\" => MethodName.starts_with(Method),");

	Out.Line("\t\t\t\"Suffix\" => MethodName.ends_with(Method),");

	Out.Line("\t\t\t\"Gate\" => true,");

	Out.Line("\t\t\t_ => false,");

	Out.Line("\t\t}");

	Out.Line("\t})");

	Out.Line("}");

	Out.Line(&Hosted::Rust::Blank::Fn());

	Out.Line("/// The first domain whose claim accepts `MethodName`.");

	Out.Line("pub fn Domain(MethodName:&str) -> Option<&'static str> {");

	Out.Line("\tRows.iter().find_map(|Row| {");

	Out.Line("\t\tlet (Domain, Method, Kind) = *Row;");

	Out.Line("\t\tmatch Kind {");

	Out.Line("\t\t\t\"Exact\" if Method == MethodName => Some(Domain),");

	Out.Line(
		"\t\t\t\"Prefix\" if MethodName.starts_with(Method) => Some(Domain),",
	);

	Out.Line(
		"\t\t\t\"Suffix\" if MethodName.ends_with(Method) => Some(Domain),",
	);

	Out.Line("\t\t\t_ => None,");

	Out.Line("\t\t}");

	Out.Line("\t})");

	Out.Line("}");

	Ok(Out.Finish())
}
