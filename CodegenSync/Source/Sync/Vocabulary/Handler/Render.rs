//! # CodegenSync::Sync::Vocabulary::Handler::Render: render the handler registry as a typed Rust table
//!
//! ## Contract
//!
//! - `Fn(Found:&[Record::Struct]) -> Type<String>`: render the handler registry
//!   as a typed Rust table with `SOURCE`, `COUNT`, `Handler` and `HANDLERS`,
//!   sorted by wire name, with every string literal body escaped through
//!   `Hosted::Escape::Rust::Fn`.
//! - The rows are packed once into one shared `STRINGS` pool and four `u16`
//!   columns; `COLUMNS` names each struct field's column and the `const fn`
//!   `Build_Handlers` decodes `HANDLERS`, so no per-row struct literal repeats
//!   a string.
//! - `MUST NOT` write; the caller owns the dry-run and write decision.

/// Render the handler registry as a typed Rust table, followed by the derived
/// per-wire owner classification and stock main-process channel mapping tables.
pub fn Fn(Found:&[Record::Struct], Owners:&super::super::WireOwner::Rows) -> Type<String> {
	let mut Text = String::new();

	Text.push_str(
		"// One typed handler registry row per Mountain IPC handler export.\n",
	);

	Text.push_str("// Do not edit by hand; run `Maintain Codegen Sync`.\n\n");

	let _ = write!(
		Text,
		"/// The generator that wrote this table.\npub const SOURCE: &str = {};\n\n",
		RustString(super::Constants::Producer::Const),
	);

	let _ = write!(
		Text,
		"/// Number of handler rows.\npub const COUNT: usize = {}usize;\n\n",
		Found.len(),
	);

	Text.push_str(
		"/// One handler registry row.\n#[allow(non_snake_case)]\n#[derive(Clone, Copy, Debug)]\npub struct Handler {\n",
	);

	Text.push_str("\t/// The handler function name (`Route` or `Fn`).\n\tpub FunctionName: &'static str,\n\n");

	Text.push_str("\t/// The wire the handler is registered under.\n\tpub WireName: &'static str,\n\n");

	Text.push_str(
		"\t/// The handler source file.\n\tpub File: &'static str,\n\n",
	);

	Text.push_str(
		"\t/// The handler module path.\n\tpub Module: &'static str,\n}\n\n",
	);

	let mut Pool:Vec<&str> = Vec::new();

	let mut FunctionNames:Vec<u16> = Vec::new();

	let mut WireNames:Vec<u16> = Vec::new();

	let mut Files:Vec<u16> = Vec::new();

	let mut Modules:Vec<u16> = Vec::new();

	for Each in Found {
		FunctionNames.push(Intern(&mut Pool, &Each.FunctionName));

		WireNames.push(Intern(&mut Pool, &Each.WireName));

		Files.push(Intern(&mut Pool, &Each.File));

		Modules.push(Intern(&mut Pool, &Each.Module));
	}

	Text.push_str(
		"/// Shared handler string pool.\nconst STRINGS: &[&'static str] = &[\n",
	);

	for Value in &Pool {
		let _ = write!(Text, "\t{},\n", RustString(Value));
	}

	Text.push_str("];\n\n");

	for (Name, Values) in [
		("FUNCTION_NAME", &FunctionNames),
		("WIRE_NAME", &WireNames),
		("FILE", &Files),
		("MODULE", &Modules),
	] {
		let _ = write!(
			Text,
			"/// Packed column {Name} in row order.\nconst {Name}: &[u16] = &[\n"
		);

		for Chunk in Values.chunks(16) {
			let Line:Vec<String> =
				Chunk.iter().map(|Each| Each.to_string()).collect();

			let _ = write!(Text, "\t{},\n", Line.join(", "));
		}

		Text.push_str("];\n\n");
	}

	Text.push_str("/// Maps each Handler field to its packed column, in struct field order.\nconst COLUMNS: &[(&str, &[u16])] = &[\n");

	Text.push_str("\t(\"FunctionName\", FUNCTION_NAME),\n\t(\"WireName\", WIRE_NAME),\n\t(\"File\", FILE),\n\t(\"Module\", MODULE),\n");

	Text.push_str("];\n\n");

	Text.push_str("const fn Text(Pool: &[&'static str], Column: &[u16], Index: usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	let _ = write!(
		Text,
		"const fn Build_Handlers() -> [Handler; {}] {{\n\tlet mut Rows: [Handler; {}] = [Handler {{\n\t\tFunctionName: \"\",\n\t\tWireName: \"\",\n\t\tFile: \"\",\n\t\tModule: \"\",\n\t}}; {}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {} {{\n\t\tRows[Index] = Handler {{\n\t\t\tFunctionName: Text(STRINGS, FUNCTION_NAME, Index),\n\t\t\tWireName: Text(STRINGS, WIRE_NAME, Index),\n\t\t\tFile: Text(STRINGS, FILE, Index),\n\t\t\tModule: Text(STRINGS, MODULE, Index),\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n",
		Found.len(),
		Found.len(),
		Found.len(),
		Found.len()
	);

	Text.push_str(
		"/// Every handler row, sorted by WireName.\npub const HANDLERS: &[Handler] = &Build_Handlers();\n",
	);

	Text.push_str(&super::super::WireOwner::Render::Fn(Owners));

	Ok(Text)
}

/// Quote and escape one Rust string literal.
fn RustString(Text:&str) -> String {
	format!("\"{}\"", Hosted::Escape::Rust::Fn(Text))
}

/// Intern one string into the shared pool and return its `u16` index.
fn Intern<'a>(Pool:&mut Vec<&'a str>, Value:&'a str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| *Each == Value) {
		return Index as u16;
	}

	Pool.push(Value);

	(Pool.len() - 1) as u16
}

use std::fmt::Write as _;

use ::DeriveHandler::Handler::Project::Handler as Record;
use ::Generator::Runtime::Error::Result::Type;
