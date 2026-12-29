//! # Codegen::Sync::Vocabulary::Handler::Render: render the handler registry as a typed Rust table
//!
//! ## Contract
//!
//! - `Fn(Found:&[Record::Struct]) -> Type<String>`: render the handler registry
//!   as a typed Rust table with `SOURCE`, `COUNT`, `Handler` and `HANDLERS`,
//!   sorted by wire name, with every string literal body escaped through
//!   `Hosted::Escape::Rust::Fn`.
//! - `MUST NOT` write; the caller owns the dry-run and write decision.

/// Render the handler registry as a typed Rust table.
pub fn Fn(Found:&[Record::Struct]) -> Type<String> {
	let mut Text = String::new();

	Text.push_str(
		"// One typed handler registry row per Mountain IPC handler export.\n",
	);
	Text.push_str("// Do not edit by hand; run `Maintain Codegen Sync`.\n\n");

	Text.push_str(&format!(
		"/// The generator that wrote this table.\npub const SOURCE: &str = {};\n\n",
		RustString(super::Constants::Producer::Const),
	));

	Text.push_str(&format!(
		"/// Number of handler rows.\npub const COUNT: usize = {}usize;\n\n",
		Found.len(),
	));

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
	Text.push_str(
		"/// Every handler row, sorted by WireName.\npub const HANDLERS: &[Handler] = &[\n",
	);

	for Each in Found {
		Text.push_str(&format!(
			"\tHandler {{ FunctionName: {}, WireName: {}, File: {}, Module: {} }},\n",
			RustString(&Each.FunctionName),
			RustString(&Each.WireName),
			RustString(&Each.File),
			RustString(&Each.Module),
		));
	}

	Text.push_str("];\n");

	Ok(Text)
}

/// Quote and escape one Rust string literal.
fn RustString(Text:&str) -> String {
	format!("\"{}\"", Hosted::Escape::Rust::Fn(Text))
}
use ::Derive::Handler::Project::Handler as Record;
use ::Generator::Runtime::Error::Result::Type;
