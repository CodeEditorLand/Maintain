//! # Build::Transaction::Mountain::Fact::EffectClaims::Fn: Render the generated module from the fact file.

use std::collections::BTreeMap;

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use crate::Build::Transaction::Mountain::Fact::EffectClaims::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::EffectClaims::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::EffectClaims::EmitEffectClaims::Fn as EmitEffectClaims;
use crate::Build::Transaction::Mountain::Fact::EffectClaims::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;

/// Render the generated module from the fact file.
///
/// # Errors
///
/// Returns a message naming the file when it cannot be read or parsed.
pub fn Fn(At:&Path) -> Result<String, String> {
	let Text = std::fs::read_to_string(At)
		.map_err(|Each| format!("{}: {Each}", At.display()))?;

	let Parsed:Vec<Rest::Fact::Upstream::EffectClaims::Contract::Row::Struct> =
		serde_json::from_str(&Text)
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

	let mut Out = Hosted::Text::Builder::Struct::New();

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
